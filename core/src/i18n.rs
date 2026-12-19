// 利用者に見える Rust 側のメッセージ（エラー文・ダイアログ）の多言語化。
//
// 画面（app/ui）の文字は `app/ui/i18n/<言語>.js` にあり、ここには Rust が作る文だけを置く。
// 用語は docs/i18n-glossary.md に合わせる。訳文は AI の下書きで、母語話者の確認を受けていない。
//
// 使い方: `i18n::tr(Msg::DownloadFailed, &[&e])`。`{0}` `{1}` が引数に置き換わる。
// 言語は、画面側が決めて `set_current` で知らせる（既定は日本語。テストと生成ツールは日本語のまま動く）。
// 表の空文字は「この言語の訳がない」の意味で、英語、日本語の順に落とす。
// 事実（HTTP ステータス・終了コード・ハッシュ・OS のエラー文）は、引数として訳さずに差し込む。

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Lang { Ja, En, Es, ZhHans, ZhHant, Ar, Hi, Ko, Fr, PtBr }

impl Lang {
	pub const ALL: [Lang; 10] = [Lang::Ja, Lang::En, Lang::Es, Lang::ZhHans, Lang::ZhHant, Lang::Ar, Lang::Hi, Lang::Ko, Lang::Fr, Lang::PtBr];

	/// 画面側（app/ui/i18n）と同じコード
	pub fn code(self) -> &'static str {
		match self {
			Lang::Ja => "ja", Lang::En => "en", Lang::Es => "es", Lang::ZhHans => "zh-Hans", Lang::ZhHant => "zh-Hant",
			Lang::Ar => "ar", Lang::Hi => "hi", Lang::Ko => "ko", Lang::Fr => "fr", Lang::PtBr => "pt-BR",
		}
	}

	pub fn from_code(code: &str) -> Option<Lang> {
		Lang::ALL.into_iter().find(|l| l.code() == code)
	}

	/// OS の言語タグ（`ja-JP`・`zh_TW`・`pt-PT` など）から、対応する言語を選ぶ。対応外は None
	pub fn from_tag(tag: &str) -> Option<Lang> {
		let t = tag.trim().replace('_', "-").to_ascii_lowercase();
		let t = t.split(['.', '@']).next().unwrap_or("");	// `en_US.UTF-8` の後ろを捨てる
		let primary = t.split('-').next().unwrap_or("");
		match primary {
			"ja" => Some(Lang::Ja),
			"en" => Some(Lang::En),
			"es" => Some(Lang::Es),
			"ar" => Some(Lang::Ar),
			"hi" => Some(Lang::Hi),
			"ko" => Some(Lang::Ko),
			"fr" => Some(Lang::Fr),
			"pt" => Some(Lang::PtBr),
			"zh" => {
				let rest: Vec<&str> = t.split('-').skip(1).collect();
				if rest.iter().any(|p| matches!(*p, "tw" | "hk" | "mo" | "hant")) { Some(Lang::ZhHant) } else { Some(Lang::ZhHans) }
			}
			_ => None,
		}
	}

	/// 言語タグの並び（優先順）から、最初に対応する言語を選ぶ。どれも対応外なら英語
	pub fn detect<S: AsRef<str>>(tags: &[S]) -> Lang {
		tags.iter().find_map(|t| Lang::from_tag(t.as_ref())).unwrap_or(Lang::En)
	}

	fn idx(self) -> usize { self as usize }
}

static CURRENT: AtomicU8 = AtomicU8::new(Lang::Ja as u8);

pub fn set_current(lang: Lang) { CURRENT.store(lang as u8, Ordering::Relaxed); }

pub fn current() -> Lang { Lang::ALL[CURRENT.load(Ordering::Relaxed) as usize] }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
	// 共通
	DialogTitle, Cancelled, DownloadFailed, HashMismatch, CurlFailed, CurlFailedDetail, UrlOpenFailed,
	// 起動・インストール
	ExecNotFound, InstallerFailed, InstallerLaunchFailed,
	// マニフェスト・更新情報
	ManifestFetch, ManifestSignature, ManifestParse, SignatureFetch,
	UpdateFetch, UpdateSignature, UpdateParse, UpdateDownload, UpdateMismatch, UpdateInstall,
	EmbeddedVersionMismatch, WriteMaybeDenied,
	// 設定
	ConfigNotFound, ConfigIo, ConfigJson, ConfigDialog,
	// 画面からの呼び出し
	UnknownAppId, NotInstalled, NoManifest, NoAppInManifest, NoOsDist, PickInstallerTitle, InstallerFilter,
	// 診断（まれにしか出ない。日本語・英語だけで、ほかの言語は英語で表示する）
	HashComputeFailed, UnsupportedPlatform, HdiutilAttachFailed, MountLineNotFound, DeviceNodeNotFound, MountPointNotFound,
	AppNotInDmg, DittoFailed, ProcessHandleFailed, ExitCodeFailed, PublicKeyB64, PublicKeyLen, PublicKeyFormat,
	SigB64, SigLen, SigMismatch, UpdateNoConfig, ConfigReadFailed, ConfigPathUnknown, NotInAppBundle,
	RelaunchFailed, NotGithubRepo, LauncherRepoNotGithub,
}

/// 言語の並び: ja, en, es, zh-Hans, zh-Hant, ar, hi, ko, fr, pt-BR
fn table(m: Msg) -> [&'static str; 10] {
	use Msg::*;
	match m {
		DialogTitle => ["ランチャー", "Launcher", "Lanzador", "启动器", "啟動器", "المشغّل", "लॉन्चर", "런처", "Lanceur", "Launcher"],
		Cancelled => ["キャンセルされた", "Cancelled", "Cancelado", "已取消", "已取消", "تم الإلغاء", "रद्द किया गया", "취소되었습니다", "Annulé", "Cancelado"],
		DownloadFailed => ["取得に失敗: {0}", "Download failed: {0}", "Error de descarga: {0}", "下载失败：{0}", "下載失敗：{0}",
			"فشل التنزيل: {0}", "डाउनलोड विफल: {0}", "다운로드 실패: {0}", "Échec du téléchargement : {0}", "Falha no download: {0}"],
		HashMismatch => ["取得したファイルのハッシュが一致しない（期待: {0}, 実際: {1}）",
			"The downloaded file's hash does not match (expected: {0}, actual: {1})",
			"El hash del archivo descargado no coincide (esperado: {0}, real: {1})",
			"下载文件的哈希值不一致（预期：{0}，实际：{1}）",
			"下載檔案的雜湊值不一致（預期：{0}，實際：{1}）",
			"قيمة التجزئة للملف الذي تم تنزيله غير مطابقة (المتوقع: {0}، الفعلي: {1})",
			"डाउनलोड की गई फ़ाइल का हैश मेल नहीं खाता (अपेक्षित: {0}, वास्तविक: {1})",
			"내려받은 파일의 해시가 일치하지 않습니다 (기대값: {0}, 실제값: {1})",
			"Le hachage du fichier téléchargé ne correspond pas (attendu : {0}, réel : {1})",
			"O hash do arquivo baixado não confere (esperado: {0}, real: {1})"],
		CurlFailed => ["curl が失敗した（終了コード: {0}）", "curl failed (exit code: {0})", "curl falló (código de salida: {0})",
			"curl 执行失败（退出代码：{0}）", "curl 執行失敗（結束代碼：{0}）", "فشل curl (رمز الخروج: {0})", "curl विफल (एग्ज़िट कोड: {0})",
			"curl 실패 (종료 코드: {0})", "Échec de curl (code de sortie : {0})", "O curl falhou (código de saída: {0})"],
		CurlFailedDetail => ["curl が失敗した（終了コード: {0}）: {1}", "curl failed (exit code: {0}): {1}", "curl falló (código de salida: {0}): {1}",
			"curl 执行失败（退出代码：{0}）：{1}", "curl 執行失敗（結束代碼：{0}）：{1}", "فشل curl (رمز الخروج: {0}): {1}", "curl विफल (एग्ज़िट कोड: {0}): {1}",
			"curl 실패 (종료 코드: {0}): {1}", "Échec de curl (code de sortie : {0}) : {1}", "O curl falhou (código de saída: {0}): {1}"],
		UrlOpenFailed => ["URL を開けなかった（コード: {0}）", "Could not open the URL (code: {0})", "No se pudo abrir la URL (código: {0})",
			"无法打开网址（代码：{0}）", "無法開啟網址（代碼：{0}）", "تعذّر فتح عنوان URL (الرمز: {0})", "URL नहीं खुल सका (कोड: {0})",
			"URL을 열 수 없습니다 (코드: {0})", "Impossible d'ouvrir l'URL (code : {0})", "Não foi possível abrir o URL (código: {0})"],
		ExecNotFound => ["実行ファイルが見つからない", "The executable was not found", "No se encontró el ejecutable", "找不到可执行文件", "找不到可執行檔",
			"لم يتم العثور على الملف التنفيذي", "निष्पादन योग्य फ़ाइल नहीं मिली", "실행 파일을 찾을 수 없습니다", "Exécutable introuvable", "O executável não foi encontrado"],
		InstallerFailed => ["インストーラーが失敗した（終了コード: {0}）", "The installer failed (exit code: {0})", "El instalador falló (código de salida: {0})",
			"安装程序执行失败（退出代码：{0}）", "安裝程式執行失敗（結束代碼：{0}）", "فشل برنامج التثبيت (رمز الخروج: {0})", "इंस्टॉलर विफल (एग्ज़िट कोड: {0})",
			"설치 프로그램 실패 (종료 코드: {0})", "Échec du programme d'installation (code de sortie : {0})", "O instalador falhou (código de saída: {0})"],
		InstallerLaunchFailed => ["インストーラーの起動に失敗した（昇格を拒否した可能性）: {0}", "Could not start the installer (administrator permission may have been denied): {0}",
			"No se pudo iniciar el instalador (puede que se haya denegado el permiso de administrador): {0}",
			"无法启动安装程序（可能拒绝了管理员权限）：{0}", "無法啟動安裝程式（可能已拒絕系統管理員權限）：{0}",
			"تعذّر تشغيل برنامج التثبيت (ربما تم رفض إذن المسؤول): {0}", "इंस्टॉलर शुरू नहीं हो सका (संभव है व्यवस्थापक अनुमति अस्वीकार की गई): {0}",
			"설치 프로그램을 시작하지 못했습니다 (관리자 권한이 거부되었을 수 있습니다): {0}",
			"Impossible de lancer le programme d'installation (l'autorisation administrateur a peut-être été refusée) : {0}",
			"Não foi possível iniciar o instalador (a permissão de administrador pode ter sido negada): {0}"],
		ManifestFetch => ["マニフェストの取得に失敗: {0}", "Failed to fetch the manifest: {0}", "No se pudo obtener el manifiesto: {0}", "获取清单失败：{0}", "取得清單失敗：{0}",
			"فشل جلب ملف البيان: {0}", "मैनिफ़ेस्ट प्राप्त करने में विफल: {0}", "매니페스트를 가져오지 못했습니다: {0}", "Échec de la récupération du manifeste : {0}", "Falha ao obter o manifesto: {0}"],
		ManifestSignature => ["マニフェストの署名検証に失敗: {0}", "Manifest signature verification failed: {0}", "Falló la verificación de la firma del manifiesto: {0}",
			"清单签名验证失败：{0}", "清單簽章驗證失敗：{0}", "فشل التحقق من توقيع ملف البيان: {0}", "मैनिफ़ेस्ट के हस्ताक्षर का सत्यापन विफल: {0}",
			"매니페스트 서명 검증에 실패했습니다: {0}", "Échec de la vérification de la signature du manifeste : {0}", "Falha na verificação da assinatura do manifesto: {0}"],
		ManifestParse => ["マニフェストの解析に失敗: {0}", "Failed to parse the manifest: {0}", "No se pudo interpretar el manifiesto: {0}", "解析清单失败：{0}", "解析清單失敗：{0}",
			"فشل تحليل ملف البيان: {0}", "मैनिफ़ेस्ट का विश्लेषण विफल: {0}", "매니페스트를 해석하지 못했습니다: {0}", "Échec de l'analyse du manifeste : {0}", "Falha ao interpretar o manifesto: {0}"],
		SignatureFetch => ["署名の取得に失敗: {0}", "Failed to fetch the signature: {0}", "No se pudo obtener la firma: {0}", "获取签名失败：{0}", "取得簽章失敗：{0}",
			"فشل جلب التوقيع: {0}", "हस्ताक्षर प्राप्त करने में विफल: {0}", "서명을 가져오지 못했습니다: {0}", "Échec de la récupération de la signature : {0}", "Falha ao obter a assinatura: {0}"],
		UpdateFetch => ["更新情報の取得に失敗: {0}", "Failed to fetch the update information: {0}", "No se pudo obtener la información de actualización: {0}",
			"获取更新信息失败：{0}", "取得更新資訊失敗：{0}", "فشل جلب معلومات التحديث: {0}", "अपडेट की जानकारी प्राप्त करने में विफल: {0}",
			"업데이트 정보를 가져오지 못했습니다: {0}", "Échec de la récupération des informations de mise à jour : {0}", "Falha ao obter as informações de atualização: {0}"],
		UpdateSignature => ["更新情報の署名検証に失敗: {0}", "Update information signature verification failed: {0}", "Falló la verificación de la firma de la información de actualización: {0}",
			"更新信息签名验证失败：{0}", "更新資訊簽章驗證失敗：{0}", "فشل التحقق من توقيع معلومات التحديث: {0}", "अपडेट की जानकारी के हस्ताक्षर का सत्यापन विफल: {0}",
			"업데이트 정보 서명 검증에 실패했습니다: {0}", "Échec de la vérification de la signature des informations de mise à jour : {0}",
			"Falha na verificação da assinatura das informações de atualização: {0}"],
		UpdateParse => ["更新情報の解析に失敗: {0}", "Failed to parse the update information: {0}", "No se pudo interpretar la información de actualización: {0}",
			"解析更新信息失败：{0}", "解析更新資訊失敗：{0}", "فشل تحليل معلومات التحديث: {0}", "अपडेट की जानकारी का विश्लेषण विफल: {0}",
			"업데이트 정보를 해석하지 못했습니다: {0}", "Échec de l'analyse des informations de mise à jour : {0}", "Falha ao interpretar as informações de atualização: {0}"],
		UpdateDownload => ["更新ファイルの取得に失敗: {0}", "Failed to download the update file: {0}", "No se pudo descargar el archivo de actualización: {0}",
			"下载更新文件失败：{0}", "下載更新檔案失敗：{0}", "فشل تنزيل ملف التحديث: {0}", "अपडेट फ़ाइल डाउनलोड करने में विफल: {0}",
			"업데이트 파일을 내려받지 못했습니다: {0}", "Échec du téléchargement du fichier de mise à jour : {0}", "Falha ao baixar o arquivo de atualização: {0}"],
		UpdateMismatch => ["取得した更新ファイルを使えない: {0}", "The downloaded update file cannot be used: {0}", "No se puede usar el archivo de actualización descargado: {0}",
			"无法使用下载的更新文件：{0}", "無法使用下載的更新檔案：{0}", "لا يمكن استخدام ملف التحديث الذي تم تنزيله: {0}", "डाउनलोड की गई अपडेट फ़ाइल का उपयोग नहीं किया जा सकता: {0}",
			"내려받은 업데이트 파일을 사용할 수 없습니다: {0}", "Le fichier de mise à jour téléchargé est inutilisable : {0}", "O arquivo de atualização baixado não pode ser usado: {0}"],
		UpdateInstall => ["更新の差し替えに失敗: {0}", "Failed to replace the files for the update: {0}", "No se pudieron reemplazar los archivos de la actualización: {0}",
			"替换更新文件失败：{0}", "取代更新檔案失敗：{0}", "فشل استبدال ملفات التحديث: {0}", "अपडेट के लिए फ़ाइलें बदलने में विफल: {0}",
			"업데이트 파일 교체에 실패했습니다: {0}", "Échec du remplacement des fichiers de la mise à jour : {0}", "Falha ao substituir os arquivos da atualização: {0}"],
		EmbeddedVersionMismatch => ["取得物に埋め込まれた版（{0}）が、更新ファイルの版（{1}）と一致しない",
			"The version in the downloaded file ({0}) does not match the version in the update information ({1})",
			"La versión del archivo descargado ({0}) no coincide con la de la información de actualización ({1})",
			"下载文件中的版本（{0}）与更新信息的版本（{1}）不一致",
			"下載檔案中的版本（{0}）與更新資訊的版本（{1}）不一致",
			"إصدار الملف الذي تم تنزيله ({0}) لا يطابق إصدار معلومات التحديث ({1})",
			"डाउनलोड की गई फ़ाइल का संस्करण ({0}) अपडेट की जानकारी के संस्करण ({1}) से मेल नहीं खाता",
			"내려받은 파일의 버전({0})이 업데이트 정보의 버전({1})과 일치하지 않습니다",
			"La version du fichier téléchargé ({0}) ne correspond pas à celle des informations de mise à jour ({1})",
			"A versão do arquivo baixado ({0}) não confere com a das informações de atualização ({1})"],
		WriteMaybeDenied => ["{0}（ランチャーの置き場所に書き込めない可能性）", "{0} (the launcher's folder may not be writable)", "{0} (puede que no se pueda escribir en la carpeta del lanzador)",
			"{0}（可能无法写入启动器所在的文件夹）", "{0}（可能無法寫入啟動器所在的資料夾）", "{0} (قد لا يمكن الكتابة في مجلد المشغّل)",
			"{0} (संभव है लॉन्चर के फ़ोल्डर में लिखा न जा सके)", "{0} (런처가 있는 폴더에 쓸 수 없을 수 있습니다)",
			"{0} (le dossier du lanceur n'est peut-être pas accessible en écriture)", "{0} (talvez não seja possível gravar na pasta do launcher)"],
		ConfigNotFound => ["設定が見つからない（Windows は、exe と同じフォルダの「<exe名>.shelf-config.json」が要る）",
			"The settings were not found (on Windows, \"<exe name>.shelf-config.json\" is required in the same folder as the exe)",
			"No se encontró la configuración (en Windows se necesita \"<nombre del exe>.shelf-config.json\" en la misma carpeta que el exe)",
			"找不到设置（Windows 需要与 exe 在同一文件夹中的“<exe 名称>.shelf-config.json”）",
			"找不到設定（Windows 需要與 exe 位於同一資料夾的「<exe 名稱>.shelf-config.json」）",
			"لم يتم العثور على الإعدادات (في Windows يلزم وجود \"<اسم ملف exe>.shelf-config.json\" في نفس مجلد ملف exe)",
			"सेटिंग नहीं मिली (Windows में exe वाले फ़ोल्डर में \"<exe का नाम>.shelf-config.json\" चाहिए)",
			"설정을 찾을 수 없습니다 (Windows에서는 exe와 같은 폴더에 \"<exe 이름>.shelf-config.json\"이 필요합니다)",
			"Paramètres introuvables (sous Windows, « <nom de l'exe>.shelf-config.json » est requis dans le même dossier que l'exe)",
			"Configurações não encontradas (no Windows, é necessário \"<nome do exe>.shelf-config.json\" na mesma pasta do exe)"],
		ConfigIo => ["設定ファイルの読み込みに失敗: {0}", "Failed to read the settings file: {0}", "No se pudo leer el archivo de configuración: {0}",
			"读取设置文件失败：{0}", "讀取設定檔失敗：{0}", "فشلت قراءة ملف الإعدادات: {0}", "सेटिंग फ़ाइल पढ़ने में विफल: {0}",
			"설정 파일을 읽지 못했습니다: {0}", "Échec de la lecture du fichier de paramètres : {0}", "Falha ao ler o arquivo de configurações: {0}"],
		ConfigJson => ["設定の解析に失敗: {0}", "Failed to parse the settings: {0}", "No se pudo interpretar la configuración: {0}", "解析设置失败：{0}", "解析設定失敗：{0}",
			"فشل تحليل الإعدادات: {0}", "सेटिंग का विश्लेषण विफल: {0}", "설정을 해석하지 못했습니다: {0}", "Échec de l'analyse des paramètres : {0}", "Falha ao interpretar as configurações: {0}"],
		ConfigDialog => ["このランチャーの設定を読めません（{0}）。\n配布された zip の中身（exe と設定ファイル）を、同じフォルダに置いてください。\nexe の名前を変えたときは、設定ファイルも同じ名前に変えてください。",
			"The launcher's settings cannot be read ({0}).\nPlace the contents of the distributed zip (the exe and the settings file) in the same folder.\nIf you renamed the exe, give the settings file the same name.",
			"No se puede leer la configuración del lanzador ({0}).\nColoque el contenido del zip distribuido (el exe y el archivo de configuración) en la misma carpeta.\nSi cambió el nombre del exe, dé el mismo nombre al archivo de configuración.",
			"无法读取此启动器的设置（{0}）。\n请将发布的 zip 中的文件（exe 和设置文件）放在同一个文件夹中。\n如果更改了 exe 的名称，请将设置文件也改为相同的名称。",
			"無法讀取此啟動器的設定（{0}）。\n請將發佈的 zip 中的檔案（exe 與設定檔）放在同一個資料夾中。\n如果更改了 exe 的名稱，請將設定檔也改為相同的名稱。",
			"تعذّرت قراءة إعدادات هذا المشغّل ({0}).\nضع محتويات ملف zip الموزَّع (ملف exe وملف الإعدادات) في المجلد نفسه.\nإذا غيّرت اسم ملف exe فاجعل ملف الإعدادات بالاسم نفسه.",
			"इस लॉन्चर की सेटिंग पढ़ी नहीं जा सकती ({0})।\nवितरित zip की सामग्री (exe और सेटिंग फ़ाइल) को एक ही फ़ोल्डर में रखें।\nअगर आपने exe का नाम बदला है, तो सेटिंग फ़ाइल का नाम भी वही रखें।",
			"이 런처의 설정을 읽을 수 없습니다 ({0}).\n배포된 zip의 내용(exe와 설정 파일)을 같은 폴더에 두세요.\nexe의 이름을 바꿨다면 설정 파일도 같은 이름으로 바꾸세요.",
			"Impossible de lire les paramètres de ce lanceur ({0}).\nPlacez le contenu du zip distribué (l'exe et le fichier de paramètres) dans le même dossier.\nSi vous avez renommé l'exe, donnez le même nom au fichier de paramètres.",
			"Não foi possível ler as configurações deste launcher ({0}).\nColoque o conteúdo do zip distribuído (o exe e o arquivo de configurações) na mesma pasta.\nSe você renomeou o exe, dê o mesmo nome ao arquivo de configurações."],
		UnknownAppId => ["不明なアプリIDです", "Unknown app ID", "ID de aplicación desconocido", "未知的应用 ID", "未知的應用程式 ID", "معرّف التطبيق غير معروف", "अज्ञात ऐप ID", "알 수 없는 앱 ID입니다", "ID d'application inconnu", "ID de aplicativo desconhecido"],
		NotInstalled => ["インストールが見つかりません", "The installation was not found", "No se encontró la instalación", "找不到已安装的程序", "找不到已安裝的程式",
			"لم يتم العثور على التثبيت", "इंस्टॉलेशन नहीं मिला", "설치된 항목을 찾을 수 없습니다", "Installation introuvable", "A instalação não foi encontrada"],
		NoManifest => ["マニフェストが未取得です", "The manifest has not been fetched yet", "El manifiesto aún no se ha obtenido", "尚未获取清单", "尚未取得清單",
			"لم يتم جلب ملف البيان بعد", "मैनिफ़ेस्ट अभी प्राप्त नहीं हुआ", "매니페스트를 아직 가져오지 못했습니다", "Le manifeste n'a pas encore été récupéré", "O manifesto ainda não foi obtido"],
		NoAppInManifest => ["マニフェストにこのアプリの情報がありません", "The manifest has no information about this app", "El manifiesto no contiene información de esta aplicación",
			"清单中没有此应用的信息", "清單中沒有此應用程式的資訊", "لا يحتوي ملف البيان على معلومات عن هذا التطبيق", "मैनिफ़ेस्ट में इस ऐप की जानकारी नहीं है",
			"매니페스트에 이 앱의 정보가 없습니다", "Le manifeste ne contient aucune information sur cette application", "O manifesto não tem informações sobre este aplicativo"],
		NoOsDist => ["このOS向けの配布情報がありません", "There is no distribution information for this OS", "No hay información de distribución para este sistema operativo",
			"没有适用于此操作系统的发布信息", "沒有適用於此作業系統的發佈資訊", "لا تتوفر معلومات توزيع لنظام التشغيل هذا", "इस OS के लिए वितरण की जानकारी नहीं है",
			"이 OS용 배포 정보가 없습니다", "Aucune information de distribution pour ce système d'exploitation", "Não há informações de distribuição para este sistema operacional"],
		PickInstallerTitle => ["{0} の旧バージョンのインストーラー（.{1}）を選択してください", "Select the installer (.{1}) of the previous version of {0}",
			"Seleccione el instalador (.{1}) de la versión anterior de {0}", "请选择 {0} 旧版本的安装程序（.{1}）", "請選擇 {0} 舊版本的安裝程式（.{1}）",
			"اختر برنامج التثبيت (.{1}) للإصدار السابق من {0}", "{0} के पुराने संस्करण का इंस्टॉलर (.{1}) चुनें", "{0}의 이전 버전 설치 프로그램(.{1})을 선택하세요",
			"Sélectionnez le programme d'installation (.{1}) de l'ancienne version de {0}", "Selecione o instalador (.{1}) da versão anterior de {0}"],
		InstallerFilter => ["インストーラー", "Installer", "Instalador", "安装程序", "安裝程式", "برنامج التثبيت", "इंस्टॉलर", "설치 프로그램", "Programme d'installation", "Instalador"],

		// 診断: ja, en だけ。ほかの言語は英語で表示する
		HashComputeFailed => ["検証用ハッシュの計算に失敗: {0}", "Failed to compute the verification hash: {0}", "", "", "", "", "", "", "", ""],
		UnsupportedPlatform => ["対象外プラットフォーム", "Unsupported platform", "", "", "", "", "", "", "", ""],
		HdiutilAttachFailed => ["hdiutil attach が失敗した: {0}", "hdiutil attach failed: {0}", "", "", "", "", "", "", "", ""],
		MountLineNotFound => ["マウントポイントの行が見つからない", "The mount point line was not found", "", "", "", "", "", "", "", ""],
		DeviceNodeNotFound => ["デバイスノードが見つからない", "The device node was not found", "", "", "", "", "", "", "", ""],
		MountPointNotFound => ["マウントポイントが見つからない", "The mount point was not found", "", "", "", "", "", "", "", ""],
		AppNotInDmg => ["dmg内に.appが見つからない", "No .app was found in the dmg", "", "", "", "", "", "", "", ""],
		DittoFailed => ["ditto によるコピーに失敗した", "Copying with ditto failed", "", "", "", "", "", "", "", ""],
		ProcessHandleFailed => ["インストーラーのプロセスハンドルを取得できなかった", "Could not get the installer's process handle", "", "", "", "", "", "", "", ""],
		ExitCodeFailed => ["終了コードの取得に失敗した: {0}", "Failed to get the exit code: {0}", "", "", "", "", "", "", "", ""],
		PublicKeyB64 => ["公開鍵のbase64デコードに失敗: {0}", "Failed to base64-decode the public key: {0}", "", "", "", "", "", "", "", ""],
		PublicKeyLen => ["公開鍵は32バイトである必要がある", "The public key must be 32 bytes", "", "", "", "", "", "", "", ""],
		PublicKeyFormat => ["公開鍵の形式が不正: {0}", "Invalid public key format: {0}", "", "", "", "", "", "", "", ""],
		SigB64 => ["署名のbase64デコードに失敗: {0}", "Failed to base64-decode the signature: {0}", "", "", "", "", "", "", "", ""],
		SigLen => ["署名は64バイトである必要がある", "The signature must be 64 bytes", "", "", "", "", "", "", "", ""],
		SigMismatch => ["署名が一致しない: {0}", "The signature does not match: {0}", "", "", "", "", "", "", "", ""],
		UpdateNoConfig => ["更新に設定ファイルが含まれていない", "The update does not include a settings file", "", "", "", "", "", "", "", ""],
		ConfigReadFailed => ["設定を読めない: {0}", "Cannot read the settings: {0}", "", "", "", "", "", "", "", ""],
		ConfigPathUnknown => ["設定ファイルの場所を決められない", "Cannot determine the settings file location", "", "", "", "", "", "", "", ""],
		NotInAppBundle => [".app の中から動いていない", "Not running from inside a .app", "", "", "", "", "", "", "", ""],
		RelaunchFailed => ["新しいランチャーを起動できなかった: {0}", "Could not start the new launcher: {0}", "", "", "", "", "", "", "", ""],
		NotGithubRepo => ["GitHub のリポジトリの形ではない: {0}", "Not a GitHub repository URL: {0}", "", "", "", "", "", "", "", ""],
		LauncherRepoNotGithub => ["ランチャー配布先のURLが GitHub のリポジトリの形ではない: {0}", "The launcher's distribution URL is not a GitHub repository URL: {0}", "", "", "", "", "", "", "", ""],
	}
}

/// 現在の言語のメッセージ。`{0}` `{1}` を引数で置き換える（引数は訳さない）
pub fn tr(msg: Msg, args: &[&dyn std::fmt::Display]) -> String {
	tr_in(current(), msg, args)
}

pub fn tr_in(lang: Lang, msg: Msg, args: &[&dyn std::fmt::Display]) -> String {
	let row = table(msg);
	let template = [row[lang.idx()], row[Lang::En.idx()], row[Lang::Ja.idx()]].into_iter().find(|s| !s.is_empty()).unwrap_or("");
	// 1 回の走査で置き換える（引数の文字に `{1}` があっても、あとの引数で書き換えられないように）
	let mut out = String::with_capacity(template.len());
	let mut rest = template;
	while let Some(start) = rest.find('{') {
		out.push_str(&rest[..start]);
		let tail = &rest[start..];
		let arg = tail.find('}').and_then(|end| tail[1..end].parse::<usize>().ok().and_then(|i| args.get(i)).map(|a| (end, a)));
		match arg {
			Some((end, a)) => { out.push_str(&a.to_string()); rest = &tail[end + 1..]; }
			None => { out.push('{'); rest = &tail[1..]; }
		}
	}
	out.push_str(rest);
	out
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn tr_in_substitutes_in_one_pass() {
		// 前の引数に `{1}` が入っていても、あとの引数で書き換えられない
		let s = tr_in(Lang::En, Msg::HashMismatch, &[&"{1}", &"actual"]);
		assert_eq!(s, "The downloaded file's hash does not match (expected: {1}, actual: actual)");
	}

	#[test]
	fn from_tag_maps_os_language_tags() {
		assert_eq!(Lang::from_tag("ja-JP"), Some(Lang::Ja));
		assert_eq!(Lang::from_tag("en_US.UTF-8"), Some(Lang::En));
		assert_eq!(Lang::from_tag("zh-CN"), Some(Lang::ZhHans));
		assert_eq!(Lang::from_tag("zh-Hans-CN"), Some(Lang::ZhHans));
		assert_eq!(Lang::from_tag("zh"), Some(Lang::ZhHans));
		assert_eq!(Lang::from_tag("zh-TW"), Some(Lang::ZhHant));
		assert_eq!(Lang::from_tag("zh-HK"), Some(Lang::ZhHant));
		assert_eq!(Lang::from_tag("zh_Hant_TW"), Some(Lang::ZhHant));
		assert_eq!(Lang::from_tag("pt-PT"), Some(Lang::PtBr));
		assert_eq!(Lang::from_tag("pt-BR"), Some(Lang::PtBr));
		assert_eq!(Lang::from_tag("ar-EG"), Some(Lang::Ar));
		assert_eq!(Lang::from_tag("de-DE"), None);
	}

	#[test]
	fn detect_takes_the_first_supported_tag_and_falls_back_to_english() {
		assert_eq!(Lang::detect(&["de-DE", "ko-KR", "en-US"]), Lang::Ko);
		assert_eq!(Lang::detect(&["de-DE", "it"]), Lang::En);
		assert_eq!(Lang::detect::<&str>(&[]), Lang::En);
	}

	#[test]
	fn codes_round_trip() {
		for l in Lang::ALL { assert_eq!(Lang::from_code(l.code()), Some(l)); }
		assert_eq!(Lang::from_code("xx"), None);
	}

	#[test]
	fn tr_replaces_arguments_and_keeps_facts_untouched() {
		assert_eq!(tr_in(Lang::Ja, Msg::DownloadFailed, &[&"HTTP 404"]), "取得に失敗: HTTP 404");
		assert_eq!(tr_in(Lang::Es, Msg::DownloadFailed, &[&"HTTP 404"]), "Error de descarga: HTTP 404");
		assert_eq!(tr_in(Lang::Ko, Msg::HashMismatch, &[&"aa", &"bb"]), "내려받은 파일의 해시가 일치하지 않습니다 (기대값: aa, 실제값: bb)");
	}

	#[test]
	fn missing_translations_fall_back_to_english_then_japanese() {
		assert_eq!(tr_in(Lang::Fr, Msg::DittoFailed, &[]), "Copying with ditto failed");
		assert_eq!(tr_in(Lang::Ja, Msg::DittoFailed, &[]), "ditto によるコピーに失敗した");
	}

	#[test]
	fn every_message_has_japanese_and_english_and_consistent_placeholders() {
		let all = [
			Msg::DialogTitle, Msg::Cancelled, Msg::DownloadFailed, Msg::HashMismatch, Msg::CurlFailed, Msg::CurlFailedDetail, Msg::UrlOpenFailed,
			Msg::ExecNotFound, Msg::InstallerFailed, Msg::InstallerLaunchFailed, Msg::ManifestFetch, Msg::ManifestSignature, Msg::ManifestParse,
			Msg::SignatureFetch, Msg::UpdateFetch, Msg::UpdateSignature, Msg::UpdateParse, Msg::UpdateDownload, Msg::UpdateMismatch, Msg::UpdateInstall,
			Msg::EmbeddedVersionMismatch, Msg::WriteMaybeDenied, Msg::ConfigNotFound, Msg::ConfigIo, Msg::ConfigJson, Msg::ConfigDialog,
			Msg::UnknownAppId, Msg::NotInstalled, Msg::NoManifest, Msg::NoAppInManifest, Msg::NoOsDist, Msg::PickInstallerTitle, Msg::InstallerFilter,
			Msg::HashComputeFailed, Msg::UnsupportedPlatform, Msg::HdiutilAttachFailed, Msg::MountLineNotFound, Msg::DeviceNodeNotFound,
			Msg::MountPointNotFound, Msg::AppNotInDmg, Msg::DittoFailed, Msg::ProcessHandleFailed, Msg::ExitCodeFailed, Msg::PublicKeyB64,
			Msg::PublicKeyLen, Msg::PublicKeyFormat, Msg::SigB64, Msg::SigLen, Msg::SigMismatch, Msg::UpdateNoConfig, Msg::ConfigReadFailed,
			Msg::ConfigPathUnknown, Msg::NotInAppBundle, Msg::RelaunchFailed, Msg::NotGithubRepo, Msg::LauncherRepoNotGithub,
		];
		let placeholders = |s: &str| -> Vec<usize> { (0..4).filter(|i| s.contains(&format!("{{{i}}}"))).collect() };
		for m in all {
			let row = table(m);
			assert!(!row[0].is_empty() && !row[1].is_empty(), "{m:?} に日本語か英語がない");
			for (i, s) in row.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
				assert_eq!(placeholders(s), placeholders(row[0]), "{m:?} の {} で、引数の位置が日本語と違う", Lang::ALL[i].code());
			}
		}
	}
}
