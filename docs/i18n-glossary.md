# 多言語化の用語集（ランチャー）

ランチャーの画面・メッセージ・プレイヤー向けマニュアルを訳すときの、用語の決め。**訳を直す・足すときは、まずこの表を見て、同じ語は同じ訳にする。**
辞書は `app/ui/i18n/<言語>.js`（画面）と `core/src/i18n.rs`（Rust 側のメッセージ）。

## 品質について

- 訳文は、AI（Claude）が書いた下書きで、**母語話者の確認を受けていない**。とくにアラビア語・ヒンディー語は、確認を優先したい。
- 誤訳を見つけたら、辞書の該当の行を直して、この表も合わせる（Issue でも、直接でも）。
- 用語は、Mozilla の Firefox の翻訳済みファイル（[mozilla-l10n/firefox-l10n](https://github.com/mozilla-l10n/firefox-l10n)）の同じ意味の語と照合した（2026-12-19）。
  照合しただけで、訳文は写していない。Firefox が文脈ごとに揺れている語は、このランチャーの文脈で選んだ（下の注）。

## 対応言語と、OS の言語からの選び方

| コード | 言語 | OS の言語（`navigator.languages`）の対応 |
|---|---|---|
| `ja` | 日本語（基準） | `ja*` |
| `en` | English | `en*`、および対応外の言語すべて |
| `es` | Español | `es*` |
| `zh-Hans` | 简体中文 | `zh-CN`・`zh-SG`・`zh-Hans*`、`zh` のみ |
| `zh-Hant` | 繁體中文 | `zh-TW`・`zh-HK`・`zh-MO`・`zh-Hant*` |
| `ar` | العربية（右から左） | `ar*` |
| `hi` | हिन्दी | `hi*` |
| `ko` | 한국어 | `ko*` |
| `fr` | Français | `fr*` |
| `pt-BR` | Português (Brasil) | `pt*`（ポルトガルのポルトガル語も、ブラジル向けの訳で表示） |

## 用語

| 日本語 | English | Español | 简体中文 | 繁體中文 | العربية | हिन्दी | 한국어 | Français | Português (BR) |
|---|---|---|---|---|---|---|---|---|---|
| ランチャー | Launcher | Lanzador | 启动器 | 啟動器 | المشغّل | लॉन्चर | 런처 | Lanceur | Launcher |
| 起動（する） | Launch | Iniciar | 启动 | 啟動 | تشغيل | चलाएँ | 실행 | Lancer | Iniciar |
| 更新（する） | Update | Actualizar | 更新 | 更新 | تحديث | अपडेट करें | 업데이트 | Mettre à jour | Atualizar |
| ダウンロード | Download | Descargar | 下载 | 下載 | تنزيل | डाउनलोड | 다운로드 | Télécharger | Baixar |
| インストール | Install | Instalar | 安装 | 安裝 | تثبيت | इंस्टॉल | 설치 | Installer | Instalar |
| インストール済み | Installed | Instalado | 已安装 | 已安裝 | مثبّت | इंस्टॉल किए गए | 설치됨 | Installé | Instalado |
| 未インストール | Not installed | No instalado | 未安装 | 未安裝 | غير مثبّت | इंस्टॉल नहीं किए गए | 설치되지 않음 | Non installé | Não instalado |
| 最新 | Latest | Última | 最新 | 最新 | الأحدث | नवीनतम | 최신 | Dernière | Mais recente |
| 版（バージョン） | Version | Versión | 版本 | 版本 | الإصدار | संस्करण | 버전 | Version | Versão |
| キャンセル | Cancel | Cancelar | 取消 | 取消 | إلغاء | रद्द करें | 취소 | Annuler | Cancelar |
| 再試行 | Retry | Reintentar | 重试 | 重試 | إعادة المحاولة | फिर कोशिश करें | 다시 시도 | Réessayer | Tentar novamente |
| 閉じる | Close | Cerrar | 关闭 | 關閉 | إغلاق | बंद करें | 닫기 | Fermer | Fechar |
| 開く | Open | Abrir | 打开 | 開啟 | فتح | खोलें | 열기 | Ouvrir | Abrir |
| フォルダを開く | Open folder | Abrir carpeta | 打开文件夹 | 開啟資料夾 | فتح المجلد | फ़ोल्डर खोलें | 폴더 열기 | Ouvrir le dossier | Abrir pasta |
| 更新を確認 | Check for updates | Buscar actualizaciones | 检查更新 | 檢查更新 | التحقق من التحديثات | अपडेट के लिए जांच करें | 업데이트 확인 | Rechercher des mises à jour | Verificar atualizações |
| インストーラー | Installer | Instalador | 安装程序 | 安裝程式 | برنامج التثبيت | इंस्टॉलर | 설치 프로그램 | Programme d'installation | Instalador |
| セキュリティソフト | Security software | Software de seguridad | 安全软件 | 資安軟體 | برنامج الأمان | सुरक्षा सॉफ़्टवेयर | 보안 프로그램 | Logiciel de sécurité | Software de segurança |
| 公式サイト | Official site | Sitio oficial | 官方网站 | 官方網站 | الموقع الرسمي | आधिकारिक साइट | 공식 사이트 | Site officiel | Site oficial |
| 不具合の報告 | Report a problem | Informar de un problema | 报告问题 | 回報問題 | الإبلاغ عن مشكلة | समस्या की रिपोर्ट करें | 문제 신고 | Signaler un problème | Relatar um problema |
| 使い方 | How to use | Cómo usar | 使用方法 | 使用說明 | طريقة الاستخدام | उपयोग कैसे करें | 사용 방법 | Mode d'emploi | Como usar |
| 作品（ゲーム） | game | juego | 游戏 | 遊戲 | لعبة | गेम | 게임 | jeu | jogo |
| 製品版 | full version | versión completa | 正式版 | 正式版 | النسخة الكاملة | पूर्ण संस्करण | 정식판 | version complète | versão completa |
| 体験版 | trial version | versión de prueba | 试玩版 | 試玩版 | النسخة التجريبية | ट्रायल संस्करण | 체험판 | version d'essai | versão de teste |
| 配布元 | distributor | distribuidor | 发行方 | 發行方 | الموزّع | वितरक | 배포처 | diffuseur | distribuidor |
| 言語 | Language | Idioma | 语言 | 語言 | اللغة | भाषा | 언어 | Langue | Idioma |
| OS の言語に従う | Follow the system language | Idioma del sistema | 跟随系统语言 | 跟隨系統語言 | لغة النظام | सिस्टम की भाषा | 시스템 언어 | Langue du système | Idioma do sistema |
| 順番待ち… | Waiting… | Esperando… | 等待中… | 等待中… | في الانتظار… | प्रतीक्षा में… | 대기 중… | En attente… | Aguardando… |
| 準備中… | Preparing… | Preparando… | 准备中… | 準備中… | جارٍ التحضير… | तैयारी हो रही है… | 준비 중… | Préparation… | Preparando… |
| 確認中… | Checking… | Comprobando… | 检查中… | 檢查中… | جارٍ التحقق… | जाँच हो रही है… | 확인 중… | Vérification… | Verificando… |
| ダウンロード中 | Downloading | Descargando | 正在下载 | 正在下載 | جارٍ التنزيل | डाउनलोड हो रहा है | 다운로드 중 | Téléchargement | Baixando |
| インストール中… | Installing… | Instalando… | 正在安装… | 正在安裝… | جارٍ التثبيت… | इंस्टॉल हो रहा है… | 설치 중… | Installation… | Instalando… |
| 更新中… | Updating… | Actualizando… | 正在更新… | 正在更新… | جارٍ التحديث… | अपडेट हो रहा है… | 업데이트 중… | Mise à jour… | Atualizando… |
| 失敗 | Failed | Error | 失败 | 失敗 | فشل | विफल | 실패 | Échec | Falha |
| 確認できません | Cannot verify | No se puede comprobar | 无法确认 | 無法確認 | تعذّر التحقق | जाँच नहीं हो सकी | 확인할 수 없음 | Vérification impossible | Não foi possível verificar |

## 注（訳の選び方）

- **Update**: ボタンは動詞（更新する）。状態表示は名詞・形容詞（「更新あり」= update available）。Firefox では場面で変わる（es の actualizar／actualización など）。
- **Cancel**: Firefox のダウンロードの「キャンセル」は、日本語で「中断」だが、このランチャーは「キャンセル」で統一する（既存の画面と合わせる）。
- **繁體中文の「設定」**: Firefox は「設定」と「選項」が混在する。このランチャーでは使わない（画面に設定項目がない）。
- **Yes／No**: Firefox の zh-TW は「有／無」だが、対話の「はい／いいえ」ではない文脈のものだった。使わず、動詞のボタン（更新・閉じる）で答える形にしている。
- **ポルトガル語の Download**: ブラジルでは `baixar`（動詞）と `download`（名詞）が併存する。ボタンは `Baixar`、名詞は `download`。
- **アラビア語**: ボタンは名詞形（تحديث・تنزيل）、Firefox は命令形（حدّث・نزّل）。ここでは、短く言い切る名詞形を使う。母語話者の確認で直す前提。
- **敬語の水準**: 日本語（です・ます）に合わせ、es は tú、fr は vous、ko は 합쇼체（합니다／하세요）、pt-BR は você、zh は您でなく你（画面の文言では主語を省く）。
