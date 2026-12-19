// 配布用ランチャー本体（Win exe・mac app/dmg）への、サークル固有の設定の埋め込み。
// 本体（スタブ）は生成ツールのビルド時に作って同梱する（scripts/build.mjs の stubs）。
// 生成ツールと本体が同じソースから一緒に作られるので、設定の形式がずれない。
// 利用者の機器には Rust も Node も要らない。

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug)]
pub enum StubBuildError {
	Io(io::Error),
	BuildFailed(String),
}

impl std::fmt::Display for StubBuildError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Io(e) => write!(f, "入出力エラー: {e}"),
			Self::BuildFailed(m) => write!(f, "{m}"),
		}
	}
}

impl From<io::Error> for StubBuildError {
	fn from(e: io::Error) -> Self { Self::Io(e) }
}

/// 同梱スタブの置き場。開発中（`tauri dev`・`cargo test`）はソースツリー内、
/// 配布版はアプリのリソースフォルダ内
pub fn stubs_dir(resource_dir: &Path) -> PathBuf {
	if cfg!(debug_assertions) {
		Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/stubs")
	}
	else {
		resource_dir.join("stubs")
	}
}

/// PNG画像を、.appの`Resources/icon.icns`として差し替える（sips・iconutilはmac標準）。
/// 署名の前に呼ぶこと。正方形でない画像は短辺基準で中央切り出しではなく、そのまま
/// 各サイズへ拡縮する（歪むので、呼び出し側で正方形の画像を求めている）。
pub fn replace_mac_icon(png: &Path, icns_out: &Path) -> Result<(), StubBuildError> {
	static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
	let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
	let work = std::env::temp_dir().join(format!("shelf_gen_icon_{}_{seq}", std::process::id()));
	let _ = std::fs::remove_dir_all(&work);
	let iconset = work.join("icon.iconset");
	std::fs::create_dir_all(&iconset)?;
	let result = (|| -> Result<(), StubBuildError> {
		for (name, px) in [
			("icon_16x16", 16), ("icon_16x16@2x", 32), ("icon_32x32", 32), ("icon_32x32@2x", 64),
			("icon_128x128", 128), ("icon_128x128@2x", 256), ("icon_256x256", 256),
			("icon_256x256@2x", 512), ("icon_512x512", 512), ("icon_512x512@2x", 1024),
		] {
			let status = Command::new("/usr/bin/sips")
				.args(["-s", "format", "png", "-z", &px.to_string(), &px.to_string()])
				.arg(png).arg("--out").arg(iconset.join(format!("{name}.png")))
				.output()?;
			if !status.status.success() {
				return Err(StubBuildError::BuildFailed(format!(
					"アイコン画像の変換に失敗した（PNG画像か確認してください）: {}",
					String::from_utf8_lossy(&status.stderr).trim())));
			}
		}
		let out = Command::new("/usr/bin/iconutil")
			.args(["-c", "icns"]).arg(&iconset).arg("-o").arg(icns_out).output()?;
		if !out.status.success() {
			return Err(StubBuildError::BuildFailed(format!(
				"iconutilによるicns作成に失敗した: {}", String::from_utf8_lossy(&out.stderr).trim())));
		}
		Ok(())
	})();
	let _ = std::fs::remove_dir_all(&work);
	result
}

/// 同梱の mac 用スタブ（universal の .app を zip にしたもの）を一時ディレクトリへ展開し、
/// .app のパスを返す。呼び出し側は、使い終わったら親ディレクトリごと消す
pub fn unpack_mac_stub(stubs: &Path) -> Result<PathBuf, StubBuildError> {
	let zip = stubs.join("launcher-mac.zip");
	if !zip.is_file() {
		return Err(StubBuildError::BuildFailed(format!("mac向けのランチャー本体が同梱されていない: {}", zip.display())));
	}
	let out_dir = std::env::temp_dir().join(format!("shelf_gen_template_{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&out_dir);
	std::fs::create_dir_all(&out_dir)?;
	let ditto = Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(&zip).arg(&out_dir).status()?;
	if !ditto.success() {
		return Err(StubBuildError::BuildFailed("dittoによる本体の展開に失敗した".to_string()));
	}
	std::fs::read_dir(&out_dir)?
		.filter_map(|e| e.ok())
		.map(|e| e.path())
		.find(|p| p.extension().and_then(|e| e.to_str()) == Some("app"))
		.ok_or_else(|| StubBuildError::BuildFailed(format!("{}の中に.appが無い", zip.display())))
}

/// ビルド済みの universal .app に、サークル固有の設定（EmbeddedConfig のJSON）を
/// Contents/Resources/shelf-config.json として埋め込み、ad-hoc再署名してからdmg化する。
///
/// ⚠️ 2026-11-16 M6実機検証：ad-hoc署名の.appはResources配下へのファイル追加だけで
/// 封印が壊れる（`codesign --verify --deep --strict` が失敗する）。再署名で解消する。
pub fn stamp_and_resign_mac_app(
	app_template: &Path,
	config_json: &str,
	volume_name: &str,
	out_dmg: &Path,
	icon_png: Option<&Path>,
) -> Result<(), StubBuildError> {
	let work_dir = std::env::temp_dir().join(format!("shelf_gen_stamp_{}", std::process::id()));
	std::fs::create_dir_all(&work_dir)?;
	let out_app = work_dir.join(format!("{volume_name}.app"));
	let _ = std::fs::remove_dir_all(&out_app);

	let result = (|| -> Result<(), StubBuildError> {
		let ditto = Command::new("/usr/bin/ditto").arg(app_template).arg(&out_app).status()?;
		if !ditto.success() {
			return Err(StubBuildError::BuildFailed("dittoによる.appの複製に失敗した".to_string()));
		}

		let resources = out_app.join("Contents/Resources");
		std::fs::write(resources.join("shelf-config.json"), config_json)?;
		if let Some(png) = icon_png {
			replace_mac_icon(png, &resources.join("icon.icns"))?;
		}

		// メニューバー・Dock に出るアプリ名は Info.plist の CFBundleName / CFBundleDisplayName で決まる。
		// ビルド時の名前（内部のコード名）ではなく、サークルが付けたランチャー名にする（再署名の前に書き換える）
		let info_plist = out_app.join("Contents/Info.plist");
		for key in ["CFBundleName", "CFBundleDisplayName"] {
			let plutil = Command::new("/usr/bin/plutil")
				.args(["-replace", key, "-string", volume_name])
				.arg(&info_plist)
				.status()?;
			if !plutil.success() {
				return Err(StubBuildError::BuildFailed(format!("Info.plistの{key}の書き換えに失敗した")));
			}
		}

		let codesign = Command::new("/usr/bin/codesign")
			.args(["-s", "-", "--force", "--deep"])
			.arg(&out_app)
			.status()?;
		if !codesign.success() {
			return Err(StubBuildError::BuildFailed("codesignによる再署名に失敗した".to_string()));
		}

		if let Some(parent) = out_dmg.parent() {
			std::fs::create_dir_all(parent)?;
		}
		let _ = std::fs::remove_file(out_dmg);
		// dmg の中身は、アプリ本体・「アプリケーション」へのショートカット・開き方の説明の3つ
		let stage = work_dir.join("dmg");
		let _ = std::fs::remove_dir_all(&stage);
		std::fs::create_dir_all(&stage)?;
		std::fs::rename(&out_app, stage.join(format!("{volume_name}.app")))?;
		#[cfg(unix)]
		std::os::unix::fs::symlink("/Applications", stage.join("Applications"))?;
		std::fs::write(stage.join("はじめにお読みください.txt"), mac_readme(volume_name))?;

		let hdiutil = Command::new("/usr/bin/hdiutil")
			.args(["create", "-volname", volume_name, "-srcfolder"])
			.arg(&stage)
			.args(["-ov", "-format", "UDZO"])
			.arg(out_dmg)
			.status()?;
		if !hdiutil.success() {
			return Err(StubBuildError::BuildFailed("hdiutil createによるdmg作成に失敗した".to_string()));
		}
		Ok(())
	})();

	let _ = std::fs::remove_dir_all(&work_dir);
	result
}

/// dmg に同梱する説明。公証（notarization）していないため、初回起動は Gatekeeper に止められる
fn mac_readme(volume_name: &str) -> String {
	format!("\
【インストール】
「{volume_name}」を、隣の「Applications（アプリケーション）」へドラッグしてください。

【初回だけ必要な操作】
このアプリは Apple の公証を受けていないため、初めて開くと「開いていません」と表示されます。
1. 表示された画面で「完了」を押します（「ゴミ箱に入れる」は押さないでください）。
2. アップルメニュー →「システム設定」→「プライバシーとセキュリティ」を開きます。
3. 下の方にある「{volume_name}」の「このまま開く」を押します。
2回目からは、そのまま開けます。
")
}

/// 同梱の Win 用スタブを探す（Windows でビルドした exe。クロスコンパイルはできない）
pub fn find_win_stub(stubs: &Path) -> Option<PathBuf> {
	let candidate = stubs.join("launcher-win.exe");
	if candidate.is_file() { Some(candidate) } else { None }
}

/// Win の配布物の出力。署名済みの共通 exe を書き換えずに済むよう、設定は別ファイルにする
/// （ランチャーは、exe と同じ名前の `<名前>.shelf-config.json` を隣から読む。shelf_core::config 参照）。
/// - exe: スタブをそのままコピーする（バイト列は共通。署名は保たれる）。
///   ただし `icon_png` を指定したときだけ、exe のアイコンを書き換える（**署名は無効になる**）。
/// - 設定ファイル: `out_exe` と同じフォルダに、`<out_exe の名前>.shelf-config.json`
/// 戻り値は、設定ファイルのパス
pub fn write_win_package(stub_exe: &Path, config_json: &str, out_exe: &Path, icon_png: Option<&Path>) -> io::Result<PathBuf> {
	if let Some(parent) = out_exe.parent() {
		std::fs::create_dir_all(parent)?;
	}
	match icon_png {
		Some(png) => {
			let stub_bytes = std::fs::read(stub_exe)?;
			std::fs::write(out_exe, replace_win_icon(&stub_bytes, png)?)?;
		}
		None => { std::fs::copy(stub_exe, out_exe)?; }
	}
	let config_path = shelf_core::config::win_sidecar_config_path(out_exe)
		.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "exe のファイル名から設定ファイル名を決められない"))?;
	std::fs::write(&config_path, config_json)?;
	Ok(config_path)
}

/// exe と設定ファイルを、zip にまとめる。OS 標準の tar（bsdtar。mac・Windows 10 1803 以降にある）を絶対パスで呼ぶ。
/// zip の中身はファイルだけで、フォルダは作らない（展開した場所に、2 つが並ぶ）
pub fn zip_win_package(out_exe: &Path, config_path: &Path, out_zip: &Path) -> io::Result<()> {
	let dir = out_exe.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "出力先のフォルダがない"))?;
	let name = |p: &Path| p.file_name().map(|n| n.to_os_string())
		.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "ファイル名がない"));
	let _ = std::fs::remove_file(out_zip);
	let tar = if cfg!(windows) { r"C:\Windows\System32\tar.exe" } else { "/usr/bin/tar" };
	let output = Command::new(tar)
		.env("COPYFILE_DISABLE", "1")	// mac で、`._` の付随ファイルを zip に入れない
		.arg("--format").arg("zip").arg("-c").arg("-f").arg(out_zip)
		.arg("-C").arg(dir).arg(name(out_exe)?).arg(name(config_path)?)
		.output()?;
	if !output.status.success() {
		let _ = std::fs::remove_file(out_zip);
		return Err(io::Error::other(format!("tar による zip の作成に失敗: {}", String::from_utf8_lossy(&output.stderr).trim())));
	}
	Ok(())
}

/// exeのメインアイコンをPNG画像で差し替えたバイト列を返す（editpe。PNGは標準サイズへ縮小される）。
pub fn replace_win_icon(exe_bytes: &[u8], png: &Path) -> io::Result<Vec<u8>> {
	let to_io = |m: String| io::Error::new(io::ErrorKind::InvalidData, m);
	let mut image = editpe::Image::parse(exe_bytes.to_vec())
		.map_err(|e| to_io(format!("stub exeをPEとして解析できない: {e:?}")))?;
	let mut resources = image.resource_directory().cloned().unwrap_or_default();
	let path = png.to_str().ok_or_else(|| to_io("アイコン画像のパスが不正".to_string()))?;
	resources.set_main_icon_file(path)
		.map_err(|e| to_io(format!("アイコン画像を読み込めない（PNG画像か確認してください）: {e:?}")))?;
	image.set_resource_directory(resources)
		.map_err(|e| to_io(format!("exeへのアイコン書き込みに失敗: {e:?}")))?;
	let mut out = Vec::new();
	image.write_writer(&mut out)
		.map_err(|e| to_io(format!("exeの書き出しに失敗: {e:?}")))?;
	Ok(out)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn write_win_package_copies_the_stub_untouched_and_writes_the_sidecar_config() {
		let dir = std::env::temp_dir().join(format!("shelf_gen_test_stub_build_{}", std::process::id()));
		std::fs::create_dir_all(&dir).unwrap();
		let stub_path = dir.join("stub.exe");
		std::fs::write(&stub_path, b"fake-stub-bytes").unwrap();
		let out_path = dir.join("out.exe");

		let config_json = r#"{"schema":1,"apps":[]}"#;
		let config_path = write_win_package(&stub_path, config_json, &out_path, None).unwrap();

		assert_eq!(std::fs::read(&out_path).unwrap(), b"fake-stub-bytes");	// 署名を保つため、バイト列は同じ
		assert_eq!(config_path, dir.join("out.shelf-config.json"));
		assert_eq!(std::fs::read_to_string(&config_path).unwrap(), config_json);

		// zip: exe と設定ファイルが、フォルダなしで入る
		let zip_path = dir.join("out.zip");
		zip_win_package(&out_path, &config_path, &zip_path).unwrap();
		let unpack = dir.join("unpack");
		std::fs::create_dir_all(&unpack).unwrap();
		let tar = if cfg!(windows) { r"C:\Windows\System32\tar.exe" } else { "/usr/bin/tar" };
		let status = Command::new(tar).arg("-x").arg("-f").arg(&zip_path).arg("-C").arg(&unpack).status().unwrap();
		assert!(status.success());
		let mut names: Vec<String> = std::fs::read_dir(&unpack).unwrap()
			.map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect();
		names.sort();
		assert_eq!(names, vec!["out.exe".to_string(), "out.shelf-config.json".to_string()]);
		assert_eq!(std::fs::read(unpack.join("out.exe")).unwrap(), b"fake-stub-bytes");

		std::fs::remove_dir_all(&dir).unwrap();
	}

	// 通しの実機検証（本体の展開〜再署名〜dmg化）。`cargo test -- --ignored`で
	// 明示的に実行する（`bun run build:stubs` で作る本体に依存するため、通常のcargo testには含めない）。
	#[cfg(target_os = "macos")]
	#[test]
	#[ignore]
	fn unpack_stamp_resign_and_dmg_the_mac_app_end_to_end() {
		let app_template = unpack_mac_stub(&dev_stubs()).expect("先に `bun run build:stubs` が必要");
		assert!(app_template.exists());

		let dir = std::env::temp_dir().join(format!("shelf_gen_test_e2e_mac_{}", std::process::id()));
		let out_dmg = dir.join("TestLauncher.dmg");
		let config_json = r#"{"schema":1,"launcherName":"テスト","manifestUrl":"file:///tmp/manifest.json","manifestPublicKey":"","manualUrl":"","apps":[]}"#;

		stamp_and_resign_mac_app(&app_template, config_json, "TestLauncher", &out_dmg, None)
			.expect("stamp_and_resign_mac_appに失敗");
		if let Some(dir) = app_template.parent() { let _ = std::fs::remove_dir_all(dir); }
		assert!(out_dmg.exists());

		// dmgをマウントして中の.appの署名・埋め込み設定を確かめる
		let attach = Command::new("/usr/bin/hdiutil").args(["attach", "-nobrowse", "-readonly"]).arg(&out_dmg).output().unwrap();
		assert!(attach.status.success());
		let text = String::from_utf8_lossy(&attach.stdout);
		let mount_line = text.lines().rev().find(|l| l.contains('\t') && l.contains("/Volumes/")).unwrap();
		let mut fields = mount_line.split('\t').map(str::trim).filter(|s| !s.is_empty());
		let device = fields.next().unwrap().to_string();
		let mount_point = fields.next_back().unwrap();

		let mounted_app = PathBuf::from(mount_point).join("TestLauncher.app");
		let verify = Command::new("/usr/bin/codesign").args(["--verify", "--deep", "--strict"]).arg(&mounted_app).output().unwrap();
		let config_on_disk = std::fs::read_to_string(mounted_app.join("Contents/Resources/shelf-config.json")).unwrap();
		// メニューバーに出る名前が、内部のコード名ではなくランチャー名になっている
		let plist = |key: &str| String::from_utf8_lossy(
			&Command::new("/usr/bin/plutil").args(["-extract", key, "raw", "-o", "-"]).arg(mounted_app.join("Contents/Info.plist")).output().unwrap().stdout).trim().to_string();
		let bundle_name = plist("CFBundleName");
		let bundle_display_name = plist("CFBundleDisplayName");

		let applications = std::fs::read_link(PathBuf::from(mount_point).join("Applications"));
		let has_readme = PathBuf::from(mount_point).join("はじめにお読みください.txt").exists();
		let _ = Command::new("/usr/bin/hdiutil").args(["detach", &device]).status();
		let _ = std::fs::remove_dir_all(&dir);

		assert_eq!(applications.unwrap(), PathBuf::from("/Applications"));
		assert!(has_readme);

		assert_eq!(bundle_name, "TestLauncher");
		assert_eq!(bundle_display_name, "TestLauncher");
		assert!(verify.status.success(), "codesign --verify --deep --strict に失敗: {}", String::from_utf8_lossy(&verify.stderr));
		assert_eq!(config_on_disk, config_json);
	}

	fn dev_stubs() -> PathBuf {
		stubs_dir(Path::new(""))
	}

	fn icon_fixture() -> PathBuf {
		Path::new(env!("CARGO_MANIFEST_DIR")).join("icons/icon.png")
	}

	#[cfg(target_os = "macos")]
	#[test]
	fn replace_mac_icon_produces_a_valid_icns() {
		let out = std::env::temp_dir().join(format!("shelf_gen_test_icon_{}.icns", std::process::id()));
		replace_mac_icon(&icon_fixture(), &out).expect("icns作成に失敗");
		let bytes = std::fs::read(&out).unwrap();
		let _ = std::fs::remove_file(&out);
		assert_eq!(&bytes[..4], b"icns");
		assert!(bytes.len() > 10_000);
	}

	#[cfg(target_os = "macos")]
	#[test]
	fn replace_mac_icon_rejects_a_non_image() {
		let dir = std::env::temp_dir().join(format!("shelf_gen_test_icon_bad_{}", std::process::id()));
		std::fs::create_dir_all(&dir).unwrap();
		let bad = dir.join("bad.png");
		std::fs::write(&bad, b"not an image").unwrap();
		let err = replace_mac_icon(&bad, &dir.join("o.icns"));
		let _ = std::fs::remove_dir_all(&dir);
		assert!(err.is_err());
	}

	/// 実物のWin stub（target/stubs/、無ければスキップ）で、アイコンを差し替えても
	/// PEとして再解析でき、アイコンのリソースが入ったままであること
	#[test]
	fn replace_win_icon_keeps_a_parsable_pe_with_new_icon() {
		let Some(stub) = find_win_stub(&dev_stubs()) else { eprintln!("Win stubが無いのでスキップ"); return; };
		let before = std::fs::read(&stub).unwrap();
		let after = replace_win_icon(&before, &icon_fixture()).expect("アイコン差し替えに失敗");
		let image = editpe::Image::parse(after.clone()).expect("差し替え後のexeを再解析できない");
		assert!(image.resource_directory().is_some());
		assert_ne!(before, after);
	}

	/// Win実機確認用のサンプルを作る（アイコン差し替え＋実設定。設定は隣の別ファイル）。
	/// `SHELF_TEST_OUT=<出力exe> SHELF_TEST_CONFIG_EXE=<生成済みの旧形式ランチャーexe> cargo test -p shelf_gen -- --ignored make_win_icon_sample`
	#[test]
	#[ignore]
	fn make_win_icon_sample() {
		let out = std::env::var("SHELF_TEST_OUT").expect("SHELF_TEST_OUT");
		let cfg_exe = std::env::var("SHELF_TEST_CONFIG_EXE").expect("SHELF_TEST_CONFIG_EXE");
		let json = shelf_core::footer::extract_trailing_json(&std::fs::read(cfg_exe).unwrap()).expect("設定が埋め込まれていない");
		let stub = find_win_stub(&dev_stubs()).expect("Win stubが無い");
		write_win_package(&stub, &json, Path::new(&out), Some(&icon_fixture())).expect("生成に失敗");
	}
}
