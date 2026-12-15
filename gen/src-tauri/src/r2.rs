// Cloudflare R2（S3互換）へのアップロード・一覧・削除。
// 旧patch_gen_gui（famibee/bluesnovel-vsce コミット41c9c1b）のR2実装を移植し、
// AWS SDK をやめて OS 標準の `curl --aws-sigv4` で呼ぶ形にした（依存を減らし、通信を追えるようにするため）。
// SigV4署名は curl が行う（自前実装は署名バグのリスクが高いため避ける）。
// アクセスキーは、コマンドライン（他のプロセスから `ps` で見える）には載せず、curl の設定を標準入力で渡す。

use serde::{Deserialize, Serialize};
use shelf_core::download::{hide_console, CURL};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct R2Config {
	#[serde(rename = "accountId", default)]
	pub account_id: String,
	#[serde(default)]
	pub bucket: String,
	#[serde(rename = "accessKeyId", default)]
	pub access_key_id: String,
	#[serde(rename = "secretAccessKey", default)]
	pub secret_access_key: String,
	#[serde(rename = "publicBaseUrl", default)]
	pub public_base_url: String,
}

#[derive(Debug, Serialize)]
pub struct R2Object {
	pub key: String,
	pub size: i64,
	#[serde(rename = "lastModified")]
	pub last_modified: String,
}

fn r2_config_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
	use tauri::Manager;
	let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
	Ok(dir.join("r2_config.json"))
}

fn r2_endpoint(account_id: &str) -> String {
	format!("https://{account_id}.r2.cloudflarestorage.com")
}

/// URL の一部を%エンコードする。`keep_slash` なら区切りの「/」は残す（パス用）。クエリ値では「/」も符号化する
fn pct_encode(s: &str, keep_slash: bool) -> String {
	s.bytes().map(|b| {
		if b.is_ascii_alphanumeric() || b"-._~".contains(&b) || (keep_slash && b == b'/') { (b as char).to_string() } else { format!("%{b:02X}") }
	}).collect()
}

/// curl の設定ファイル（標準入力で渡す）の文字列値として書く
fn config_quote(s: &str) -> String {
	format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

struct S3Response {
	status: u16,
	body: Vec<u8>,
}

impl S3Response {
	/// 2xx 以外を、HTTPステータスとサーバーの説明つきの文にする
	fn ok(self) -> Result<S3Response, String> {
		if (200..300).contains(&self.status) { return Ok(self); }
		let text = String::from_utf8_lossy(&self.body);
		let detail = match (xml_text(&text, "Code"), xml_text(&text, "Message")) {
			(Some(c), Some(m)) => format!("{c}: {m}"),
			(Some(c), None) => c,
			_ => text.trim().chars().take(200).collect(),
		};
		Err(format!("R2が HTTP {} を返した: {detail}", self.status))
	}
}

/// 一時ファイルの名前に使う連番
static TMP_SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// `curl --aws-sigv4` で S3 互換APIを呼ぶ（パススタイル: `<endpoint>/<bucket>/<key>`）。
/// `upload` があれば、そのファイルを本文にして送る。ブロックするので `spawn_blocking` の中で呼ぶこと
fn s3_request(config: &R2Config, method: &str, key: &str, query: &str, upload: Option<&Path>) -> Result<S3Response, String> {
	let mut url = format!("{}/{}", r2_endpoint(&config.account_id), pct_encode(&config.bucket, false));
	if !key.is_empty() { url.push('/'); url.push_str(&pct_encode(key, true)); }
	if !query.is_empty() { url.push('?'); url.push_str(query); }

	let mut cmd = Command::new(CURL);
	cmd.args(["-sS", "--connect-timeout", "30", "-X", method, "--aws-sigv4", "aws:amz:auto:s3", "--config", "-", "-w", "\n__HTTP__%{http_code}"]);
	if let Some(p) = upload { cmd.arg("-T").arg(p); }
	cmd.arg(&url).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
	let mut child = hide_console(&mut cmd).spawn().map_err(|e| format!("curl を起動できない: {e}"))?;
	let creds = format!("user = {}\n", config_quote(&format!("{}:{}", config.access_key_id, config.secret_access_key)));
	child.stdin.take().ok_or("curl の標準入力を開けない")?.write_all(creds.as_bytes()).map_err(|e| e.to_string())?;
	let out = child.wait_with_output().map_err(|e| e.to_string())?;
	if !out.status.success() {
		return Err(shelf_core::download::curl_failure_message(&out.status, &out.stderr));
	}
	// 本文の末尾に付けた印から、HTTPステータスを切り出す
	let marker = b"\n__HTTP__";
	let pos = out.stdout.windows(marker.len()).rposition(|w| w == marker).ok_or("curl の応答にステータスがない")?;
	let status = String::from_utf8_lossy(&out.stdout[pos + marker.len()..]).trim().parse().map_err(|_| "curl の応答のステータスが読めない")?;
	Ok(S3Response { status, body: out.stdout[..pos].to_vec() })
}

/// ブロッキングの処理を別スレッドで実行する
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
	tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

fn xml_unescape(s: &str) -> String {
	s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

/// `<tag>…</tag>` の最初の中身（エスケープを戻したもの）
fn xml_text(xml: &str, tag: &str) -> Option<String> {
	let open = format!("<{tag}>");
	let start = xml.find(&open)? + open.len();
	let end = xml[start..].find(&format!("</{tag}>"))? + start;
	Some(xml_unescape(&xml[start..end]))
}

/// `<tag>…</tag>` の中身すべて（生のまま）
fn xml_blocks<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
	let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
	let mut v = Vec::new();
	let mut rest = xml;
	while let Some(i) = rest.find(&open) {
		let after = &rest[i + open.len()..];
		let Some(j) = after.find(&close) else { break };
		v.push(&after[..j]);
		rest = &after[j + close.len()..];
	}
	v
}

/// prefix 配下の全オブジェクトを、続きのページもたどって一覧する（1回1000件まで）
fn list_all(config: &R2Config, prefix: &str) -> Result<Vec<R2Object>, String> {
	let mut all = Vec::new();
	let mut token: Option<String> = None;
	loop {
		let mut query = format!("list-type=2&prefix={}", pct_encode(prefix, false));
		if let Some(t) = &token { query.push_str(&format!("&continuation-token={}", pct_encode(t, false))); }
		let resp = s3_request(config, "GET", "", &query, None)?.ok()?;
		let xml = String::from_utf8_lossy(&resp.body).to_string();
		for c in xml_blocks(&xml, "Contents") {
			all.push(R2Object {
				key: xml_text(c, "Key").unwrap_or_default(),
				size: xml_text(c, "Size").and_then(|v| v.parse().ok()).unwrap_or(0),
				last_modified: xml_text(c, "LastModified").unwrap_or_default(),
			});
		}
		if xml_text(&xml, "IsTruncated").as_deref() == Some("true") {
			token = xml_text(&xml, "NextContinuationToken");
			if token.is_none() { break; }
		}
		else { break; }
	}
	Ok(all)
}

fn delete_key(config: &R2Config, key: &str) -> Result<(), String> {
	s3_request(config, "DELETE", key, "", None)?.ok().map_err(|e| format!("{key} の削除に失敗: {e}"))?;
	Ok(())
}

fn r2_public_url_for(config: &R2Config, key: &str) -> String {
	let base = if config.public_base_url.is_empty() {
		r2_endpoint(&config.account_id)
	}
	else {
		config.public_base_url.trim_end_matches('/').to_string()
	};
	// キーに日本語・空白があるとそのままでは公開URLが404になりうるので、区切りの「/」以外を%エンコードする
	let encoded: String = key.bytes().map(|b| {
		if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }
	}).collect();
	format!("{base}/{encoded}")
}

#[tauri::command]
pub fn r2_load_config(app: tauri::AppHandle) -> Option<R2Config> {
	let path = r2_config_path(&app).ok()?;
	let data = std::fs::read_to_string(path).ok()?;
	serde_json::from_str(&data).ok()
}

#[tauri::command]
pub fn r2_save_config(app: tauri::AppHandle, config: R2Config) -> Result<(), String> {
	let path = r2_config_path(&app)?;
	if let Some(dir) = path.parent() {
		std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
	}
	let json = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
	std::fs::write(&path, json).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn r2_public_url(config: R2Config, key: String) -> String {
	r2_public_url_for(&config, &key)
}

/// 指定キーが既に存在するか（内容アドレスのキーなら「アップロード済みか」の判定に使える。
/// 一致すればアップロード自体をスキップできる）
#[tauri::command]
pub async fn r2_object_exists(config: R2Config, key: String) -> Result<bool, String> {
	blocking(move || Ok(list_all(&config, &key)?.iter().any(|o| o.key == key))).await
}

/// Shelfが作る配布物は `games/` または `manifest.json` 配下に限る前提で一覧する
/// （バケットを他用途と共用していても、一覧はこのツールが管理する範囲だけに絞る）
#[tauri::command]
pub async fn r2_list_objects(config: R2Config, prefix: Option<String>) -> Result<Vec<R2Object>, String> {
	blocking(move || Ok(list_all(&config, &prefix.unwrap_or_default())?
		.into_iter()
		// キーが"/"で終わる0バイトオブジェクトは実データではなくフォルダ表示用の
		// プレースホルダー。一覧に出すと誤削除の危険があるだけなので除外する
		.filter(|o| !o.key.ends_with('/'))
		.collect())).await
}

/// 指定prefix配下から keep_key 以外を削除する（旧版の自動掃除用）。
/// 削除件数を返す。アップロード成功「後」に呼ぶ前提（先に消すと失敗時にファイルが消失する）
#[tauri::command]
pub async fn r2_delete_others_with_prefix(config: R2Config, prefix: String, keep_key: String) -> Result<u32, String> {
	blocking(move || {
		let mut deleted = 0u32;
		for o in list_all(&config, &prefix)? {
			if o.key == keep_key { continue; }
			delete_key(&config, &o.key)?;
			deleted += 1;
		}
		Ok(deleted)
	}).await
}

/// 指定prefix配下から keep_keys に含まれないものを削除する（複数ファイルを一式で入れ替える公開物の旧版掃除用）。
/// 削除したキーを返す。アップロード成功「後」に呼ぶこと
#[tauri::command]
pub async fn r2_delete_not_in(config: R2Config, prefix: String, keep_keys: Vec<String>) -> Result<Vec<String>, String> {
	if prefix.is_empty() || !prefix.ends_with('/') {
		return Err("prefixは空でなく末尾が / であること".to_string());
	}
	blocking(move || {
		let mut deleted = Vec::new();
		for o in list_all(&config, &prefix)? {
			if keep_keys.iter().any(|k| *k == o.key) { continue; }
			delete_key(&config, &o.key)?;
			deleted.push(o.key);
		}
		Ok(deleted)
	}).await
}

/// オブジェクトをテキストとして読む。無ければNone（新旧比較用）
#[tauri::command]
pub async fn r2_get_text(config: R2Config, key: String) -> Result<Option<String>, String> {
	blocking(move || {
		let resp = s3_request(&config, "GET", &key, "", None)?;
		if resp.status == 404 { return Ok(None); }
		Ok(Some(String::from_utf8_lossy(&resp.ok()?.body).to_string()))
	}).await
}

/// アップロード後の公開URL（表示用）を返す
#[tauri::command]
pub async fn r2_upload_file(config: R2Config, local_path: String, key: String) -> Result<String, String> {
	if key.is_empty() {
		return Err("保存先キー名を入力すること".to_string());
	}
	if !Path::new(&local_path).is_file() {
		return Err(format!("ファイル読み込みに失敗: {local_path} が見つからない"));
	}
	blocking(move || {
		s3_request(&config, "PUT", &key, "", Some(Path::new(&local_path)))?.ok()?;
		Ok(r2_public_url_for(&config, &key))
	}).await
}

/// 既にメモリ上にあるバイト列（マニフェストなど）を直接アップロードする
/// （curl は本文をファイルから送るので、一時フォルダへ書いて送り、すぐ消す。中身は署名付きの公開物で、秘密ではない）
#[tauri::command]
pub async fn r2_upload_bytes(config: R2Config, bytes: Vec<u8>, key: String) -> Result<String, String> {
	if key.is_empty() {
		return Err("保存先キー名を入力すること".to_string());
	}
	blocking(move || {
		let tmp = std::env::temp_dir().join(format!("shelf-gen-upload-{}-{}.tmp", std::process::id(), TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
		std::fs::write(&tmp, &bytes).map_err(|e| format!("一時ファイルを書けない: {e}"))?;
		let result = s3_request(&config, "PUT", &key, "", Some(&tmp)).and_then(S3Response::ok);
		let _ = std::fs::remove_file(&tmp);
		result?;
		Ok(r2_public_url_for(&config, &key))
	}).await
}

#[tauri::command]
pub async fn r2_delete_object(config: R2Config, key: String) -> Result<(), String> {
	blocking(move || delete_key(&config, &key)).await
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn r2_public_url_for_uses_public_base_url_when_set() {
		let config = R2Config {
			public_base_url: "https://pub-abc123.r2.dev/".to_string(),
			..Default::default()
		};
		assert_eq!(r2_public_url_for(&config, "games/foo/bar.dmg"), "https://pub-abc123.r2.dev/games/foo/bar.dmg");
	}

	#[test]
	fn parses_list_response_and_unescapes_keys() {
		let xml = "<ListBucketResult><IsTruncated>true</IsTruncated><NextContinuationToken>tok</NextContinuationToken>\
			<Contents><Key>games/a&amp;b 作品.dmg</Key><LastModified>2026-12-01T00:00:00.000Z</LastModified><Size>12</Size></Contents>\
			<Contents><Key>x/</Key><Size>0</Size></Contents></ListBucketResult>";
		let blocks = xml_blocks(xml, "Contents");
		assert_eq!(blocks.len(), 2);
		assert_eq!(xml_text(blocks[0], "Key").unwrap(), "games/a&b 作品.dmg");
		assert_eq!(xml_text(blocks[0], "Size").unwrap(), "12");
		assert_eq!(xml_text(xml, "NextContinuationToken").unwrap(), "tok");
	}

	#[test]
	fn pct_encode_keeps_slash_only_for_paths() {
		assert_eq!(pct_encode("games/a b/作.dmg", true), "games/a%20b/%E4%BD%9C.dmg");
		assert_eq!(pct_encode("games/", false), "games%2F");
	}

	#[test]
	fn config_quote_escapes_quotes_and_backslashes() {
		assert_eq!(config_quote(r#"a"b\c"#), r#""a\"b\\c""#);
	}

	#[test]
	fn r2_public_url_for_falls_back_to_account_endpoint_when_unset() {
		let config = R2Config { account_id: "myaccountid".to_string(), ..Default::default() };
		assert_eq!(
			r2_public_url_for(&config, "manifest.json"),
			"https://myaccountid.r2.cloudflarestorage.com/manifest.json",
		);
	}
}
