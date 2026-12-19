// Shelf生成ツール本体。判定ロジック・フォーマットは全てshelf_coreに委ね、ここは
// プロジェクトスキャン・インストーラー抽出・stubビルド・R2アップロードの配線だけを持つ。

mod extract;
mod gen_state;
mod project_scan;
mod patch;
mod r2;
mod signing_key;
mod stub_build;
mod timefmt;

use serde::{Deserialize, Serialize};
use shelf_core::manifest::{CircleInfo, OsArtifact, StoreInfo};
use std::path::{Path, PathBuf};
use tauri_plugin_dialog::DialogExt;

// --- フォルダ/ファイル選択（tauri-plugin-dialog。旧patch_gen_guiと同じchannel経由パターン） ---

#[tauri::command]
async fn select_folder(app: tauri::AppHandle) -> Option<String> {
	let (tx, rx) = std::sync::mpsc::channel();
	app.dialog().file().pick_folder(move |result| { let _ = tx.send(result); });
	rx.recv().ok().flatten().map(|p| p.to_string())
}

#[tauri::command]
async fn select_installer_files(app: tauri::AppHandle, exts: Vec<String>) -> Vec<String> {
	let (tx, rx) = std::sync::mpsc::channel();
	let exts: Vec<&str> = exts.iter().map(String::as_str).collect();
	app.dialog().file().add_filter("インストーラー", &exts).pick_files(move |result| { let _ = tx.send(result); });
	rx.recv().ok().flatten().unwrap_or_default().into_iter().map(|p| p.to_string()).collect()
}

#[tauri::command]
async fn select_image_file(app: tauri::AppHandle) -> Option<String> {
	let (tx, rx) = std::sync::mpsc::channel();
	app.dialog().file().add_filter("PNG画像", &["png"]).pick_file(move |result| { let _ = tx.send(result); });
	rx.recv().ok().flatten().map(|p| p.to_string())
}

#[tauri::command]
async fn select_single_file(app: tauri::AppHandle) -> Option<String> {
	let (tx, rx) = std::sync::mpsc::channel();
	app.dialog().file().pick_file(move |result| { let _ = tx.send(result); });
	rx.recv().ok().flatten().map(|p| p.to_string())
}

// --- プロジェクトスキャン ---

#[tauri::command]
fn scan_project_folder(path: String) -> project_scan::ProjectScanResult {
	project_scan::scan_project_folder(Path::new(&path))
}

#[tauri::command]
fn scan_build_installers(path: String) -> project_scan::BuildScanResult {
	project_scan::scan_build_installers(Path::new(&path))
}

// --- インストーラーからの購入者チェック用情報の抽出 ---

#[derive(Debug, Serialize)]
struct SettingSnExtractionResult {
	#[serde(rename = "checksumHex")]
	checksum_hex: String,
}

#[tauri::command]
async fn extract_setting_sn_from_dmg(dmg_path: String, setting_sn_file_name: String) -> Result<SettingSnExtractionResult, String> {
	tauri::async_runtime::spawn_blocking(move || {
		let asar_bytes = extract::extract_app_asar_from_dmg(Path::new(&dmg_path)).map_err(|e| e.to_string())?;
		let mut cursor = std::io::Cursor::new(asar_bytes);
		let setting_sn = shelf_core::asar::extract_from_reader(&mut cursor, &setting_sn_file_name).map_err(|e| e.to_string())?;
		Ok(SettingSnExtractionResult { checksum_hex: shelf_core::checksum::checksum_hex(&setting_sn) })
	}).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn extract_setting_sn_from_nsis_exe(exe_path: String, setting_sn_file_name: String) -> Result<SettingSnExtractionResult, String> {
	tauri::async_runtime::spawn_blocking(move || {
		let asar_bytes = extract::extract_app_asar_from_nsis_exe(Path::new(&exe_path)).map_err(|e| e.to_string())?;
		let mut cursor = std::io::Cursor::new(asar_bytes);
		let setting_sn = shelf_core::asar::extract_from_reader(&mut cursor, &setting_sn_file_name).map_err(|e| e.to_string())?;
		Ok(SettingSnExtractionResult { checksum_hex: shelf_core::checksum::checksum_hex(&setting_sn) })
	}).await.map_err(|e| e.to_string())?
}

// --- 旧版（Adobe AIR 製）の取り込み ---

#[derive(Debug, Serialize)]
struct AirLegacyResult {
	#[serde(rename = "checksumHex")]
	checksum_hex: String,
	version: Option<String>,
	/// application.xml の filename（旧版のインストール先名の候補）
	#[serde(rename = "fileName")]
	file_name: Option<String>,
}

/// 旧版の配布物（.air / dmg / exe）から、`META-INF/AIR/hash` のチェックサムと、版・名前を取り出す。
/// ファイルの読み取りと、7-Zip・hdiutil の呼び出しだけをする（ネットワークは使わない）
#[tauri::command]
async fn extract_air_legacy(path: String) -> Result<AirLegacyResult, String> {
	tauri::async_runtime::spawn_blocking(move || {
		let p = Path::new(&path);
		let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
		let (hash, xml) = match ext.as_str() {
			"dmg" => (extract::extract_air_hash_from_dmg(p), extract::extract_air_xml_from_dmg(p)),
			"air" | "exe" => (
				extract::extract_air_from_zip(p, extract::Target::AirHash),
				extract::extract_air_from_zip(p, extract::Target::AirXml),
			),
			_ => return Err("対応している拡張子は .air・.dmg・.exe です".to_string()),
		};
		let hash = hash.map_err(|e| e.to_string())?;
		let xml = xml.ok().map(|b| String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').to_string());
		Ok(AirLegacyResult {
			checksum_hex: shelf_core::checksum::checksum_hex(&hash),
			version: xml.as_deref().and_then(shelf_core::air::parse_version),
			file_name: xml.as_deref().and_then(shelf_core::air::parse_filename),
		})
	}).await.map_err(|e| e.to_string())?
}

/// ②フォールバック用：インストーラー本体のサンプリングチェックサム
/// （shelf_core::inspect::verify_legacy_installerが照合に使う形式と同じ）
#[tauri::command]
fn installer_checksum(path: String) -> Result<String, String> {
	shelf_core::checksum::sampled_file_checksum(Path::new(&path)).map_err(|e| e.to_string())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FileInfo {
	sha256: String,
	size: u64,
	mtime_ms: u64,
}

fn mtime_ms(md: &std::fs::Metadata) -> u64 {
	md.modified().ok()
		.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
		.map(|d| d.as_millis() as u64)
		.unwrap_or(0)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FileStat {
	size: u64,
	mtime_ms: u64,
}

/// ハッシュを取らずに、サイズと更新時刻だけ見る（画面の定期チェック用。ほぼ無料）
#[tauri::command]
fn file_stat(path: String) -> Result<FileStat, String> {
	let md = std::fs::metadata(&path).map_err(|e| e.to_string())?;
	Ok(FileStat {size: md.len(), mtime_ms: mtime_ms(&md)})
}

/// 最新版インストーラーのR2アップロードキー・マニフェストのOsArtifact（sha256・size）に使う、
/// ファイル全体のチェックサム（完全性検証用。installer_checksumのサンプリング版とは別目的）
#[tauri::command]
async fn file_info(path: String) -> Result<FileInfo, String> {
	tauri::async_runtime::spawn_blocking(move || {
		let path = Path::new(&path);
		let sha256 = shelf_core::checksum::file_checksum(path).map_err(|e| e.to_string())?;
		let md = std::fs::metadata(path).map_err(|e| e.to_string())?;
		Ok(FileInfo { sha256, size: md.len(), mtime_ms: mtime_ms(&md) })
	}).await.map_err(|e| e.to_string())?
}

/// ランチャーの出力先。Shelf本体はR2ではなくGitHubで配るので、ダウンロードフォルダへ出す
#[tauri::command]
fn default_output_dir(app: tauri::AppHandle) -> Result<String, String> {
	use tauri::Manager;
	app.path().download_dir().map(|p| p.to_string_lossy().to_string()).map_err(|e| e.to_string())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct UrlCheck {
	url: String,
	status: u16,
	length: u64,
}

/// 公開URLが実際に取れるか（ステータスとContent-Length）を確かめる。マニフェスト公開後の確認用
#[tauri::command]
async fn check_public_urls(urls: Vec<String>) -> Result<Vec<UrlCheck>, String> {
	tauri::async_runtime::spawn_blocking(move || {
		urls.into_iter().map(|url| {
			let (status, length) = shelf_core::download::head_status(&url).map_err(|e| e.to_string())?;
			Ok(UrlCheck { url, status, length })
		}).collect()
	}).await.map_err(|e| e.to_string())?
}

// --- 生成ツール自身の新しい版の通知 ---
// 通知だけ。取得も実行もしない（リリースページを開くのは利用者の操作）。

const GENERATOR_REPO_URL: &str = "https://github.com/famibee/AppShelf";

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct GeneratorUpdate {
	latest: String,
	current: String,
	url: String,
}

/// 最新リリースの版が今の版より新しければ返す。取得に失敗したら Err（画面は黙って無視してよい）
#[tauri::command]
async fn check_generator_update(app: tauri::AppHandle) -> Result<Option<GeneratorUpdate>, String> {
	let current = app.package_info().version.to_string();
	tauri::async_runtime::spawn_blocking(move || {
		let latest = shelf_core::self_update::fetch_latest_version(GENERATOR_REPO_URL).map_err(|e| e.to_string())?;
		Ok(latest.filter(|l| shelf_core::version::is_newer(l, &current)).map(|latest| GeneratorUpdate {
			url: format!("{GENERATOR_REPO_URL}/releases/latest"),
			latest,
			current,
		}))
	}).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
	shelf_core::download::open_url(&url).map_err(|e| e.to_string())
}

// --- 署名鍵 ---

#[tauri::command]
fn load_signing_public_key() -> Result<String, String> {
	signing_key::load_or_generate().map(|k| k.public_key_b64).map_err(|e| e.to_string())
}

// --- ランチャー生成 ---

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GenerateLegacyInput {
	app_name: String,
	#[serde(default)]
	win_install_dir_name: Option<String>,
	#[serde(default)]
	checksum: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GenerateAppInput {
	app_id: String,
	app_name: String,
	/// Windowsのインストール先フォルダ名。空・未指定ならapp_nameを使う（core側の判断）
	#[serde(default)]
	win_install_dir_name: Option<String>,
	setting_sn_file_name: String,
	#[serde(default)]
	checksum_setting: Vec<String>,
	/// 旧版（AIR 製）の検出情報。無ければ旧版は見ない
	#[serde(default)]
	legacy: Option<GenerateLegacyInput>,
	#[serde(default)]
	checksum_installer: Vec<String>,
	name: String,
	#[serde(default)]
	summary: String,
	#[serde(default)]
	icon_png_base64: String,
	version: String,
	#[serde(default)]
	mac: Option<OsArtifact>,
	#[serde(default)]
	win: Option<OsArtifact>,
	#[serde(default)]
	store: Option<StoreInfo>,
	#[serde(default)]
	event_only: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GenerateRequest {
	launcher_name: String,
	manifest_url: String,
	manual_url: String,
	circle: CircleInfo,
	apps: Vec<GenerateAppInput>,
	output_dir: String,
	/// ランチャーのアイコン（正方形のPNG画像）。未指定ならスタブ既定のアイコンのまま
	#[serde(default)]
	launcher_icon_path: Option<String>,
	/// ランチャー自身の配布先（GitHub リポジトリのトップページURL）。空なら自己更新なし
	#[serde(default)]
	launcher_repo_url: String,
	/// このランチャーの版（x.y.z）。配布先を指定したときは必須
	#[serde(default)]
	launcher_version: String,
	/// mac dmgのボリューム名（日本語可）と、出力ファイル名の基準（ASCII 英数字・`-`・`_`・`.` 以外は除く）
	volume_name: String,
}

/// 出力ファイル名（拡張子を除く）。GitHub のリリースは、添付ファイル名の ASCII 英数字・`.`・`-`・`_` 以外を
/// 取り除く／変える（日本語は消え、空白は `.` になる）。食い違わないよう、最初からその範囲に収める。
/// 何も残らなければ `Launcher`。ボリューム名（dmg を開いたときの表示）は変えない。
fn ascii_file_stem(name: &str) -> String {
	let s: String = name.chars()
		.map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else if c.is_whitespace() { '-' } else { '\0' })
		.filter(|&c| c != '\0').collect();
	let s = s.trim_matches(['.', '-', '_']).to_string();
	if s.is_empty() { "Launcher".to_string() } else { s }
}

#[cfg(test)]
mod file_stem_tests {
	use super::ascii_file_stem;
	#[test]
	fn keeps_ascii_and_turns_spaces_into_hyphens() {
		assert_eq!(ascii_file_stem("Famibee Game Launcher"), "Famibee-Game-Launcher");
	}
	#[test]
	fn drops_non_ascii_characters() {
		assert_eq!(ascii_file_stem("サンプル工房 作品ランチャー"), "Launcher");
		assert_eq!(ascii_file_stem("Famibee 作品ランチャー"), "Famibee");
	}
	#[test]
	fn never_returns_empty_or_path_separators() {
		assert_eq!(ascii_file_stem(""), "Launcher");
		assert_eq!(ascii_file_stem("../a/b"), "ab");
	}
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GenerateResult {
	mac_dmg_path: Option<String>,
	mac_skipped_reason: Option<String>,
	win_exe_path: Option<String>,
	/// exe と同じ名前の設定ファイル（`<名前>.shelf-config.json`）
	win_config_path: Option<String>,
	/// exe と設定ファイルをまとめた zip（プレイヤーへ配るのはこれ）
	win_zip_path: Option<String>,
	win_skipped_reason: Option<String>,
	manifest_json: String,
	manifest_signature_b64: String,
	manifest_public_key_b64: String,
	/// 自己更新用の `launcher-update.json`（と `.sig`）を出力フォルダへ書いたときのパス
	update_file_path: Option<String>,
}

#[tauri::command]
async fn generate_launchers(app: tauri::AppHandle, request: GenerateRequest) -> Result<GenerateResult, String> {
	use tauri::Manager;
	let stubs = stub_build::stubs_dir(&app.path().resource_dir().map_err(|e| e.to_string())?);
	tauri::async_runtime::spawn_blocking(move || generate_launchers_blocking(request, &stubs))
		.await
		.map_err(|e| e.to_string())?
}

fn generate_launchers_blocking(request: GenerateRequest, stubs: &Path) -> Result<GenerateResult, String> {
	let key_info = signing_key::load_or_generate().map_err(|e| e.to_string())?;

	let repo_url = request.launcher_repo_url.trim().to_string();
	let launcher_version = request.launcher_version.trim().to_string();
	if !repo_url.is_empty() {
		if shelf_core::self_update::parse_repo_url(&repo_url).is_none() {
			return Err("ランチャー配布先のURLは、https://github.com/<ユーザー名>/<リポジトリ名> の形で入力してください".to_string());
		}
		let valid_version = !launcher_version.is_empty()
			&& launcher_version.split('.').count() == 3
			&& launcher_version.split('.').all(|p| p.parse::<u64>().is_ok());
		if !valid_version {
			return Err("ランチャーの版は、1.0.0 のように数字3つをドットでつないで入力してください（配布先を指定したときは必須）".to_string());
		}
	}
	let self_update_on = !repo_url.is_empty();

	let embedded = shelf_core::config::EmbeddedConfig {
		schema: 1,
		launcher_name: request.launcher_name.clone(),
		manifest_url: request.manifest_url.clone(),
		manifest_public_key: key_info.public_key_b64.clone(),
		manual_url: request.manual_url.clone(),
		launcher_repo_url: if self_update_on { repo_url.clone() } else { String::new() },
		launcher_version: if self_update_on { launcher_version.clone() } else { String::new() },
		apps: request.apps.iter().map(|a| shelf_core::config::AppEntry {
			app_id: a.app_id.clone(),
			app_name: a.app_name.clone(),
			win_install_dir_name: a.win_install_dir_name.clone().filter(|n| !n.trim().is_empty()),
			setting_sn_file_name: a.setting_sn_file_name.clone(),
			checksum_setting: a.checksum_setting.clone(),
			checksum_installer: a.checksum_installer.clone(),
			legacy: a.legacy.as_ref().filter(|l| !l.app_name.trim().is_empty() && !l.checksum.is_empty()).map(|l| shelf_core::config::LegacyEntry {
				app_name: l.app_name.trim().to_string(),
				win_install_dir_name: l.win_install_dir_name.clone().filter(|n| !n.trim().is_empty()),
				checksum: l.checksum.clone(),
			}),
		}).collect(),
	};
	let config_json = serde_json::to_string(&embedded).map_err(|e| e.to_string())?;

	let manifest = shelf_core::manifest::Manifest {
		schema: 1,
		generated_at: timefmt::iso8601_utc(std::time::SystemTime::now()),
		circle: request.circle.clone(),
		apps: request.apps.iter().map(|a| shelf_core::manifest::ManifestApp {
			app_id: a.app_id.clone(),
			name: a.name.clone(),
			summary: a.summary.clone(),
			icon_png_base64: a.icon_png_base64.clone(),
			latest: shelf_core::manifest::LatestRelease {
				version: a.version.clone(),
				mac: a.mac.clone(),
				win: a.win.clone(),
			},
			store: a.store.clone(),
			event_only: a.event_only,
		}).collect(),
	};
	let manifest_json = serde_json::to_string(&manifest).map_err(|e| e.to_string())?;
	let manifest_signature_b64 = shelf_core::manifest::sign_body(&key_info.signing_key, manifest_json.as_bytes());

	let output_dir = Path::new(&request.output_dir);
	std::fs::create_dir_all(output_dir).map_err(|e| e.to_string())?;

	let icon_path: Option<PathBuf> = request.launcher_icon_path.as_deref()
		.filter(|p| !p.is_empty()).map(PathBuf::from);
	if let Some(p) = &icon_path
		&& !p.is_file() {
			return Err(format!("アイコン画像が見つからない: {}", p.display()));
		}

	// 出力ファイル名は ASCII だけにする（日本語名は GitHub のリリースが「default.exe」等に変名し、更新ファイルと食い違うため）
	let file_stem = ascii_file_stem(&request.volume_name);

	// dmg の作成と再署名は mac の標準コマンドが要る。Windows では win 版だけを作る
	let (mac_dmg_path, mac_skipped_reason) = if cfg!(target_os = "macos") {
		let app_template = stub_build::unpack_mac_stub(stubs).map_err(|e| e.to_string())?;
		let out_dmg = output_dir.join(format!("{file_stem}.dmg"));
		let result = stub_build::stamp_and_resign_mac_app(&app_template, &config_json, &request.volume_name, &out_dmg, icon_path.as_deref());
		// app_templateは一時ディレクトリ内（unpack_mac_stubが作ったもの）。
		// stamp_and_resign_mac_appは複製元として参照するだけで消さないので、ここで片付ける
		if let Some(dir) = app_template.parent() { let _ = std::fs::remove_dir_all(dir); }
		result.map_err(|e| e.to_string())?;
		(Some(out_dmg.to_string_lossy().to_string()), None)
	}
	else {
		(None, Some("mac向けの配布物（dmg）は、mac の生成ツールでだけ作れます".to_string()))
	};

	// Win: 共通の exe（無加工）と、別ファイルの設定、その 2 つをまとめた zip
	let (win_exe_path, win_config_path, win_zip_path, win_skipped_reason) = match stub_build::find_win_stub(stubs) {
		Some(stub_exe) => {
			let out_exe = output_dir.join(format!("{file_stem}.exe"));
			let config_path = stub_build::write_win_package(&stub_exe, &config_json, &out_exe, icon_path.as_deref()).map_err(|e| e.to_string())?;
			let out_zip = output_dir.join(format!("{file_stem}-win.zip"));
			stub_build::zip_win_package(&out_exe, &config_path, &out_zip).map_err(|e| e.to_string())?;
			let s = |p: &Path| p.to_string_lossy().to_string();
			(Some(s(&out_exe)), Some(s(&config_path)), Some(s(&out_zip)), None)
		}
		None => (None, None, None, Some("win向けのランチャー本体が、この生成ツールに同梱されていません".to_string())),
	};

	// 自己更新用の更新ファイル（配布物のファイル名・sha256を、マニフェストと同じ鍵で署名する）。
	// 制作者が、dmg・exeと一緒に GitHub のリリースへ添付する
	let update_file_path = if self_update_on {
		let asset = |path: &Option<String>| -> Result<Option<shelf_core::self_update::UpdateAsset>, String> {
			let Some(p) = path else { return Ok(None); };
			let p = Path::new(p);
			let md = std::fs::metadata(p).map_err(|e| e.to_string())?;
			Ok(Some(shelf_core::self_update::UpdateAsset {
				asset: p.file_name().unwrap_or_default().to_string_lossy().to_string(),
				sha256: shelf_core::checksum::file_checksum(p).map_err(|e| e.to_string())?,
				size: md.len(),
			}))
		};
		let info = shelf_core::self_update::UpdateInfo {
			schema: 1,
			version: launcher_version.clone(),
			mac: asset(&mac_dmg_path)?,
			win: asset(&win_exe_path)?,
			win_config: asset(&win_config_path)?,
		};
		let body = serde_json::to_string(&info).map_err(|e| e.to_string())?;
		let sig = shelf_core::manifest::sign_body(&key_info.signing_key, body.as_bytes());
		let path = output_dir.join(shelf_core::self_update::UPDATE_FILE);
		std::fs::write(&path, &body).map_err(|e| e.to_string())?;
		std::fs::write(output_dir.join(format!("{}.sig", shelf_core::self_update::UPDATE_FILE)), &sig).map_err(|e| e.to_string())?;
		Some(path.to_string_lossy().to_string())
	}
	else { None };

	Ok(GenerateResult {
		mac_dmg_path,
		mac_skipped_reason,
		win_exe_path,
		win_config_path,
		win_zip_path,
		win_skipped_reason,
		manifest_json,
		manifest_signature_b64,
		manifest_public_key_b64: key_info.public_key_b64,
		update_file_path,
	})
}

pub fn run() {
	tauri::Builder::default()
		.plugin(tauri_plugin_dialog::init())
		.invoke_handler(tauri::generate_handler![
			select_folder,
			select_installer_files,
			select_single_file,
			select_image_file,
			scan_project_folder,
			scan_build_installers,
			extract_setting_sn_from_dmg,
			extract_setting_sn_from_nsis_exe,
			extract_air_legacy,
			installer_checksum,
			file_info,
			file_stat,
			check_public_urls,
			default_output_dir,
			load_signing_public_key,
			check_generator_update,
			open_url,
			generate_launchers,
			r2::r2_load_config,
			r2::r2_save_config,
			r2::r2_public_url,
			r2::r2_object_exists,
			r2::r2_list_objects,
			r2::r2_delete_others_with_prefix,
			r2::r2_delete_not_in,
			patch::patch_inspect,
			patch::patch_check,
			r2::r2_get_text,
			patch::patch_set_update_check_url,
			r2::r2_upload_file,
			r2::r2_upload_bytes,
			r2::r2_delete_object,
			gen_state::load_gen_state,
			gen_state::save_gen_state,
		])
		.run(tauri::generate_context!())
		.expect("error while running tauri application");
}
