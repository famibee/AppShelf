// ランチャー自身の自己更新。
//
// 制作者が GitHub のリリースに置いた「署名付きの更新ファイル」を見て、自分より新しければ
// 取得→検証→差し替え→再起動する。設定（埋め込み設定 `launcher_repo_url`）が空なら何もしない。
//
// 信頼の置き方：GitHub 上のファイルをそのまま信用しない。リリースには、配布物（dmg・exe）に加えて
// 生成ツールが作る `launcher-update.json` と `launcher-update.json.sig` を置く。
// 署名は、マニフェストと同じ ed25519 鍵（埋め込み済みの公開鍵）で検証する。更新ファイルには
// 版と、OSごとの配布物のファイル名・sha256 が入っていて、取得物は sha256 と照合してから使う。
// さらに、取得物に埋め込まれた設定の `launcher_version` が更新ファイルの版と一致することも確かめる
// （一致しないと、更新しても「まだ古い」と判定して更新を繰り返してしまうため）。
//
// URL は `https://github.com/<owner>/<repo>/releases/latest/download/<ファイル名>` の形。
// GitHub API は使わない（レート制限・JSON解析を避ける。docs.github.com の
// 「Linking to releases」に載っているリンク形式）。通信は curl（manifest.rs・download.rs と同じ）。
//
// 差し替え：
// - Win: 実行中の exe は上書きできないが、名前の変更はできる。`<exe>.old` へ退避してから新しい exe を置く。
//   退避したファイルは、次の起動時に消す（`cleanup_leftovers`）。
//   設定が別ファイル（`<exe名>.shelf-config.json`。config.rs）の配布物では、更新ファイルの `winConfig` に
//   設定ファイルの名前・sha256 も入る。設定ファイルを先に差し替え、そのあと exe を差し替える
//   （exe が失敗したら、設定ファイルを元に戻す）。exe は、署名済みの共通のものなので、版が上がっても同じバイト列になりうる。
// - mac: `.app` をまるごと入れ替える（`<app>.old` へ退避→ditto→退避分を削除）。
//
// 開発時（環境変数 SHELF_CONFIG あり、または mac で `.app` の中から動いていない）は更新しない。

use crate::i18n::{tr, Msg};
use crate::{checksum, config, detect, download, manifest, version};
use serde::{Deserialize, Serialize};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

pub const UPDATE_FILE: &str = "launcher-update.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAsset {
	/// リリースに添付した配布物のファイル名
	pub asset: String,
	pub sha256: String,
	pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
	pub schema: u32,
	pub version: String,
	#[serde(default)]
	pub mac: Option<UpdateAsset>,
	#[serde(default)]
	pub win: Option<UpdateAsset>,
	/// Win の別置きの設定ファイル。無ければ、旧形式（exe の末尾に設定が埋め込まれている）の更新
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub win_config: Option<UpdateAsset>,
}

/// 更新が見つかったときの、取得に必要な情報
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingUpdate {
	pub version: String,
	pub url: String,
	pub sha256: String,
	/// Win の別置きの設定ファイル（あれば、exe より先に差し替える）
	pub config: Option<PendingFile>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingFile {
	pub url: String,
	pub sha256: String,
}

#[derive(Debug)]
pub enum UpdateError {
	Fetch(String),
	Signature(String),
	Parse(String),
	Download(String),
	Cancelled,
	Mismatch(String),
	Install(String),
}

impl std::fmt::Display for UpdateError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Fetch(e) => write!(f, "{}", tr(Msg::UpdateFetch, &[e])),
			Self::Signature(e) => write!(f, "{}", tr(Msg::UpdateSignature, &[e])),
			Self::Parse(e) => write!(f, "{}", tr(Msg::UpdateParse, &[e])),
			Self::Download(e) => write!(f, "{}", tr(Msg::UpdateDownload, &[e])),
			Self::Cancelled => write!(f, "{}", tr(Msg::Cancelled, &[])),
			Self::Mismatch(e) => write!(f, "{}", tr(Msg::UpdateMismatch, &[e])),
			Self::Install(e) => write!(f, "{}", tr(Msg::UpdateInstall, &[e])),
		}
	}
}

/// `https://github.com/<owner>/<repo>` 形式のURLから (owner, repo) を取り出す。
/// 末尾の `/`・`.git`・`/releases…` などは許す。github.com 以外・形が違うものは None
pub fn parse_repo_url(url: &str) -> Option<(String, String)> {
	let rest = url.trim().strip_prefix("https://github.com/")?;
	let mut parts = rest.split(['/', '?', '#']);
	let owner = parts.next()?.to_string();
	let repo = parts.next()?.trim_end_matches(".git").to_string();
	let ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
	if ok(&owner) && ok(&repo) { Some((owner, repo)) } else { None }
}

pub fn release_file_url(owner: &str, repo: &str, file: &str) -> String {
	format!("https://github.com/{owner}/{repo}/releases/latest/download/{file}")
}

/// `.../releases/tag/v1.2.3` の形のURLから版（`v` を除く）を取り出す。リリースが無いときは None
pub fn tag_from_release_url(url: &str) -> Option<String> {
	let tag = url.trim().split_once("/releases/tag/")?.1.split(['/', '?', '#']).next()?;
	let tag = tag.strip_prefix('v').unwrap_or(tag);
	(!tag.is_empty()).then(|| tag.to_string())
}

/// リポジトリの最新リリースの版を調べる。`/releases/latest` がリダイレクトする先のURLを見るだけで、
/// GitHub API は使わない。通知専用（取得物は実行しない）
pub fn fetch_latest_version(repo_url: &str) -> Result<Option<String>, UpdateError> {
	let (owner, repo) = parse_repo_url(repo_url).ok_or_else(|| UpdateError::Parse(tr(Msg::NotGithubRepo, &[&repo_url])))?;
	manifest::curl_effective_url(&format!("https://github.com/{owner}/{repo}/releases/latest"))
		.map(|u| tag_from_release_url(&u))
		.map_err(|e| UpdateError::Fetch(e.to_string()))
}

/// 更新ファイルの本文をパースする
pub fn parse_update(body: &[u8]) -> Result<UpdateInfo, UpdateError> {
	serde_json::from_slice(body).map_err(|e| UpdateError::Parse(e.to_string()))
}

/// 更新ファイルを（署名つきで）取得して、この環境で更新が要るかを返す。要らなければ None
pub fn check(cfg: &config::EmbeddedConfig, platform: detect::Platform) -> Result<Option<PendingUpdate>, UpdateError> {
	let Some((owner, repo)) = parse_repo_url(&cfg.launcher_repo_url) else {
		return Err(UpdateError::Parse(tr(Msg::LauncherRepoNotGithub, &[&cfg.launcher_repo_url])));
	};
	let body_url = release_file_url(&owner, &repo, UPDATE_FILE);
	let body = manifest::curl_get(&body_url).map_err(|e| UpdateError::Fetch(e.to_string()))?;
	let sig = manifest::curl_get(&format!("{body_url}.sig")).map_err(|e| UpdateError::Fetch(tr(Msg::SignatureFetch, &[&e])))?;
	manifest::verify_signature(&cfg.manifest_public_key, &body, String::from_utf8_lossy(&sig).trim())
		.map_err(UpdateError::Signature)?;
	let info = parse_update(&body)?;
	Ok(decide(&info, &cfg.launcher_version, platform, &owner, &repo))
}

/// 更新ファイルの内容から、更新するかを決める（通信なし。テスト用に分けてある）
pub fn decide(info: &UpdateInfo, current: &str, platform: detect::Platform, owner: &str, repo: &str) -> Option<PendingUpdate> {
	if !version::is_newer(&info.version, current) { return None; }
	let asset = match platform {
		detect::Platform::Mac => info.mac.as_ref()?,
		detect::Platform::Windows => info.win.as_ref()?,
		detect::Platform::Other => return None,
	};
	// ファイル名に `/` が入る等で別の場所を指せないようにする
	let bad_name = |name: &str| name.is_empty() || name.contains(['/', '\\']);
	if bad_name(&asset.asset) { return None; }
	let config = match (platform, info.win_config.as_ref()) {
		(detect::Platform::Windows, Some(c)) => {
			if bad_name(&c.asset) { return None; }
			Some(PendingFile { url: release_file_url(owner, repo, &c.asset), sha256: c.sha256.clone() })
		}
		_ => None,
	};
	Some(PendingUpdate {
		version: info.version.clone(),
		url: release_file_url(owner, repo, &asset.asset),
		sha256: asset.sha256.clone(),
		config,
	})
}

/// 自己更新してよい環境か（開発用の起動や、`.app` の外の mac 実行を除く）
pub fn can_self_update(exe_path: &Path) -> bool {
	if std::env::var_os("SHELF_CONFIG").is_some() { return false; }
	if cfg!(target_os = "macos") { mac_bundle_path(exe_path).is_some() } else { cfg!(target_os = "windows") }
}

/// `.../Foo.app/Contents/MacOS/Foo` から `.../Foo.app` を返す
pub fn mac_bundle_path(exe_path: &Path) -> Option<PathBuf> {
	let bundle = exe_path.parent()?.parent()?.parent()?;
	(bundle.extension().and_then(|e| e.to_str()) == Some("app")).then(|| bundle.to_path_buf())
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
	let mut name = path.file_name().unwrap_or_default().to_os_string();
	name.push(suffix);
	path.with_file_name(name)
}

/// 前回の更新で退避した旧版の残りを消す（起動時に呼ぶ。失敗しても無視）
pub fn cleanup_leftovers(exe_path: &Path) {
	let target = if cfg!(target_os = "macos") { mac_bundle_path(exe_path) } else { Some(exe_path.to_path_buf()) };
	if let Some(t) = target {
		let old = with_suffix(&t, ".old");
		if old.is_dir() { let _ = std::fs::remove_dir_all(&old); } else { let _ = std::fs::remove_file(&old); }
	}
	if let Some(side) = config::win_sidecar_config_path(exe_path) {
		let _ = std::fs::remove_file(with_suffix(&side, ".old"));
	}
}

/// 単体ファイル（Win の exe）の差し替え。実行中でも、名前の変更はできるので旧版は `.old` へ退避する。
/// 置くのに失敗したら、退避した旧版を戻す
pub fn swap_file(current: &Path, new_file: &Path) -> io::Result<()> {
	let old = with_suffix(current, ".old");
	let _ = std::fs::remove_file(&old);
	std::fs::rename(current, &old)?;
	if let Err(e) = std::fs::copy(new_file, current) {
		let _ = std::fs::remove_file(current);
		let _ = std::fs::rename(&old, current);
		return Err(e);
	}
	Ok(())
}

/// Win の設定ファイル（別置き）を、`current`（`<exe名>.shelf-config.json`）へ差し替える。
/// まだ無ければ（旧形式からの移行）、置くだけ。戻り値は、元に戻すための退避先（旧設定があったときだけ）
pub fn swap_config(current: &Path, new_file: &Path) -> io::Result<Option<PathBuf>> {
	if current.exists() {
		swap_file(current, new_file)?;
		Ok(Some(with_suffix(current, ".old")))
	}
	else {
		std::fs::copy(new_file, current)?;
		Ok(None)
	}
}

/// 取得物（Win の exe）に埋め込まれた設定の版を読む
#[cfg(target_os = "windows")]
fn embedded_version_in_exe(path: &Path) -> Result<String, UpdateError> {
	let bytes = std::fs::read(path).map_err(|e| UpdateError::Mismatch(e.to_string()))?;
	let json = crate::footer::extract_trailing_json(&bytes)
		.ok_or_else(|| UpdateError::Mismatch(tr(Msg::ConfigNotEmbedded, &[])))?;
	config::parse(&json).map(|c| c.launcher_version).map_err(|e| UpdateError::Mismatch(e.to_string()))
}

fn check_embedded_version(actual: &str, expected: &str) -> Result<(), UpdateError> {
	if version::is_same(actual, expected) && !actual.trim().is_empty() { Ok(()) }
	else {
		Err(UpdateError::Mismatch(tr(Msg::EmbeddedVersionMismatch, &[&actual, &expected])))
	}
}

/// 取得→検証→差し替え→新しいランチャーの起動まで行う。成功したら、呼び出し側が自分を終了させる
pub fn apply(pending: &PendingUpdate, exe_path: &Path, work_dir: &Path, cancel: &AtomicBool) -> Result<(), UpdateError> {
	let path = download::download(&pending.url, work_dir, cancel)
		.map_err(|e| if download::is_cancelled(&e) { UpdateError::Cancelled } else { UpdateError::Download(e.to_string()) })?;
	let config_path = match &pending.config {
		Some(c) => Some(download::download(&c.url, work_dir, cancel)
			.map_err(|e| if download::is_cancelled(&e) { UpdateError::Cancelled } else { UpdateError::Download(e.to_string()) })?),
		None => None,
	};
	let result = verify_and_install(pending, &path, config_path.as_deref(), exe_path);
	let _ = std::fs::remove_file(&path);
	if let Some(c) = &config_path { let _ = std::fs::remove_file(c); }
	result?;
	relaunch(exe_path).map_err(|e| UpdateError::Install(tr(Msg::RelaunchFailed, &[&e])))
}

fn verify_hash(downloaded: &Path, expected: &str) -> Result<(), UpdateError> {
	let actual = checksum::file_checksum(downloaded).map_err(|e| UpdateError::Download(tr(Msg::HashComputeFailed, &[&e])))?;
	if actual.eq_ignore_ascii_case(expected) { Ok(()) }
	else { Err(UpdateError::Mismatch(tr(Msg::HashMismatch, &[&expected, &actual]))) }
}

fn verify_and_install(pending: &PendingUpdate, downloaded: &Path, config_file: Option<&Path>, exe_path: &Path) -> Result<(), UpdateError> {
	verify_hash(downloaded, &pending.sha256)?;
	if let (Some(c), Some(p)) = (&pending.config, config_file) {
		verify_hash(p, &c.sha256)?;
		let json = std::fs::read_to_string(p).map_err(|e| UpdateError::Mismatch(tr(Msg::ConfigReadFailed, &[&e])))?;
		let embedded = config::parse(&json).map_err(|e| UpdateError::Mismatch(e.to_string()))?;
		check_embedded_version(&embedded.launcher_version, &pending.version)?;
	}
	install(pending, downloaded, config_file, exe_path)
}

#[cfg(target_os = "windows")]
fn install(pending: &PendingUpdate, downloaded: &Path, config_file: Option<&Path>, exe_path: &Path) -> Result<(), UpdateError> {
	let write_err = |e: io::Error| UpdateError::Install(tr(Msg::WriteMaybeDenied, &[&e]));
	let Some(config_file) = config_file else {
		// 旧形式: 取得した exe の末尾に、設定が埋め込まれている
		check_embedded_version(&embedded_version_in_exe(downloaded)?, &pending.version)?;
		return swap_file(exe_path, downloaded).map_err(write_err);
	};
	let sidecar = config::win_sidecar_config_path(exe_path).ok_or_else(|| UpdateError::Install(tr(Msg::ConfigPathUnknown, &[])))?;
	let backup = swap_config(&sidecar, config_file).map_err(write_err)?;
	if let Err(e) = swap_file(exe_path, downloaded) {
		// exe を差し替えられなかったので、設定ファイルも元に戻す
		match backup {
			Some(old) => { let _ = std::fs::remove_file(&sidecar); let _ = std::fs::rename(old, &sidecar); }
			None => { let _ = std::fs::remove_file(&sidecar); }
		}
		return Err(write_err(e));
	}
	Ok(())
}

#[cfg(target_os = "macos")]
fn install(pending: &PendingUpdate, downloaded: &Path, _config_file: Option<&Path>, exe_path: &Path) -> Result<(), UpdateError> {
	use std::process::Command;
	let bundle = mac_bundle_path(exe_path).ok_or_else(|| UpdateError::Install(tr(Msg::NotInAppBundle, &[])))?;
	let attach = Command::new("/usr/bin/hdiutil").args(["attach", "-nobrowse", "-readonly"]).arg(downloaded).output()
		.map_err(|e| UpdateError::Install(e.to_string()))?;
	if !attach.status.success() {
		return Err(UpdateError::Install(tr(Msg::HdiutilAttachFailed, &[&String::from_utf8_lossy(&attach.stderr)])));
	}
	let text = String::from_utf8_lossy(&attach.stdout).to_string();
	let line = text.lines().rev().find(|l| l.contains('\t') && l.contains("/Volumes/"))
		.ok_or_else(|| UpdateError::Install(tr(Msg::MountLineNotFound, &[])))?;
	let mut fields = line.split('\t').map(str::trim).filter(|s| !s.is_empty());
	let device = fields.next().unwrap_or_default().to_string();
	let mount = PathBuf::from(fields.next_back().unwrap_or_default());

	let result = (|| {
		let app = std::fs::read_dir(&mount).map_err(|e| UpdateError::Install(e.to_string()))?
			.filter_map(|e| e.ok().map(|e| e.path()))
			.find(|p| p.extension().and_then(|e| e.to_str()) == Some("app"))
			.ok_or_else(|| UpdateError::Mismatch(tr(Msg::AppNotInDmg, &[])))?;
		let cfg = std::fs::read_to_string(app.join("Contents/Resources/shelf-config.json"))
			.map_err(|e| UpdateError::Mismatch(tr(Msg::ConfigReadFailed, &[&e])))?;
		let embedded = config::parse(&cfg).map_err(|e| UpdateError::Mismatch(e.to_string()))?;
		check_embedded_version(&embedded.launcher_version, &pending.version)?;

		let old = with_suffix(&bundle, ".old");
		let _ = std::fs::remove_dir_all(&old);
		std::fs::rename(&bundle, &old).map_err(|e| UpdateError::Install(tr(Msg::WriteMaybeDenied, &[&e])))?;
		let ditto = Command::new("/usr/bin/ditto").arg(&app).arg(&bundle).status();
		if !matches!(ditto, Ok(s) if s.success()) {
			let _ = std::fs::remove_dir_all(&bundle);
			let _ = std::fs::rename(&old, &bundle);	// 失敗したら退避した旧版を戻す
			return Err(UpdateError::Install(tr(Msg::DittoFailed, &[])));
		}
		let _ = std::fs::remove_dir_all(&old);
		Ok(())
	})();
	let _ = Command::new("/usr/bin/hdiutil").args(["detach", &device]).status();
	result
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn install(_: &PendingUpdate, _: &Path, _: Option<&Path>, _: &Path) -> Result<(), UpdateError> {
	Err(UpdateError::Install(tr(Msg::UnsupportedPlatform, &[])))
}

#[cfg(target_os = "windows")]
fn relaunch(exe_path: &Path) -> io::Result<()> {
	std::process::Command::new(exe_path).env_remove("ELECTRON_RUN_AS_NODE").spawn().map(|_| ())
}

#[cfg(target_os = "macos")]
fn relaunch(exe_path: &Path) -> io::Result<()> {
	let bundle = mac_bundle_path(exe_path).ok_or_else(|| io::Error::other(tr(Msg::NotInAppBundle, &[])))?;
	std::process::Command::new("/usr/bin/open").arg("-n").arg(bundle).spawn().map(|_| ())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn relaunch(_: &Path) -> io::Result<()> {
	Err(io::Error::other(tr(Msg::UnsupportedPlatform, &[])))
}

#[cfg(test)]
mod tests {
	use super::*;
	use detect::Platform;

	fn info() -> UpdateInfo {
		parse_update(br#"{"schema":1,"version":"1.2.0",
			"mac":{"asset":"L.dmg","sha256":"aa","size":1},"win":{"asset":"L.exe","sha256":"bb","size":2}}"#).unwrap()
	}

	#[test]
	fn parse_repo_url_accepts_github_top_page_forms() {
		let want = Some(("o".to_string(), "r".to_string()));
		assert_eq!(parse_repo_url("https://github.com/o/r"), want);
		assert_eq!(parse_repo_url("https://github.com/o/r/"), want);
		assert_eq!(parse_repo_url("  https://github.com/o/r.git "), want);
		assert_eq!(parse_repo_url("https://github.com/o/r/releases/tag/v1"), want);
	}

	#[test]
	fn parse_repo_url_rejects_other_hosts_and_broken_forms() {
		assert_eq!(parse_repo_url("https://example.com/o/r"), None);
		assert_eq!(parse_repo_url("http://github.com/o/r"), None);
		assert_eq!(parse_repo_url("https://github.com/o"), None);
		assert_eq!(parse_repo_url("https://github.com/o/r r"), None);
		assert_eq!(parse_repo_url(""), None);
	}

	#[test]
	fn tag_from_release_url_reads_the_version() {
		assert_eq!(tag_from_release_url("https://github.com/o/r/releases/tag/v0.2.0"), Some("0.2.0".to_string()));
		assert_eq!(tag_from_release_url("https://github.com/o/r/releases/tag/0.2.0?x=1"), Some("0.2.0".to_string()));
		assert_eq!(tag_from_release_url("https://github.com/o/r/releases"), None);
	}

	#[test]
	fn decide_picks_the_asset_for_the_platform_only_when_newer() {
		let p = decide(&info(), "1.1.9", Platform::Windows, "o", "r").unwrap();
		assert_eq!(p.url, "https://github.com/o/r/releases/latest/download/L.exe");
		assert_eq!(p.sha256, "bb");
		assert_eq!(decide(&info(), "1.1.9", Platform::Mac, "o", "r").unwrap().url, "https://github.com/o/r/releases/latest/download/L.dmg");
		assert_eq!(decide(&info(), "1.2.0", Platform::Mac, "o", "r"), None);
		assert_eq!(decide(&info(), "1.3.0", Platform::Mac, "o", "r"), None);
		assert_eq!(decide(&info(), "1.1.0", Platform::Other, "o", "r"), None);
	}

	#[test]
	fn decide_adds_the_win_config_only_for_windows() {
		let mut i = info();
		i.win_config = Some(UpdateAsset { asset: "L.shelf-config.json".to_string(), sha256: "cc".to_string(), size: 3 });
		let w = decide(&i, "1.1.9", Platform::Windows, "o", "r").unwrap();
		assert_eq!(w.config, Some(PendingFile { url: "https://github.com/o/r/releases/latest/download/L.shelf-config.json".to_string(), sha256: "cc".to_string() }));
		assert_eq!(decide(&i, "1.1.9", Platform::Mac, "o", "r").unwrap().config, None);
		assert_eq!(decide(&info(), "1.1.9", Platform::Windows, "o", "r").unwrap().config, None);	// 旧形式
		i.win_config.as_mut().unwrap().asset = "../c.json".to_string();
		assert_eq!(decide(&i, "1.1.9", Platform::Windows, "o", "r"), None);
	}

	#[test]
	fn swap_config_places_the_file_even_when_there_was_none() {
		let dir = std::env::temp_dir().join(format!("shelf_selfupdate_test_cfg_{}", std::process::id()));
		std::fs::create_dir_all(&dir).unwrap();
		let cur = dir.join("L.shelf-config.json");
		let new = dir.join("new.json");
		std::fs::write(&new, b"new").unwrap();
		assert_eq!(swap_config(&cur, &new).unwrap(), None);
		assert_eq!(std::fs::read(&cur).unwrap(), b"new");
		std::fs::write(&new, b"newer").unwrap();
		assert_eq!(swap_config(&cur, &new).unwrap(), Some(dir.join("L.shelf-config.json.old")));
		assert_eq!(std::fs::read(dir.join("L.shelf-config.json.old")).unwrap(), b"new");
		std::fs::remove_dir_all(&dir).unwrap();
	}

	#[test]
	fn decide_refuses_asset_names_that_escape_the_release_path() {
		let mut i = info();
		i.win.as_mut().unwrap().asset = "../x.exe".to_string();
		assert_eq!(decide(&i, "1.0.0", Platform::Windows, "o", "r"), None);
	}

	#[test]
	fn decide_skips_when_the_os_has_no_asset() {
		let mut i = info();
		i.mac = None;
		assert_eq!(decide(&i, "1.0.0", Platform::Mac, "o", "r"), None);
	}

	#[test]
	fn mac_bundle_path_finds_the_app_directory() {
		assert_eq!(mac_bundle_path(Path::new("/Applications/L.app/Contents/MacOS/L")), Some(PathBuf::from("/Applications/L.app")));
		assert_eq!(mac_bundle_path(Path::new("/x/target/debug/shelf")), None);
	}

	#[test]
	fn swap_file_replaces_and_keeps_the_old_one_aside() {
		let dir = std::env::temp_dir().join(format!("shelf_selfupdate_test_{}", std::process::id()));
		std::fs::create_dir_all(&dir).unwrap();
		let cur = dir.join("L.exe");
		let new = dir.join("new.bin");
		std::fs::write(&cur, b"old").unwrap();
		std::fs::write(&new, b"new").unwrap();
		swap_file(&cur, &new).unwrap();
		assert_eq!(std::fs::read(&cur).unwrap(), b"new");
		assert_eq!(std::fs::read(dir.join("L.exe.old")).unwrap(), b"old");
		std::fs::remove_dir_all(&dir).unwrap();
	}

	#[test]
	fn swap_file_restores_the_old_one_when_the_new_file_is_missing() {
		let dir = std::env::temp_dir().join(format!("shelf_selfupdate_test_restore_{}", std::process::id()));
		std::fs::create_dir_all(&dir).unwrap();
		let cur = dir.join("L.exe");
		std::fs::write(&cur, b"old").unwrap();
		assert!(swap_file(&cur, &dir.join("missing.bin")).is_err());
		assert_eq!(std::fs::read(&cur).unwrap(), b"old");
		std::fs::remove_dir_all(&dir).unwrap();
	}

	#[test]
	fn embedded_version_must_match_the_signed_one() {
		assert!(check_embedded_version("1.2.0", "1.2.0").is_ok());
		assert!(check_embedded_version("1.1.0", "1.2.0").is_err());
		assert!(check_embedded_version("", "1.2.0").is_err());
	}
}
