// Adobe AIR 製アプリ（AIRNovel 系。captive runtime の .app / インストール先フォルダ）の検出材料。
//
// Electron 製（asar）と違い、AIR のアプリは `META-INF/AIR/` に次の2つを持つ:
// - `application.xml` … アプリ記述。版は `<versionNumber>`（AIR 2.5 以降）か `<version>`（それ以前）
// - `hash` … パッケージのコード署名ハッシュ。版ごとに固定の値なので、購入者チェックの
//   チェックサム（`checksumSetting`）の材料にする（setting.sn の代わり）
// 読むのはこの2ファイルだけ（透明性のため。ゲームの本体データには触れない）。
// XML は依存を増やさず、タグを文字列として探すだけにする（必要なのは版の1項目だけ）。

use crate::detect::Platform;
use std::path::{Path, PathBuf};

fn air_dir(install_path: &Path, platform: Platform) -> Option<PathBuf> {
	match platform {
		Platform::Mac => Some(install_path.join("Contents/Resources/META-INF/AIR")),
		Platform::Windows => Some(install_path.join("META-INF/AIR")),
		Platform::Other => None,
	}
}

pub fn application_xml_path(install_path: &Path, platform: Platform) -> Option<PathBuf> {
	air_dir(install_path, platform).map(|d| d.join("application.xml"))
}

pub fn hash_path(install_path: &Path, platform: Platform) -> Option<PathBuf> {
	air_dir(install_path, platform).map(|d| d.join("hash"))
}

/// `<versionNumber>` を優先し、無ければ `<version>` の中身を返す（前後の空白は除く）
pub fn parse_version(xml: &str) -> Option<String> {
	tag_text(xml, "versionNumber").or_else(|| tag_text(xml, "version"))
}

/// `<filename>`（インストールされる名前。mac の `<filename>.app`、Win のフォルダ名の既定）
pub fn parse_filename(xml: &str) -> Option<String> {
	tag_text(xml, "filename")
}

fn tag_text(xml: &str, tag: &str) -> Option<String> {
	let open = format!("<{tag}>");
	let start = xml.find(&open)? + open.len();
	let end = start + xml[start..].find(&format!("</{tag}>"))?;
	let text = xml[start..end].trim();
	(!text.is_empty()).then(|| text.to_string())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn reads_version_number_or_version() {
		assert_eq!(parse_version("<application><versionNumber>7.46</versionNumber></application>"), Some("7.46".into()));
		assert_eq!(parse_version("<application>\n <version> 1.00 </version>\n</application>"), Some("1.00".into()));
		assert_eq!(parse_version("<application><versionLabel>x</versionLabel></application>"), None);
		assert_eq!(parse_version("<version></version>"), None);
	}

	#[test]
	fn layout_per_platform() {
		assert_eq!(
			application_xml_path(Path::new("/Applications/ANBooks.app"), Platform::Mac),
			Some(PathBuf::from("/Applications/ANBooks.app/Contents/Resources/META-INF/AIR/application.xml")),
		);
		assert_eq!(hash_path(Path::new("C:/P/ANBooks"), Platform::Windows), Some(PathBuf::from("C:/P/ANBooks/META-INF/AIR/hash")));
		assert_eq!(application_xml_path(Path::new("/x"), Platform::Other), None);
	}
}
