// インストーラー本体（.dmg/.exe）から、インストールせずに app.asar を取り出す。
// .dmg は、mac では hdiutil、それ以外では 7-Zip で展開する。win(.exe、NSIS)はどのOSでも7-Zipが要る
// （計画の実装判断参照：生成ツール利用者の作業機に別途用意してもらう。同梱はしない）。

use shelf_core::download::hide_console;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug)]
pub enum ExtractError {
	Io(io::Error),
	ToolMissing(String),
	NotFound(String),
}

impl std::fmt::Display for ExtractError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Io(e) => write!(f, "入出力エラー: {e}"),
			Self::ToolMissing(m) => write!(f, "{m}"),
			Self::NotFound(m) => write!(f, "{m}"),
		}
	}
}

impl From<io::Error> for ExtractError {
	fn from(e: io::Error) -> Self { Self::Io(e) }
}

/// 取り出す対象。Electron 製は `app.asar`、AIR 製（AIRNovel 系）は `META-INF/AIR/hash`
/// （購入者チェックの材料。shelf_core::air 参照）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target { Asar, AirHash, AirXml }

impl Target {
	fn find(self, dir: &Path) -> Option<PathBuf> {
		match self {
			Self::Asar => find_file_recursive(dir, |n| n == "app.asar"),
			Self::AirHash => find_air_file(dir, "hash"),
			Self::AirXml => find_air_file(dir, "application.xml"),
		}
	}
	fn missing(self) -> &'static str {
		match self { Self::Asar => "app.asar", Self::AirHash => "META-INF/AIR/hash", Self::AirXml => "META-INF/AIR/application.xml" }
	}
}

/// `.../META-INF/AIR/<name>` という並びのファイルを再帰的に探す。
/// シンボリックリンクはたどらない（dmg にある `/Applications` へのリンクから、この PC に入っている
/// 別の AIR アプリの hash を拾わないため）
fn find_air_file(dir: &Path, name: &str) -> Option<PathBuf> {
	for entry in std::fs::read_dir(dir).ok()?.filter_map(|e| e.ok()) {
		let file_type = entry.file_type().ok()?;
		let path = entry.path();
		if file_type.is_dir() {
			if let Some(found) = find_air_file(&path, name) { return Some(found); }
		} else if file_type.is_file()
			&& path.file_name().and_then(|n| n.to_str()) == Some(name)
			&& path.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()) == Some("AIR")
			&& path.parent().and_then(|p| p.parent()).and_then(|p| p.file_name()).and_then(|n| n.to_str()) == Some("META-INF") {
			return Some(path);
		}
	}
	None
}

/// dmg を読み取り専用マウントし、中の.appから Contents/Resources/app.asar を読んで返す。
/// shelf_core::install.rs の hdiutil attach/detach パターンを踏襲（マウント先の探索・
/// デバイスノードの取得方法が同じ）
pub fn extract_app_asar_from_dmg(dmg_path: &Path) -> Result<Vec<u8>, ExtractError> {
	extract_from_dmg(dmg_path, Target::Asar)
}

/// AIR 製アプリの dmg から `META-INF/AIR/hash` を読んで返す
pub fn extract_air_hash_from_dmg(dmg_path: &Path) -> Result<Vec<u8>, ExtractError> {
	extract_from_dmg(dmg_path, Target::AirHash)
}

/// AIR 製アプリの dmg から `META-INF/AIR/application.xml` を読んで返す（版と名前の表示用）
pub fn extract_air_xml_from_dmg(dmg_path: &Path) -> Result<Vec<u8>, ExtractError> {
	extract_from_dmg(dmg_path, Target::AirXml)
}

fn extract_from_dmg(dmg_path: &Path, target: Target) -> Result<Vec<u8>, ExtractError> {
	if cfg!(target_os = "macos") { extract_dmg_with_hdiutil(dmg_path, target) } else { extract_dmg_with_7z(dmg_path, target) }
}

/// hdiutil の無いOS（Windows）向け。dmg の中身がファイルシステムのイメージ1個として
/// 出てくる場合は、それをもう一度展開する
fn extract_dmg_with_7z(dmg_path: &Path, target: Target) -> Result<Vec<u8>, ExtractError> {
	let seven_z = require_7z()?;
	let out_dir = temp_extract_dir();
	std::fs::create_dir_all(&out_dir)?;

	let result = (|| -> Result<Vec<u8>, ExtractError> {
		let stage1 = out_dir.join("stage1");
		// dmg 内の「Applications」へのリンクなどで、7-Zip が失敗扱いの終了コードを返すことがある。
		// 目的の app.asar が取れていれば成功とする
		let first = run_7z_extract(&seven_z, dmg_path, &stage1);
		let mut found = target.find(&stage1);
		if found.is_none()
			&& let Some(image) = find_file_recursive(&stage1, |n| n.ends_with(".hfs") || n.ends_with(".apfs")) {
				let stage2 = out_dir.join("stage2");
				let second = run_7z_extract(&seven_z, &image, &stage2);
				found = target.find(&stage2);
				if found.is_none() { second?; }
			}
		let Some(asar) = found else {
			first?;
			return Err(ExtractError::NotFound(format!("dmgの展開結果に{}が見つからない", target.missing())));
		};
		std::fs::read(&asar).map_err(|e| ExtractError::NotFound(format!("{}: {e}", asar.display())))
	})();

	let _ = std::fs::remove_dir_all(&out_dir);
	result
}

fn extract_dmg_with_hdiutil(dmg_path: &Path, target: Target) -> Result<Vec<u8>, ExtractError> {
	let output = Command::new("/usr/bin/hdiutil")
		.args(["attach", "-nobrowse", "-readonly"])
		.arg(dmg_path)
		.output()?;
	if !output.status.success() {
		return Err(ExtractError::NotFound(format!(
			"hdiutil attach が失敗した: {}", String::from_utf8_lossy(&output.stderr),
		)));
	}
	let text = String::from_utf8_lossy(&output.stdout);
	let mount_line = text.lines().rev().find(|l| l.contains('\t') && l.contains("/Volumes/"))
		.ok_or_else(|| ExtractError::NotFound("マウントポイントの行が見つからない".to_string()))?;
	let mut fields = mount_line.split('\t').map(str::trim).filter(|s| !s.is_empty());
	let device = fields.next().map(str::to_string);
	let mount_point = fields.next_back().map(PathBuf::from);

	let result = (|| -> Result<Vec<u8>, ExtractError> {
		let mount_point = mount_point.ok_or_else(|| ExtractError::NotFound("マウントポイントが見つからない".to_string()))?;
		if target != Target::Asar {
			// インストーラーの .app の中に、本体の .app が入れ子で入っている
			let hash = target.find(&mount_point).ok_or_else(|| ExtractError::NotFound(format!("dmg内に{}が見つからない", target.missing())))?;
			return std::fs::read(&hash).map_err(|e| ExtractError::NotFound(format!("{}: {e}", hash.display())));
		}
		let app_dir = std::fs::read_dir(&mount_point)?
			.filter_map(|e| e.ok())
			.map(|e| e.path())
			.find(|p| p.extension().and_then(|e| e.to_str()) == Some("app"))
			.ok_or_else(|| ExtractError::NotFound("dmg内に.appが見つからない".to_string()))?;
		let asar_path = app_dir.join("Contents/Resources/app.asar");
		std::fs::read(&asar_path).map_err(|e| ExtractError::NotFound(format!("{}: {e}", asar_path.display())))
	})();

	if let Some(device) = device {
		let _ = Command::new("/usr/bin/hdiutil").args(["detach", &device]).status();
	}
	result
}

/// PATHを`which`（mac/Linux）・`where`（Windows）で探す。見つからなければ、
/// 7-Zipの既定インストール先（PATHに通っているとは限らない。2026-11-16・Win実機で
/// `C:\Program Files\7-Zip\7z.exe`はあるがPATH未登録と判明）も見る。
fn find_7z_binary() -> Option<PathBuf> {
	#[cfg(windows)]
	let (which_cmd, candidates): (&str, &[&str]) = ("where", &[
		"7z", "7za", "7zz", "7zr",
	]);
	#[cfg(not(windows))]
	let (which_cmd, candidates): (&str, &[&str]) = ("which", &["7z", "7za", "7zz"]);

	for name in candidates {
		let mut cmd = Command::new(which_cmd);
		if let Ok(output) = hide_console(cmd.arg(name)).output()
			&& output.status.success() {
				let path = String::from_utf8_lossy(&output.stdout).lines().next().unwrap_or("").trim().to_string();
				if !path.is_empty() { return Some(PathBuf::from(path)); }
			}
	}

	#[cfg(windows)]
	let fixed_paths: &[&str] = &[
		r"C:\Program Files\7-Zip\7z.exe",
		r"C:\Program Files (x86)\7-Zip\7z.exe",
	];
	// Finder から起動したアプリの PATH には Homebrew の場所が入らないので、直接見る
	#[cfg(target_os = "macos")]
	let fixed_paths: &[&str] = &["/opt/homebrew/bin/7zz", "/usr/local/bin/7zz", "/opt/homebrew/bin/7z", "/usr/local/bin/7z"];
	#[cfg(not(any(windows, target_os = "macos")))]
	let fixed_paths: &[&str] = &[];

	fixed_paths.iter().map(PathBuf::from).find(|p| p.exists())
}

fn require_7z() -> Result<PathBuf, ExtractError> {
	find_7z_binary().ok_or_else(|| ExtractError::ToolMissing(
		"7-Zip（7z/7za/7zz）が見つからない。インストーラーの展開に必要。\
		 mac: `brew install sevenzip`（7zz）、Win: 7-Zip公式インストーラーで入れてください".to_string(),
	))
}

/// 展開先。同時に複数の展開が走っても重ならないように連番を付ける
fn temp_extract_dir() -> PathBuf {
	static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
	let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
	std::env::temp_dir().join(format!("shelf_gen_extract_{}_{seq}", std::process::id()))
}

/// `dir`以下を再帰的に探し、ファイル名が`predicate`を満たす最初のパスを返す
fn find_file_recursive(dir: &Path, predicate: impl Fn(&str) -> bool + Copy) -> Option<PathBuf> {
	let entries = std::fs::read_dir(dir).ok()?;
	for entry in entries.filter_map(|e| e.ok()) {
		let path = entry.path();
		if path.is_dir() {
			if let Some(found) = find_file_recursive(&path, predicate) {
				return Some(found);
			}
		} else if let Some(name) = path.file_name().and_then(|n| n.to_str())
			&& predicate(name) {
				return Some(path);
			}
	}
	None
}

fn run_7z_extract(seven_z: &Path, archive: &Path, out_dir: &Path) -> Result<(), ExtractError> {
	let mut cmd = Command::new(seven_z);
	let output = hide_console(&mut cmd)
		.arg("x").arg(archive)
		.arg(format!("-o{}", out_dir.display()))
		.arg("-y")
		// Windows の 7z は、エラー文を OS の文字コード（日本語なら Shift_JIS）で出す。UTF-8 として読むので、指定する
		.arg("-sccUTF-8")
		.output()?;
	if output.status.success() {
		Ok(())
	} else {
		Err(ExtractError::NotFound(format!(
			"7zの展開に失敗した（{}）: {}", archive.display(), String::from_utf8_lossy(&output.stderr),
		)))
	}
}

/// NSISインストーラー(.exe)はそれ自体が7z形式で展開できるアーカイブ。electron-builderの
/// NSISは`resources/app.asar`を直下に置かず、`$PLUGINSDIR\app-64.7z`
/// （32bit版は`app-32.7z`、ARM64版は`app-arm64.7z`の可能性がある）に二重圧縮して入れている
/// （2026-11-17・Win実機で実配布インストーラー6本すべてこの構造だったと確認）。
/// 一段目を展開→中の`app-*.7z`を探す→二段目を展開、という2段階で取り出す。
pub fn extract_app_asar_from_nsis_exe(exe_path: &Path) -> Result<Vec<u8>, ExtractError> {
	let seven_z = require_7z()?;
	let out_dir = temp_extract_dir();
	std::fs::create_dir_all(&out_dir)?;

	let result = (|| -> Result<Vec<u8>, ExtractError> {
		let stage1 = out_dir.join("stage1");
		run_7z_extract(&seven_z, exe_path, &stage1)?;

		// 直下にresources/app.asarがあれば（電子ビルダーの設定次第ではこの構造もあり得る）
		// それを優先し、無ければ二重圧縮されたapp-*.7zを探して二段目を展開する
		if let Some(direct) = find_file_recursive(&stage1, |n| n == "app.asar") {
			return std::fs::read(&direct).map_err(|e| ExtractError::NotFound(format!("{}: {e}", direct.display())));
		}

		let inner_archive = find_file_recursive(&stage1, |n| {
			n.starts_with("app-") && n.ends_with(".7z")
		}).ok_or_else(|| ExtractError::NotFound(
			"一段目の展開結果にresources/app.asarもapp-*.7zも見つからない".to_string(),
		))?;

		let stage2 = out_dir.join("stage2");
		run_7z_extract(&seven_z, &inner_archive, &stage2)?;

		let asar_path = find_file_recursive(&stage2, |n| n == "app.asar")
			.ok_or_else(|| ExtractError::NotFound(format!("{}の展開結果にapp.asarが見つからない", inner_archive.display())))?;
		std::fs::read(&asar_path).map_err(|e| ExtractError::NotFound(format!("{}: {e}", asar_path.display())))
	})();

	let _ = std::fs::remove_dir_all(&out_dir);
	result
}

/// AIR 製アプリの Windows 用インストーラー（.exe）は、実行ファイルの後ろに zip を連結した形
/// （2026-12-19、ANBooks7.exe で確認。NSIS ではない）。7-Zip で `hash` という名前のファイルだけを
/// 取り出し、`META-INF/AIR/hash` の位置にあるものを返す。
/// `.air`（zip）または exe（zip 連結）から、`target` のファイルを取り出す
pub fn extract_air_from_zip(exe_path: &Path, target: Target) -> Result<Vec<u8>, ExtractError> {
	let want = match target { Target::AirXml => "application.xml", _ => "hash" };
	let seven_z = require_7z()?;
	let out_dir = temp_extract_dir();
	std::fs::create_dir_all(&out_dir)?;
	let result = (|| -> Result<Vec<u8>, ExtractError> {
		let mut cmd = Command::new(&seven_z);
		let output = hide_console(&mut cmd)
			.arg("x").arg(exe_path).arg(format!("-o{}", out_dir.display())).arg("-y").arg("-r").arg(want)
			.output()?;
		let Some(hash) = target.find(&out_dir) else {
			return Err(ExtractError::NotFound(format!(
				"展開結果に{}が見つからない（7z: {}）", target.missing(), String::from_utf8_lossy(&output.stderr).trim(),
			)));
		};
		std::fs::read(&hash).map_err(|e| ExtractError::NotFound(format!("{}: {e}", hash.display())))
	})();
	let _ = std::fs::remove_dir_all(&out_dir);
	result
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn extract_app_asar_from_dmg_fails_cleanly_for_missing_file() {
		let result = extract_app_asar_from_dmg(Path::new("/no/such/file.dmg"));
		assert!(result.is_err());
	}

	#[test]
	fn extract_app_asar_from_nsis_exe_reports_missing_tool_or_missing_file() {
		// 7zが入っていない環境では ToolMissing、入っている環境でも存在しないファイルなら
		// 展開失敗になる。どちらにせよ Ok にはならないことだけを確認する
		let result = extract_app_asar_from_nsis_exe(Path::new("/no/such/installer.exe"));
		assert!(result.is_err());
	}

	#[cfg(unix)]
	#[test]
	fn find_air_file_does_not_follow_symlinks() {
		let dir = std::env::temp_dir().join(format!("shelf_gen_test_airlink_{}", std::process::id()));
		let other = dir.join("other/META-INF/AIR");
		std::fs::create_dir_all(&other).unwrap();
		std::fs::write(other.join("hash"), b"other-app").unwrap();
		let mount = dir.join("mount");
		std::fs::create_dir_all(mount.join("New.app/Contents/Resources/META-INF/AIR")).unwrap();
		std::os::unix::fs::symlink(dir.join("other"), mount.join("Applications")).unwrap();	// dmg の /Applications 相当
		// 本体の hash が無いときは、リンク先から拾わず None
		assert_eq!(find_air_file(&mount, "hash"), None);
		std::fs::write(mount.join("New.app/Contents/Resources/META-INF/AIR/hash"), b"mine").unwrap();
		let found = find_air_file(&mount, "hash").unwrap();
		assert_eq!(std::fs::read(found).unwrap(), b"mine");
		let _ = std::fs::remove_dir_all(&dir);
	}

	/// Windows で使う 7-Zip の経路を、mac 上で作った dmg で確かめる（要7-Zip）
	#[cfg(target_os = "macos")]
	#[test]
	#[ignore]
	fn seven_zip_reads_app_asar_from_hfs_and_apfs_dmg() {
		let dir = std::env::temp_dir().join(format!("shelf_gen_test_7zdmg_{}", std::process::id()));
		let res = dir.join("src/Test.app/Contents/Resources");
		std::fs::create_dir_all(&res).unwrap();
		std::fs::write(res.join("app.asar"), b"asar-bytes").unwrap();
		let _ = std::os::unix::fs::symlink("/Applications", dir.join("src/Applications"));
		for (fs, format) in [("HFS+", "UDZO"), ("APFS", "UDZO"), ("HFS+", "ULFO")] {
			let dmg = dir.join(format!("{fs}_{format}.dmg"));
			let made = Command::new("/usr/bin/hdiutil").args(["create", "-fs", fs, "-format", format, "-srcfolder"])
				.arg(dir.join("src")).arg(&dmg).status().unwrap();
			assert!(made.success());
			let got = extract_dmg_with_7z(&dmg, Target::Asar);
			assert_eq!(got.map_err(|e| e.to_string()).as_deref(), Ok(&b"asar-bytes"[..]), "{fs} {format}");
		}
		let _ = std::fs::remove_dir_all(&dir);
	}

	/// AIR 製の実配布物での抽出確認（手動）。
	/// `SHELF_TEST_AIR_DMG=<dmg> SHELF_TEST_AIR_EXE=<exe> cargo test -p shelf_gen -- --ignored --nocapture real_air`
	#[test]
	#[ignore]
	fn real_air_installers_yield_hash() {
		if let Ok(dmg) = std::env::var("SHELF_TEST_AIR_DMG") {
			let h = extract_air_hash_from_dmg(Path::new(&dmg)).expect("dmg hash");
			eprintln!("dmg: {} bytes, checksum {}", h.len(), shelf_core::checksum::checksum_hex(&h));
			assert!(!h.is_empty());
		}
		if let Ok(exe) = std::env::var("SHELF_TEST_AIR_EXE") {
			let h = extract_air_from_zip(Path::new(&exe), Target::AirHash).expect("exe hash");
			eprintln!("exe: {} bytes, checksum {}", h.len(), shelf_core::checksum::checksum_hex(&h));
			assert!(!h.is_empty());
			let xml = extract_air_from_zip(Path::new(&exe), Target::AirXml).expect("application.xml");
			let xml = String::from_utf8_lossy(&xml).trim_start_matches('\u{feff}').to_string();
			eprintln!("version {:?}, filename {:?}", shelf_core::air::parse_version(&xml), shelf_core::air::parse_filename(&xml));
		}
	}

	/// 実配布dmgでの抽出確認（手動）。
	/// `SHELF_TEST_DMG=<dmg> SHELF_TEST_SETTING_SN=<名前> cargo test -p shelf_gen -- --ignored real_dmg`
	#[test]
	#[ignore]
	fn real_dmg_extracts_setting_sn() {
		let dmg = std::env::var("SHELF_TEST_DMG").expect("SHELF_TEST_DMG");
		let name = std::env::var("SHELF_TEST_SETTING_SN").expect("SHELF_TEST_SETTING_SN");
		let asar = extract_app_asar_from_dmg(Path::new(&dmg)).expect("app.asar");
		eprintln!("app.asar: {} bytes", asar.len());
		let mut cursor = std::io::Cursor::new(asar);
		let sn = shelf_core::asar::extract_from_reader(&mut cursor, &name).expect("setting.sn");
		eprintln!("setting.sn: {} bytes, checksum {}", sn.len(), shelf_core::checksum::checksum_hex(&sn));
		assert!(!sn.is_empty());
	}

	/// 実物のNSIS exe（要7-Zip）。
	/// `SHELF_TEST_EXE=<exe> SHELF_TEST_SETTING_SN=<名前> cargo test -p shelf_gen -- --ignored --nocapture real_exe`
	#[test]
	#[ignore]
	fn real_exe_extracts_setting_sn() {
		let exe = std::env::var("SHELF_TEST_EXE").expect("SHELF_TEST_EXE");
		let name = std::env::var("SHELF_TEST_SETTING_SN").expect("SHELF_TEST_SETTING_SN");
		let asar = extract_app_asar_from_nsis_exe(Path::new(&exe)).expect("app.asar");
		eprintln!("app.asar: {} bytes", asar.len());
		let mut cursor = std::io::Cursor::new(asar);
		let sn = shelf_core::asar::extract_from_reader(&mut cursor, &name).expect("setting.sn");
		eprintln!("setting.sn: {} bytes, checksum {}", sn.len(), shelf_core::checksum::checksum_hex(&sn));
		assert!(!sn.is_empty());
	}
}
