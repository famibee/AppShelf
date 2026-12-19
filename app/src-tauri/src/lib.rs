// Shelf（ランチャー）本体。判定ロジックは全て shelf_core 側にあり、ここは
// Tauriコマンドへの薄い配線と、状態管理・イベント通知だけを担う（Lockstepと同じ作り）。

use serde::Serialize;
use shelf_core::i18n::{self, tr, Msg};
use shelf_core::{checksum, config, detect, download, inspect, install, launch, manifest, self_update, status, version};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

struct AppState {
	config: config::EmbeddedConfig,
	manifest: Mutex<Option<manifest::Manifest>>,
	/// この起動で取得に成功したか。前回の情報（キャッシュ）だけなら false
	fetched: AtomicBool,
	/// 取得中のアプリごとのキャンセル旗（`cancel_download` が立てる）
	cancels: Mutex<std::collections::HashMap<String, Arc<AtomicBool>>>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct CardDto {
	app_id: String,
	app_name: String,
	icon_png_base64: String,
	summary: String,
	status: String,
	installed_version: Option<String>,
	/// 旧版（AIR 製）の版。新版は未インストールで、旧版だけが確認できたときだけ入る
	legacy_version: Option<String>,
	latest_version: Option<String>,
	/// 最新の版が手元の版より新しい（どちらかが読めなければfalse）
	latest_is_newer: bool,
	event_only: bool,
	/// このOS向けの配布物が最新の情報にあるか（無ければ更新を尋ねない）
	has_artifact: bool,
	/// この起動で取得した最新の情報に、この作品が載っていない（取り直しても変わらないので「再試行」を出さない）
	unlisted: bool,
	store_label: Option<String>,
	store_url: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct InitialView {
	launcher_name: String,
	/// ランチャー自身の版（空なら出さない）。更新されたかが、画面で分かるようにする
	launcher_version: String,
	manual_url: String,
	#[serde(flatten)]
	circle: Option<CircleDto>,
	cards: Vec<CardDto>,
}

/// 画面下に出すサークルの情報。起動時は `InitialView`、取り直した後は `circle-changed` で渡す
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct CircleDto {
	circle_name: String,
	circle_site_url: String,
	circle_support_url: String,
	circle_email: String,
}

fn circle_dto(manifest: &manifest::Manifest) -> CircleDto {
	let c = &manifest.circle;
	CircleDto {
		circle_name: c.name.clone(),
		circle_site_url: c.site_url.clone(),
		circle_support_url: c.support_url.clone(),
		circle_email: c.email.clone(),
	}
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct DownloadProgress {
	app_id: String,
	received: u64,
	total: u64,
}

/// 検出先ディレクトリ。開発・検証時にSHELF_MAC_APPS_DIRで実機の/Applicationsを
/// 汚さずに差し替えられる（dev-fixtures/fake-install を指す運用。Lockstepの
/// 「起動時のロール切り替え」と同じ、UI操作なしで検証するための仕組み）
fn mac_apps_dir() -> PathBuf {
	std::env::var("SHELF_MAC_APPS_DIR").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("/Applications"))
}

fn win_dirs() -> Vec<PathBuf> {
	if let Ok(dir) = std::env::var("SHELF_WIN_DIRS") {
		return dir.split(';').map(PathBuf::from).collect();
	}
	detect::win_install_base_dirs_from_env()
}

fn status_label(status: &status::CardStatus) -> String {
	match status {
		status::CardStatus::Checking => "checking",
		status::CardStatus::UpToDate => "upToDate",
		status::CardStatus::UpdateAvailable => "updateAvailable",
		status::CardStatus::ArchMigration => "archMigration",
		status::CardStatus::LegacyOwned => "legacyOwned",
		status::CardStatus::NoUpdateForOs => "noUpdateForOs",
		status::CardStatus::NotGenuine => "notGenuine",
		status::CardStatus::NeedsConfirmation => "needsConfirmation",
		status::CardStatus::NotInstalled { event_only: true } => "notInstalledEventOnly",
		status::CardStatus::NotInstalled { event_only: false } => "notInstalled",
		status::CardStatus::ManifestError { locally_installed: true } => "manifestErrorInstalled",
		status::CardStatus::ManifestError { locally_installed: false } => "manifestError",
	}
	.to_string()
}

fn build_card(entry: &config::AppEntry, manifest: Option<&manifest::Manifest>, fetched: bool) -> CardDto {
	let platform = detect::host_platform();
	let local = inspect::inspect_local(entry, platform, &mac_apps_dir(), &win_dirs());
	let manifest_app = manifest.and_then(|m| m.app(&entry.app_id));
	let artifact = manifest_app.and_then(|a| a.for_platform(platform));
	let card_status = status::decide_status_for_os(&local, manifest_app, artifact);

	let installed_version = match &local {
		inspect::LocalState::Installed { version, .. } => version.clone(),
		inspect::LocalState::NotGenuine { version, .. } => version.clone(),
		inspect::LocalState::NeedsConfirmation { version } => version.clone(),
		_ => None,
	};

	let legacy_version = match &local {
		inspect::LocalState::LegacyOwned { version } => version.clone(),
		_ => None,
	};

	let latest_version = manifest_app.map(|a| a.latest.version.clone());
	let latest_is_newer = matches!((&latest_version, &installed_version), (Some(l), Some(i)) if version::is_newer(l, i));

	CardDto {
		app_id: entry.app_id.clone(),
		app_name: entry.app_name.clone(),
		icon_png_base64: manifest_app.map(|a| a.icon_png_base64.clone()).unwrap_or_default(),
		summary: manifest_app.map(|a| a.summary.clone()).unwrap_or_default(),
		status: status_label(&card_status),
		installed_version,
		legacy_version,
		latest_version,
		latest_is_newer,
		event_only: manifest_app.map(|a| a.event_only).unwrap_or(false),
		has_artifact: artifact.is_some(),
		unlisted: fetched && manifest_app.is_none(),
		store_label: manifest_app.and_then(|a| a.store.as_ref()).map(|s| s.label.clone()),
		store_url: manifest_app.and_then(|a| a.store.as_ref()).map(|s| s.url.clone()),
	}
}

/// 設定の保存先は全ランチャー共通なので、キャッシュは取得元と公開鍵ごとに分ける
fn manifest_cache_path(app: &AppHandle, config: &config::EmbeddedConfig) -> Option<PathBuf> {
	let source = format!("{}\n{}", config.manifest_url, config.manifest_public_key);
	let name = format!("manifest-cache-{}.json", &checksum::checksum_hex(source.as_bytes())[..16]);
	app.path().app_config_dir().ok().map(|dir| dir.join(name))
}

#[tauri::command]
fn initial_view(app: AppHandle, state: tauri::State<'_, AppState>) -> InitialView {
	let cached = manifest_cache_path(&app, &state.config).and_then(|p| manifest::load_cached(&p));
	if let Some(m) = &cached {
		*state.manifest.lock().unwrap() = Some(m.clone());
	}
	let manifest = state.manifest.lock().unwrap().clone();

	let cards = state.config.apps.iter().map(|entry| build_card(entry, manifest.as_ref(), state.fetched.load(Ordering::Relaxed))).collect();

	InitialView {
		launcher_name: state.config.launcher_name.clone(),
		launcher_version: state.config.launcher_version.trim().to_string(),
		manual_url: state.config.manual_url.clone(),
		circle: manifest.as_ref().map(circle_dto),
		cards,
	}
}

/// マニフェストを取り直し、全カードの状態を再計算して `card-changed` イベントで流す。
/// 取得・検証に失敗した場合はキャッシュ（既にあれば）に基づく表示を維持し、失敗の理由を返す。
#[tauri::command]
async fn refresh(app: AppHandle, state: tauri::State<'_, AppState>) -> Result<(), String> {
	let manifest_url = state.config.manifest_url.clone();
	let public_key = state.config.manifest_public_key.clone();
	let cache_path = manifest_cache_path(&app, &state.config);

	let fetch_result = tauri::async_runtime::spawn_blocking(move || {
		manifest::fetch_and_verify(&manifest_url, &public_key)
	})
	.await
	.map_err(|e| e.to_string())?;

	let mut failure = None;
	match fetch_result {
		Ok((m, raw)) => {
			if let Some(path) = &cache_path {
				let _ = manifest::save_cache(path, &raw);
			}
			*state.manifest.lock().unwrap() = Some(m);
			state.fetched.store(true, Ordering::Relaxed);
		}
		Err(e) => {
			// 既存のキャッシュ・状態を維持したまま、理由を呼び出し元へ返す
			// （ManifestErrorのカードはbuild_card側が"manifest"のOption次第で出す）
			log::warn!("{e}");
			failure = Some(e.to_string());
		}
	}

	let manifest = state.manifest.lock().unwrap().clone();
	for entry in &state.config.apps {
		let card = build_card(entry, manifest.as_ref(), state.fetched.load(Ordering::Relaxed));
		let _ = app.emit("card-changed", &card);
	}
	if let Some(m) = &manifest {
		let _ = app.emit("circle-changed", &circle_dto(m));
	}
	failure.map_or(Ok(()), Err)
}

#[tauri::command]
fn launch_app(app: AppHandle, state: tauri::State<'_, AppState>, app_id: String) -> Result<(), String> {
	let entry = state.config.apps.iter().find(|a| a.app_id == app_id)
		.ok_or_else(|| tr(Msg::UnknownAppId, &[]))?;
	let platform = detect::host_platform();
	let install_path = detect::find_installed_app(entry.install_dir_name(platform), platform, &mac_apps_dir(), &win_dirs())
		.ok_or_else(|| tr(Msg::NotInstalled, &[]))?;

	launch::launch_installed_app(&install_path, platform, &entry.app_name)
		.map_err(|e| e.to_string())?;

	if let Some(window) = app.get_webview_window("main") {
		let _ = window.close();
	}
	Ok(())
}

#[tauri::command]
async fn install_update(app: AppHandle, state: tauri::State<'_, AppState>, app_id: String) -> Result<String, String> {
	let entry = state.config.apps.iter().find(|a| a.app_id == app_id)
		.ok_or_else(|| tr(Msg::UnknownAppId, &[]))?
		.clone();
	let manifest = state.manifest.lock().unwrap().clone()
		.ok_or_else(|| tr(Msg::NoManifest, &[]))?;
	let manifest_app = manifest.app(&entry.app_id)
		.ok_or_else(|| tr(Msg::NoAppInManifest, &[]))?;
	let platform = detect::host_platform();
	let artifact = manifest_app.for_platform(platform)
		.ok_or_else(|| tr(Msg::NoOsDist, &[]))?
		.clone();

	let dest_dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("downloads");
	let app_name = entry.app_name.clone();
	let apps_dir = mac_apps_dir();

	// 進捗は取得先ファイルの大きさを定期的に見て知らせる。前回の残りがあると100%に見えるので先に消す
	let part = dest_dir.join(download::filename_from_url(&artifact.url));
	let _ = std::fs::remove_file(&part);
	let done = Arc::new(AtomicBool::new(false));
	let watcher = {
		let (app, app_id, done, total) = (app.clone(), app_id.clone(), done.clone(), artifact.size);
		std::thread::spawn(move || {
			while !done.load(Ordering::Relaxed) {
				if let Ok(meta) = std::fs::metadata(&part) {
					let _ = app.emit("download-progress", DownloadProgress { app_id: app_id.clone(), received: meta.len(), total });
				}
				std::thread::sleep(Duration::from_millis(250));
			}
		})
	};

	let cancel = Arc::new(AtomicBool::new(false));
	state.cancels.lock().unwrap().insert(app_id.clone(), cancel.clone());
	let result = tauri::async_runtime::spawn_blocking(move || {
		install::install_update(&artifact, &app_name, &dest_dir, &apps_dir, &cancel)
	})
	.await;
	state.cancels.lock().unwrap().remove(&app_id);
	done.store(true, Ordering::Relaxed);
	let _ = watcher.join();
	let outcome = match result.map_err(|e| e.to_string())? {
		Ok(o) => o,
		Err(install::InstallError::Cancelled) => return Ok("cancelled".to_string()),
		Err(e) => return Err(e.to_string()),
	};

	// 結果を反映した最新カードを通知する
	let manifest_opt = state.manifest.lock().unwrap().clone();
	let card = build_card(&entry, manifest_opt.as_ref(), state.fetched.load(Ordering::Relaxed));
	let _ = app.emit("card-changed", &card);

	match outcome {
		install::InstallOutcome::Installed => Ok("installed".to_string()),
		install::InstallOutcome::DownloadedOnly { open_error: None, .. } => Ok("downloadedOnly".to_string()),
		install::InstallOutcome::DownloadedOnly { open_error: Some(e), .. } => Ok(format!("openFailed:{e}")),
	}
}

/// 取得中のダウンロードを中断する。取得中でなければ何もしない
#[tauri::command]
fn cancel_download(state: tauri::State<'_, AppState>, app_id: String) {
	if let Some(flag) = state.cancels.lock().unwrap().get(&app_id) {
		flag.store(true, Ordering::Relaxed);
	}
}

/// ②フォールバック：自動検出（setting.sn抽出）に失敗したアプリ向けに、購入者自身に
/// 当時のインストーラー本体を選んでもらい、埋め込み済みのチェックサムと照合する。
/// 一致してもカードの状態（LocalState）そのものは変えず、結果も保存しない——このフォールバックが
/// 確かめるのは「過去に正規購入した証拠が出せるか」だけで、現在インストールされている
/// ものの真正性までは証明しない。一致した場合は、画面側がその場で最新版への更新を尋ねる
#[tauri::command]
async fn pick_legacy_installer(app: tauri::AppHandle, state: tauri::State<'_, AppState>, app_id: String) -> Result<String, String> {
	let (app_name, checksums) = {
		let entry = state.config.apps.iter().find(|a| a.app_id == app_id)
			.ok_or_else(|| tr(Msg::UnknownAppId, &[]))?;
		(entry.app_name.clone(), entry.checksum_installer.clone())
	};

	// フォアグラウンドのアプリ自身が出す標準ダイアログ（旧osascript方式は、バックグラウンドの
	// 別プロセスが出すダイアログがキーボードフォーカスを取れない問題があった）
	let ext = if cfg!(target_os = "macos") { "dmg" } else { "exe" };
	let (tx, rx) = std::sync::mpsc::channel();
	app.dialog().file()
		.set_title(tr(Msg::PickInstallerTitle, &[&app_name, &ext]))
		.add_filter(tr(Msg::InstallerFilter, &[]), &[ext])
		.pick_file(move |result| { let _ = tx.send(result); });
	let Some(file) = rx.recv().ok().flatten() else {
		return Ok("cancelled".to_string());
	};
	let path = file.into_path().map_err(|e| e.to_string())?;

	let matched = inspect::verify_legacy_installer(&path, &checksums)
		.map_err(|e| e.to_string())?;
	Ok(if matched { "confirmed".to_string() } else { "mismatch".to_string() })
}

/// 起動時の自己更新。埋め込み設定に配布先（GitHub）と版があるときだけ動く。
/// 署名付きの更新ファイルを見て、自分より新しければ取得・検証・差し替えをして再起動する。
/// 戻り値: "disabled"（無効）／"upToDate"。更新したときは、新しいランチャーを起動して終了する
#[tauri::command]
async fn launcher_self_update(app: AppHandle, state: tauri::State<'_, AppState>) -> Result<String, String> {
	let cfg = state.config.clone();
	let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
	if cfg.launcher_repo_url.trim().is_empty() || cfg.launcher_version.trim().is_empty() || !self_update::can_self_update(&exe_path) {
		return Ok("disabled".to_string());
	}
	let platform = detect::host_platform();
	let pending = tauri::async_runtime::spawn_blocking(move || self_update::check(&cfg, platform))
		.await.map_err(|e| e.to_string())?
		.map_err(|e| e.to_string())?;
	let Some(pending) = pending else { return Ok("upToDate".to_string()); };

	let _ = app.emit("launcher-updating", &pending.version);
	let work_dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("launcher-update");
	let cancel = AtomicBool::new(false);
	tauri::async_runtime::spawn_blocking(move || self_update::apply(&pending, &exe_path, &work_dir, &cancel))
		.await.map_err(|e| e.to_string())?
		.map_err(|e| e.to_string())?;
	app.exit(0);
	Ok("updating".to_string())
}

/// ダウンロード先のフォルダを、OSのファイル管理（エクスプローラー・Finder）で開く。
/// 開く場所はここで決め、画面側からパスを受け取らない
#[tauri::command]
fn open_download_folder(app: AppHandle) -> Result<(), String> {
	let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("downloads");
	download::open_url(&dir.to_string_lossy()).map_err(|e| e.to_string())
}

/// 表示言語の記録先。画面が決めた言語を、設定を読む前に出るダイアログ（起動の失敗など）のために残す
fn language_file(app: &AppHandle) -> Option<PathBuf> {
	app.path().app_config_dir().ok().map(|d| d.join("language"))
}

/// 起動時の言語。前回に画面が決めた言語があればそれ、なければ環境変数（LC_ALL・LC_MESSAGES・LANGUAGE・LANG）、
/// どれも対応外なら英語。画面が始まると、画面側が OS の言語（または利用者の選択）で上書きする（`set_language`）
fn init_language(app: &AppHandle) {
	let saved = language_file(app).and_then(|p| std::fs::read_to_string(p).ok()).and_then(|c| i18n::Lang::from_code(c.trim()));
	let lang = saved.unwrap_or_else(|| {
		let tags: Vec<String> = ["LC_ALL", "LC_MESSAGES", "LANGUAGE", "LANG"].iter()
			.filter_map(|k| std::env::var(k).ok())
			.flat_map(|v| v.split(':').map(str::to_string).collect::<Vec<_>>())
			.collect();
		i18n::Lang::detect(&tags)
	});
	i18n::set_current(lang);
}

/// 画面が決めた表示言語を、Rust 側のメッセージにも反映して記録する。コードは app/ui/i18n と同じ
#[tauri::command]
fn set_language(app: AppHandle, lang: String) -> Result<(), String> {
	let l = i18n::Lang::from_code(&lang).ok_or_else(|| format!("unknown language: {lang}"))?;
	i18n::set_current(l);
	if let Some(path) = language_file(&app) {
		if let Some(dir) = path.parent() { let _ = std::fs::create_dir_all(dir); }
		let _ = std::fs::write(path, l.code());	// 記録できなくても、表示には影響しない
	}
	Ok(())
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
	download::open_url(&url).map_err(|e| e.to_string())
}

pub fn run() {
	tauri::Builder::default()
		.plugin(tauri_plugin_dialog::init())
		.setup(|app| {
			let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
			init_language(app.handle());
			let config = match config::load(&exe_path) {
				Ok(c) => c,
				Err(e) => {
					// 設定を埋め込む前のスタブを直接開いた場合など。panicで落とさず理由を示して終了する
					let handle = app.handle().clone();
					for w in app.webview_windows().values() { let _ = w.hide(); }
					app.dialog().message(tr(Msg::ConfigDialog, &[&e]))
						.title(tr(Msg::DialogTitle, &[]))
						.kind(tauri_plugin_dialog::MessageDialogKind::Error)
						.show(move |_| handle.exit(1));
					return Ok(());
				}
			};
			// 前回の自己更新で退避した旧版の残りを消す
			self_update::cleanup_leftovers(&exe_path);
			// ウィンドウのタイトルバー・タスクバーに出る名前は、サークルが付けたランチャー名に、ランチャーの版を添えたもの
			// （自己更新で版が変わったことが、タイトルバーで分かる）
			if !config.launcher_name.is_empty() {
				let version = config.launcher_version.trim();
				let title = if version.is_empty() { config.launcher_name.clone() } else { format!("{} v{}", config.launcher_name, version) };
				for w in app.webview_windows().values() { let _ = w.set_title(&title); }
			}
			app.manage(AppState { config, manifest: Mutex::new(None), fetched: AtomicBool::new(false), cancels: Mutex::new(Default::default()) });
			Ok(())
		})
		.invoke_handler(tauri::generate_handler![
			initial_view,
			refresh,
			launch_app,
			install_update,
			cancel_download,
			pick_legacy_installer,
			launcher_self_update,
			open_url,
			open_download_folder,
			set_language,
		])
		.run(tauri::generate_context!())
		.expect("error while running tauri application");
}
