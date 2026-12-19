// ダウンロード処理。既定ブラウザで download_url を開く案は採らない。
//
// 理由：購入者チェック（案A＋チェックサム比較）を通過した「後」に URL をブラウザへ渡すと、
// アドレスバー・履歴にそのまま残り、検証を経ていない第三者へその URL を転送・再配布できて
// しまう。せっかくの購入者チェックの意味が薄れる。ダウンロードそのものをアプリ内で完結させ、
// URL を画面に一切出さない。
//
// HTTP クライアントクレート（reqwest 等）は追加しない。curl は mac 標準搭載・Windows は
// 10 の 1803 以降で標準搭載なので、dialog.rs と同じ考え方（OS 標準ツールをサブプロセスで
// 呼ぶだけ）で足りる。PATH 上の別の curl に化けないよう、絶対パスで呼ぶ。
//
// ダウンロード後は自動的に開く（mac: dmg を mount＆Finder表示、win: exe を起動）。
// 「機械が苦手な利用者でも exe/dmg→app をダブルクリックするだけ」に寄せるための判断
// （2026-09-12・作者確認）。build.md §5「自動ダウンロード＆インストールを作らない」は
// 拡張機能自身が別の拡張機能／VSIX を取得・導入する話で、脅威モデルが異なる：
// このツールは利用者が「更新を取得する」という単一目的のために自分の意思で起動するもので、
// 実行主体の意図は起動した時点で既に確定している。
// ⚠️ トレードオフとして、ダウンローダーが直後に取得物を実行するパターンは AV の
// ヒューリスティックにやや引っかかりやすくなる。ただし本来の目的（正規購入者への更新配布）
// そのものであり、多くの正規アップデーターも同じ動作をするため許容する。

use crate::i18n::{tr, Msg};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[cfg(target_os = "windows")]
pub const CURL: &str = r"C:\Windows\System32\curl.exe";
#[cfg(target_os = "macos")]
pub const CURL: &str = "/usr/bin/curl";

pub fn filename_from_url(url: &str) -> String {
	url.rsplit('/').next().filter(|s| !s.is_empty()).unwrap_or("installer").to_string()
}

/// URLに入っている空白・日本語などの非ASCII文字を%エンコードする。既に%エンコード済みの
/// 部分（`%XX`）と、URLの区切り文字はそのまま残す。配布ファイル名が日本語・空白入りだと、
/// 生のままではサーバーが404を返す場合があるための防御
pub fn encode_url(url: &str) -> String {
	const KEEP: &str = "-._~:/?#[]@!$&'()*+,;=%";
	let mut out = String::with_capacity(url.len());
	for b in url.bytes() {
		if b.is_ascii_alphanumeric() || KEEP.as_bytes().contains(&b) {
			out.push(b as char);
		}
		else {
			out.push_str(&format!("%{b:02X}"));
		}
	}
	out
}

/// Windows で子プロセスのコンソールウィンドウを出さない（GUIアプリから curl 等を呼ぶと
/// 黒い窓が一瞬ちらつくため）。mac では何もしない
pub fn hide_console(cmd: &mut Command) -> &mut Command {
	#[cfg(target_os = "windows")]
	{
		use std::os::windows::process::CommandExt;
		const CREATE_NO_WINDOW: u32 = 0x0800_0000;
		cmd.creation_flags(CREATE_NO_WINDOW);
	}
	cmd
}

/// curl の失敗を、終了コードだけでなく stderr（HTTPステータス等）も添えて文にする
pub fn curl_failure_message(status: &std::process::ExitStatus, stderr: &[u8]) -> String {
	let detail = String::from_utf8_lossy(stderr);
	let detail = detail.trim();
	// ExitStatus の表示は標準ライブラリの英語（"exit code: 37"）なので、終了コードの数値だけを差し込む
	let code = status.code().map_or_else(|| "?".to_string(), |c| c.to_string());
	if detail.is_empty() {
		tr(Msg::CurlFailed, &[&code])
	}
	else {
		tr(Msg::CurlFailedDetail, &[&code, &detail])
	}
}

/// 取得を中断されたことを表すエラー種別（`io::ErrorKind::Interrupted`）
pub fn is_cancelled(e: &io::Error) -> bool {
	e.kind() == io::ErrorKind::Interrupted
}

/// 公開URLへHEADを投げ、(HTTPステータス, Content-Length) を返す。生成ツールの公開後確認用。
/// リダイレクトは追従し、最後の応答の値を返す。長さが不明なら0
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub fn head_status(url: &str) -> io::Result<(u16, u64)> {
	let mut cmd = Command::new(CURL);
	cmd.args(["-sIL"]).arg(encode_url(url));
	let out = hide_console(&mut cmd).output()?;
	Ok(parse_head_output(&String::from_utf8_lossy(&out.stdout)))
}

/// `curl -sIL` の出力（リダイレクト分のヘッダが連なる）から、最後の応答のステータスと長さを取る
pub fn parse_head_output(text: &str) -> (u16, u64) {
	let (mut code, mut len) = (0u16, 0u64);
	for line in text.lines() {
		let line = line.trim();
		if line.starts_with("HTTP/") {
			code = line.split_whitespace().nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
			len = 0;
		}
		else if let Some((k, v)) = line.split_once(':')
			&& k.eq_ignore_ascii_case("content-length") { len = v.trim().parse().unwrap_or(0); }
	}
	(code, len)
}

/// `cancel` が立ったら curl を終了させ、途中のファイルを消して Interrupted を返す
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub fn download(url: &str, dest_dir: &Path, cancel: &AtomicBool) -> io::Result<PathBuf> {
	use std::io::Read;
	use std::process::Stdio;

	std::fs::create_dir_all(dest_dir)?;
	let out_path = dest_dir.join(filename_from_url(url));

	let mut cmd = Command::new(CURL);
	cmd.arg("-fsSL")	// 失敗時に非ゼロ終了・進捗メーター無し（エラーのみstderr）・リダイレクト追従
		.arg("-o").arg(&out_path)
		.arg(encode_url(url))
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::piped());
	let mut child = hide_console(&mut cmd).spawn()?;

	let status = loop {
		if cancel.load(Ordering::Relaxed) {
			let _ = child.kill();
			let _ = child.wait();
			let _ = std::fs::remove_file(&out_path);
			return Err(io::Error::new(io::ErrorKind::Interrupted, tr(Msg::Cancelled, &[])));
		}
		if let Some(status) = child.try_wait()? { break status; }
		std::thread::sleep(Duration::from_millis(100));
	};

	if !status.success() {
		let mut stderr = Vec::new();
		if let Some(mut e) = child.stderr.take() { let _ = e.read_to_end(&mut stderr); }
		let _ = std::fs::remove_file(&out_path);
		return Err(io::Error::other(curl_failure_message(&status, &stderr)));
	}
	Ok(out_path)
}

#[cfg(target_os = "macos")]
pub fn open_downloaded_file(path: &Path) -> io::Result<()> {
	// dmg なら mount して Finder ウィンドウまで開く（中の .app をドラッグする、
	// mac ソフト配布の標準的な導線）。pkg ならインストーラが、単体 app ならそのまま起動する
	// `ELECTRON_RUN_AS_NODE` が残っていると中身がElectron製の場合に誤動作する
	// （2026-11-16・Win実機で確認。launch.rs参照）ので、継承させず明示的に除去する
	Command::new("/usr/bin/open").arg(path).env_remove("ELECTRON_RUN_AS_NODE").spawn()?;
	Ok(())
}

#[cfg(target_os = "windows")]
pub fn open_downloaded_file(path: &Path) -> io::Result<()> {
	// Windows実機で検証済み（2026-09-17。legacy-app-patch.md参照）。exeをそのまま起動し、
	// インストーラのウィザードに委ねる
	Command::new(path).env_remove("ELECTRON_RUN_AS_NODE").spawn()?;
	Ok(())
}

/// URL を既定のブラウザ・メールソフトで開く
#[cfg(target_os = "macos")]
pub fn open_url(url: &str) -> io::Result<()> {
	Command::new("/usr/bin/open").arg(url).spawn()?;
	Ok(())
}

// `cmd /c start` は使わない。URL 中の `&` を cmd がコマンドの区切りと解釈するため
#[cfg(target_os = "windows")]
pub fn open_url(url: &str) -> io::Result<()> {
	use windows::Win32::UI::Shell::ShellExecuteW;
	use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
	use windows::core::{PCWSTR, w};

	let file: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
	let result = unsafe {
		ShellExecuteW(None, w!("open"), PCWSTR(file.as_ptr()), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL)
	};
	// ShellExecuteW は 32 以下が失敗
	let code = result.0 as isize;
	if code > 32 { Ok(()) }
	else { Err(io::Error::other(tr(Msg::UrlOpenFailed, &[&code]))) }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn open_url(_url: &str) -> io::Result<()> {
	Err(io::Error::other(tr(Msg::UnsupportedPlatform, &[])))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn encode_url_escapes_non_ascii_and_spaces_but_keeps_existing_escapes() {
		assert_eq!(encode_url("https://x.dev/a/大 阪.exe"), "https://x.dev/a/%E5%A4%A7%20%E9%98%AA.exe");
		assert_eq!(encode_url("https://x.dev/a%20b/c.exe"), "https://x.dev/a%20b/c.exe");
	}

	#[test]
	fn parse_head_output_takes_last_response() {
		let t = "HTTP/2 302\r\nlocation: x\r\ncontent-length: 5\r\n\r\nHTTP/2 200\r\nContent-Length: 329260005\r\n\r\n";
		assert_eq!(parse_head_output(t), (200, 329260005));
		assert_eq!(parse_head_output("HTTP/1.1 404 Not Found\r\n\r\n"), (404, 0));
		assert_eq!(parse_head_output(""), (0, 0));
	}

	#[test]
	fn filename_from_url_takes_last_segment() {
		assert_eq!(filename_from_url("https://example.com/dl/MyGameSetup.exe"), "MyGameSetup.exe");
	}

	#[test]
	fn filename_from_url_falls_back_when_no_segment() {
		assert_eq!(filename_from_url("https://example.com/"), "installer");
		assert_eq!(filename_from_url(""), "installer");
	}
}
