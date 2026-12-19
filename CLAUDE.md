# AppShelf（Shelf）— 開発時の留意事項

経緯や未完了事項は `TODO.md`（ルート）を参照。ここには、何度も踏みそうな作業上の知見と、設計の原則だけを置く。
使い方は `README.md`、プレイヤー向けは `docs/player-manual.md`、制作者向けは `docs/manual.md`。

## 設計の原則：シンプルに、透明に

Shelf は、**エンドユーザーの環境を調べ、アプリをダウンロードしてインストールする**。信頼してもらう前提なので、
何をしているかを、使う人にも読む人にも見えるようにする。

- **シンプル**: 依存は最小にする。HTTP は reqwest 等を足さず、OS 標準の `curl` を絶対パスで呼ぶ。新しい機能・依存を足す前に、
  足さずに済む形を先に探す。
- **透明**: 環境について読むものは、起動中のゲームの検出に必要な範囲（インストール先・版・チェックサム）に限る。
  外部コマンドの呼び出し・ネットワーク通信・ファイルの書き込みは、コード上で「どこで何をするか」が追える場所に置く。
  利用者に見せない通信・計測・常駐は作らない。取得物は、署名付きマニフェストの値と照合してから使う。
- 利用者に見せるメッセージは、起きたことをそのまま書く（例: 取得失敗は curl の HTTP ステータスまで出す）。
- 迷ったら、機能を足さず、挙動を文書（`docs/`）に書いて見えるようにする方を選ぶ。

## 名前の付け方

- **利用者に見える文字（画面・ダイアログ・マニュアル・エラー文）には、「Shelf」「AppShelf」を使わない**。「ランチャー」「ランチャー生成ツール」と書く
  （ランチャーの画面の見出しは、サークルが付けた `launcherName`）。
- 「Shelf」「AppShelf」は内部のコード名に使う: リポジトリ名・crate 名・npm パッケージ名・ビルドの成果物名・ソース中のコメント。
- アプリの識別子は `com.famibee.appshelf`（ランチャー）と `com.famibee.appshelf-gen`（生成ツール）。設定の保存先
  （mac: `~/Library/Application Support/<識別子>/`、Windows: `%APPDATA%\<識別子>\`）はこの名前で決まる。
  旧識別子は `com.afterlife.shelf`・`com.afterlife.shelf-gen`。変えると保存先が変わり、設定が読めなくなる。
- 例外: `app/` の `productName` は `Shelf` のまま（ビルドの成果物名・`scripts/build.mjs`・生成ツールの取り出し処理が依存している）。
  mac のメニューバーなど、OS が `productName` から取る表示には「Shelf」が出る。

## 構成

- `core/` UI 非依存の判定ロジック（crate `shelf_core`）／`app/` ランチャー本体（crate `shelf`）／`gen/` 生成ツール（crate `shelf_gen`）。
  1 つの Cargo workspace。クレート名は 3 つとも別にする（同名だと `path` 依存が解決できない）。
- `package.json` の scripts は `<動作>:<対象>` 形式: `dev:launcher`・`dev:generator`・`build:launcher`・`build:generator`・
  `icon:launcher`・`icon:generator`・`test`。launcher = `app/`、generator = `gen/`。
- 既定ブランチは `main`。
- 版の管理とリリースは release-please（`release-please-config.json`）。`feat`・`fix` のコミットの1行目がリリースノートに載る。
  版（`package.json`・2つの `tauri.conf.json`）と `CHANGELOG.md` は、手で書き換えない。

## mac↔Windows の2環境（Syncthing）

共通の決まりは skill: `win-mac-env`。実機（Win）でしか確かめられない検証（Win 向けスタブのビルド、コンソール窓が出ないことの確認など）は、
Win 側セッションへ依頼する。mac で手元ビルドするときの Win 向けスタブは `gen/prebuilt/x86_64-pc-windows-msvc/shelf.exe`（gitignore 済み）に置く。
生成ツールは、ビルド時に `target/stubs/` へ作ったスタブを同梱して使う（実行時に cargo や Node を呼ばない）。

## 多言語化（ランチャー）

- ランチャーの画面の文字は `app/ui/i18n/<言語>.js`（ja が基準）、Rust 側が作る利用者向けのメッセージは `core/src/i18n.rs`。**文字を足す・変えるときは、全言語分を足す**
  （画面は `bun run test:i18n` が、キーと `{引数}` の過不足を調べる。Rust 側は `cargo test` が調べる）。用語は `docs/i18n-glossary.md` にそろえる。
- 文字をコードへ直接書かない（画面は `t('キー')`、Rust は `i18n::tr(Msg::…)`）。事実（HTTP ステータス・終了コード・ハッシュ・OS のエラー文）は訳さず、引数で差し込む。
- 対応言語を足すときは、`i18n.js` の `I18N_LANGS`、`index.html` の script、`core/src/i18n.rs` の `Lang`、`docs/i18n-glossary.md`、`player-manual.<言語>.md`（全ページ先頭の言語リンクの行も）を合わせる。
- 母語話者の確認用の対訳表は `docs/translation-review/<言語>.csv`。**辞書（画面・`core/src/i18n.rs`）を直したら `bun run review:csv` で作り直す**（手で直さない）。訳の誤りは issue / PR で受け付ける（有償の校正や外部サービスは使わない方針）。
- 生成ツール（`gen/`）の画面は、日本語だけ（多言語化の対象外）。
- OS が出すダイアログのボタン（「OK」など）は、選んだ言語にならず、OS の言語で出る（OS 任せ。受け容れた制約）。
- `README.md` は、日本語（上）と English（下の `#english`）を 1 つのファイルに持つ。**どちらかを直したら、もう一方も直す**。

## 開発で踏みやすい点

- **Rust は rustup 版を使う**。Homebrew 版が PATH で勝つ。`PATH="$HOME/.cargo/bin:$PATH" RUSTC="$HOME/.cargo/bin/rustc"` を付ける。
- **`ui/` を編集したら `cargo build` をやり直す**。`frontendDist` を埋め込む構成のため。
- **`tauri dev` の実行中に `ui/` のファイルを編集すると、ウィンドウが再読み込みされる**。生成・公開などの処理中だと、
  Rust 側の処理は続くのに、結果を受け取る画面側の状態が消える（2026-12-12 に踏んだ）。実行中は編集しない。
- **`ELECTRON_RUN_AS_NODE` が残っていると、起動する Electron 製ゲームが Node として動き、ウィンドウを出さず終了する**。
  Claude Code のシェルはこの変数を継承している。`launch.rs`・`download.rs` は子プロセスから除去済み。手動検証時は
  `env -u ELECTRON_RUN_AS_NODE` を付ける。
- **`SHELF_CONFIG`・`SHELF_MAC_APPS_DIR`・`SHELF_WIN_DIRS`** で、実機の `/Applications` 等を汚さずに動作確認できる（`dev-fixtures/`・`gen_dev_fixtures`）。
- **Windows で `cargo build` が `os error 5`（アクセス拒否）で止まるときは、Avast の自動サンドボックスが `build-script-build.exe` を保留している**。Win の `target\` を Avast の例外に登録して解消した。
- **署名鍵を失うと既配布のランチャーが全て検証できなくなる**。`~/.shelf-gen/signing-key.json` を手元でバックアップする。
- **マニュアルの URL（`docs/player-manual.md`）は、配布済みランチャーに埋め込まれる**。ファイルの場所・名前を変えない。
- Windows: 2 枚目の WebView2 を同期生成するとデッドロックする。別ウィンドウ機能を足すときは `#[cfg(windows)]` で無効化し、ネイティブ実装に置き換える。
- macOS の TCC 権限はコード署名の同一性に紐づく。権限が絡む検証は、安定した署名のビルド済み `.app` で行う。
- **mac で画面を撮って GUI を操作するときは座標を換算する**。`screencapture` は物理ピクセル（Retina は論理の2倍）、
  `osascript` の `click at` は論理座標。画像を縮小して読んだ場合は、その縮小率も戻す。

## 公開しない情報

このリポジトリは Public。非公開の指示・機器固有の情報（実作品名・バケット名・LAN の IP など）は、git 管理外の
`docs/CLAUDE.private.md` と `docs/TODO.private.md`（`.gitignore` 済み）。公開物（コード・テスト・文書・コミットメッセージ）に書かない。

@docs/CLAUDE.private.md
