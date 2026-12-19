# AppShelf

**日本語** | [English](#english)

SKYNovel/BlueSNovel製ゲーム（同一サークルの複数作品）をまとめて管理するランチャー。
プレイヤーはマニュアルなしで使える想定。Lockstep（複数機器での同時動作テスト治具）とは
別アプリ。使い方は `docs/player-manual.md`（プレイヤー向け。翻訳版は、ページ先頭のリンクから）と `docs/manual.md`（制作者向け）、未完了事項は `TODO.md`、開発時の留意事項は `CLAUDE.md` を参照。

ランチャーの画面・メッセージ・プレイヤー向けマニュアルは、日本語・English・Español・简体中文・繁體中文・العربية・हिन्दी・한국어・Français・Português (Brasil) で表示できる。訳は、ネイティブによる確認を受けていない下書き。誤りに気づいたら、[対訳表](docs/translation-review/)（言語ごとの CSV）の形で修正案を、issue か Pull Request で教えてほしい。生成ツール自身の画面は日本語のみ。

## 開発中の機能

- **旧版（AIRNovel / Adobe AIR 製）を持つ購入者への、新版（SKYNovel 版）の案内**は、**開発中**です。動作確認が終わるまで、制作者は使わないでください
  （詳細は `docs/manual.md` の「旧版（Adobe AIR 製）の購入確認」、確認の残りは `TODO.md`）。

## 免責事項

- 生成ツールとランチャーは、[MIT License](LICENSE) のもと、現状のまま無保証で提供する。利用や、利用できなかったことで生じた損害について、作者は責任を負わない。
- どちらも Apple の公証や Windows のコード署名を受けていないため、OS やセキュリティソフトが警告を出したり、起動を止めたりすることがある。
- セキュリティソフトの「例外」に登録した場所は、検査されなくなる。この README やマニュアルの案内に従って例外を登録するかどうかは、ご自身の判断と責任で決めてほしい。

## 生成ツールのインストール

ランチャーを作る制作者向け（プレイヤーは、サークルが配るランチャーを使う）。
**[最新版をダウンロード](https://github.com/famibee/AppShelf/releases/latest)**

| お使いのOS | ダウンロードするファイル |
|---|---|
| mac | `launcher-generator_<版>_universal.dmg` |
| Windows | `launcher-generator_<版>_x64-setup.exe` |

このツールは Apple の公証や Windows のコード署名（いずれも有料）を受けていないため、**初回だけ警告が出る**。
配布ファイルは、このリポジトリのソースから GitHub Actions でビルドしている。

### mac

1. dmg を開き、アプリを「Applications」へドラッグする。
2. アプリを開くと次の警告が出るので、**「完了」**を押す（「ゴミ箱に入れる」は押さない）。

   <img src="docs/mat/mac1.png" width="260" alt="「開いていません」の警告">

3. アップルメニュー →「システム設定」→「プライバシーとセキュリティ」を開き、下の方の**「このまま開く」**を押す。

   <img src="docs/mat/mac2.png" width="600" alt="「プライバシーとセキュリティ」の「このまま開く」ボタン">

4. 確認が出たら、もう一度「このまま開く」を押して、パスワード（または Touch ID）で許可する。2回目からは、そのまま開ける。

### Windows

ブラウザがダウンロードを止めた場合は、ダウンロード一覧で、そのファイルを「保存」（保持）する。

1. setup.exe を実行する。青い（紫の）画面が出たら、**「詳細情報」**を押す。

   <img src="docs/mat/win1.png" width="400" alt="SmartScreen の画面の「詳細情報」">

2. **「実行」**を押して、画面の指示どおりにインストールする。

   <img src="docs/mat/win2.png" width="400" alt="SmartScreen の画面の「実行」">

### Windows: Avast に止められるとき

Avast（アバスト）が生成ツールやランチャーを隔離・削除したり、起動を止めたりすることがある。その場合は、Avast の「例外」に、生成ツールとランチャーのフォルダを登録する。

1. Avast を開き、メニューから**「設定」→「一般」→「例外」**を選ぶ。
2. **「例外を追加する」**を押し、生成ツールのインストール先フォルダと、ランチャー（exe と設定ファイル）のあるフォルダを選んで追加する。
3. 隔離されたファイルがあれば、Avast の「隔離」から復元してから、もう一度起動する。

<img src="docs/mat/win-avast.png" width="500" alt="Avast の設定「一般」→「例外」。例外に生成ツールとランチャーのフォルダが登録されている">

例外に入れたフォルダは Avast の検査から外れる。入れるのは、自分で用意した生成ツールとランチャーだけにする。

ランチャーの「更新」で取得したインストーラーが止められるときは、ダウンロード先 `%LOCALAPPDATA%\com.famibee.appshelf\downloads` を例外に追加し、更新が済んだら外す。

### 使う前に

- インストーラーの中身を読むために 7-Zip を入れておく（mac: `brew install sevenzip`、Windows: [7-Zip 公式](https://www.7-zip.org/)のインストーラー）。
- **別の機器でも同じランチャーを扱う場合は、初めて起動する前に署名鍵をコピーする。** 詳しくは [使い方（制作者向け）](docs/manual.md)。

## 構成

```
AppShelf/
├── core/          UI非依存の判定ロジック（crate: shelf_core）
├── app/           ランチャー本体（プレイヤー向け・配布スタブ。crate: shelf）
├── gen/           生成ツール（開発者向け。crate: shelf_gen）
├── dev-fixtures/  生成ツールを使わずモック動作を確認するための材料
└── docs/          マニュアル（player-manual.md＝プレイヤー向け、manual.md＝制作者向け）
```

## 開発

```sh
bun install
# core のテスト（rustupのRust版を明示する。Homebrew版がPATHで勝つため）
PATH="$HOME/.cargo/bin:$PATH" RUSTC="$HOME/.cargo/bin/rustc" RUSTDOC="$HOME/.cargo/bin/rustdoc" cargo test -p shelf_core

# 開発用フィクスチャの生成（設定・マニフェスト・署名・偽インストール一式を dev-fixtures/ に作る）
PATH="$HOME/.cargo/bin:$PATH" RUSTC="$HOME/.cargo/bin/rustc" cargo run -p shelf_core --bin gen_dev_fixtures

# モックで起動（実機の/Applicationsを汚さない）
SHELF_CONFIG=$PWD/dev-fixtures/config.json \
SHELF_MAC_APPS_DIR=$PWD/dev-fixtures/fake-install \
PATH="$HOME/.cargo/bin:$PATH" RUSTC="$HOME/.cargo/bin/rustc" \
bun run dev:launcher
```

開発用フィクスチャは mac のパス・`.app` 構成が前提。Win で使うには、config の `manifestUrl` を
`file:///C:/...` 形式にし、`.app` ではなく `<名前>\resources\app.asar` の構成で偽インストールを作り、
`SHELF_WIN_DIRS` でその親フォルダを指す。Win の実インストール先は electron-builder がパッケージ名
（`package.json` の `name`）をフォルダ名に使うため、`appName`（表示名）と違うことがある。その場合は
config の `winInstallDirName` を設定する（生成ツールはプロジェクトの `package.json` の `name` を自動で入れるので、入力欄は無い）。

`ui/` を直したら `cargo build` をやり直す（`frontendDist` を埋め込む構成のため、JS だけ
直してアプリを再起動しても古いコードのまま）。

表示言語の辞書は `app/ui/i18n/`（画面）と `core/src/i18n.rs`（Rust が作るメッセージ）。`bun run test:i18n` が、画面の辞書のキーと引数の過不足を調べる。言語の足し方は `CLAUDE.md` の「多言語化」。

## 生成ツールのビルドと配布

利用者向けの入手方法・使い方は `docs/manual.md`。

```sh
bun run build:generator   # 配布物を dist-local/ に作る（mac: dmg、Windows: setup.exe）
```

ランチャー本体（スタブ）は、ビルドのときに `target/stubs/` に作って生成ツールに同梱する（`build:stubs`）。
Win 向けの本体はクロスコンパイルできないので、mac で手元ビルドするときは、Windows でビルドした `shelf.exe`
（`bun run build:launcher`）を `gen/prebuilt/x86_64-pc-windows-msvc/` に置いておく。無ければ win 版なしでビルドされる。

配布物は GitHub Actions で作る。版の管理は release-please。

1. `main` に `feat`・`fix` のコミットを push すると、版を上げるリリース PR が作られる（以後の push で更新される）。
2. 出したいときに、その PR をレビューで承認（Approve）する。持ち主の承認なら、自動でマージされる。
3. Windows と mac でビルドして（約15〜20分）、dmg と setup.exe を置いた Release が公開される。

ビルドが失敗すると Release は下書きのまま残る。原因が一時的なら、その実行の「Re-run failed jobs」でやり直す。
Actions の「release」の「Run workflow」は、下書きに置くだけ（ビルドの試し用）。

準備として、GitHub App をリポジトリに入れ、Actions の変数 `RELEASE_APP_CLIENT_ID` と secret `RELEASE_APP_PRIVATE_KEY` を登録する。

## 生成ツール（開発者向け）

```sh
bun run dev:generator
```

`dev:generator` は、同梱する本体を作り直してから起動する（`app/` を直した内容が反映される）。
署名鍵は `~/.shelf-gen/signing-key.json`（リポジトリ外）。

---

<a id="english"></a>

# AppShelf (English)

[日本語](#appshelf) | **English**

> This section is the English translation of the Japanese text above. When the two differ, the Japanese is the original. The screenshots show the Japanese user interface. Keep both sections in sync when you edit this file.

A launcher that manages games made with SKYNovel / BlueSNovel (several games from the same circle) in one place.
Players are expected to be able to use it without reading a manual. It is a separate app from Lockstep (a jig for running the same game on several devices at once). For how to use it, see `docs/player-manual.md` (for players; translations are linked at the top of the page) and `docs/manual.md` (for creators, Japanese only). Unfinished items are in `TODO.md`, and notes for developers are in `CLAUDE.md`.

The launcher's screens, messages and player manual are available in Japanese, English, Spanish, Simplified and Traditional Chinese, Arabic, Hindi, Korean, French and Brazilian Portuguese. The translations are drafts that have not been reviewed by native speakers. If you notice a mistake, please send a correction by issue or pull request, using the [review sheets](docs/translation-review/) (one CSV per language). The launcher generator's own screens are in Japanese only.

## Features under development

- **Guiding buyers who own a previous version (AIRNovel / Adobe AIR) to the new version (SKYNovel)** is **under development**. Creators should not use it until it has been verified
  (for details see "Purchase check for previous versions (Adobe AIR)" in `docs/manual.md`; the remaining checks are in `TODO.md`).

## Disclaimer

- The generator and the launcher are provided under the [MIT License](LICENSE), as is, without warranty. The author is not liable for any damage caused by using them or by being unable to use them.
- Neither is notarized by Apple or code-signed for Windows, so the OS or security software may show warnings or block them from starting.
- Folders you register as "exceptions" in security software are no longer scanned. Whether to register exceptions as described in this README or the manuals is your own decision and responsibility.

## Installing the generator

For creators who make launchers (players use the launcher distributed by the circle).
**[Download the latest version](https://github.com/famibee/AppShelf/releases/latest)**

| Your OS | File to download |
|---|---|
| mac | `launcher-generator_<version>_universal.dmg` |
| Windows | `launcher-generator_<version>_x64-setup.exe` |

This tool is not notarized by Apple or code-signed for Windows (both cost money), so **a warning appears the first time you open it**.
The distributed files are built from this repository's source with GitHub Actions.

### mac

1. Open the dmg and drag the app into "Applications".
2. When you open the app, the following warning appears. Press **"Done"** (do not press "Move to Trash").

   <img src="docs/mat/mac1.png" width="260" alt="The 'was not opened' warning (Japanese UI)">

3. Open the Apple menu → "System Settings" → "Privacy & Security", and press **"Open Anyway"** near the bottom.

   <img src="docs/mat/mac2.png" width="600" alt="The 'Open Anyway' button in 'Privacy & Security' (Japanese UI)">

4. If a confirmation appears, press "Open Anyway" again and allow it with your password (or Touch ID). From the second time on, it opens normally.

### Windows

If the browser blocked the download, "Keep" the file in the download list.

1. Run setup.exe. If a blue (purple) screen appears, press **"More info"**.

   <img src="docs/mat/win1.png" width="400" alt="'More info' on the SmartScreen screen (Japanese UI)">

2. Press **"Run anyway"** and install by following the instructions on the screen.

   <img src="docs/mat/win2.png" width="400" alt="'Run anyway' on the SmartScreen screen (Japanese UI)">

### Windows: when Avast blocks it

Avast may quarantine or delete the generator or the launcher, or stop it from starting. In that case, register the folders of the generator and the launcher in Avast's "Exceptions".

1. Open Avast and choose **"Settings" → "General" → "Exceptions"** from the menu.
2. Press **"Add exception"**, and select and add the generator's install folder and the folder that contains the launcher (the exe and its settings file).
3. If any files were quarantined, restore them from Avast's "Quarantine" and start again.

<img src="docs/mat/win-avast.png" width="500" alt="Avast 'Settings' → 'General' → 'Exceptions', with the generator and launcher folders registered (Japanese UI)">

Folders in the exceptions are excluded from Avast's scans. Add only the generator and the launcher that you prepared yourself.

If the installer fetched by the launcher's "Update" is blocked, add the download folder `%LOCALAPPDATA%\com.famibee.appshelf\downloads` to the exceptions, and remove it once the update is finished.

### Before you start

- Install 7-Zip so that the contents of installers can be read (mac: `brew install sevenzip`; Windows: the installer from the [official 7-Zip site](https://www.7-zip.org/)).
- **If you will use the same launcher on another device, copy the signing key before the first launch.** For details see [How to use (for creators)](docs/manual.md).

## Structure

```
AppShelf/
├── core/          UI-independent logic (crate: shelf_core)
├── app/           The launcher itself (for players; the distributed stub. crate: shelf)
├── gen/           The generator (for developers. crate: shelf_gen)
├── dev-fixtures/  Material for checking mock behavior without the generator
└── docs/          Manuals (player-manual.md = for players, manual.md = for creators)
```

## Development

```sh
bun install
# Tests for core (use the rustup Rust explicitly; the Homebrew one wins on PATH)
PATH="$HOME/.cargo/bin:$PATH" RUSTC="$HOME/.cargo/bin/rustc" RUSTDOC="$HOME/.cargo/bin/rustdoc" cargo test -p shelf_core

# Generate the development fixtures (a set of settings, manifest, signature and fake installs, in dev-fixtures/)
PATH="$HOME/.cargo/bin:$PATH" RUSTC="$HOME/.cargo/bin/rustc" cargo run -p shelf_core --bin gen_dev_fixtures

# Start with mocks (does not touch the real /Applications)
SHELF_CONFIG=$PWD/dev-fixtures/config.json \
SHELF_MAC_APPS_DIR=$PWD/dev-fixtures/fake-install \
PATH="$HOME/.cargo/bin:$PATH" RUSTC="$HOME/.cargo/bin/rustc" \
bun run dev:launcher
```

The development fixtures assume mac paths and a `.app` layout. To use them on Windows, set `manifestUrl` in the config to the `file:///C:/...` form,
build the fake installs as `<name>\resources\app.asar` instead of `.app`, and point `SHELF_WIN_DIRS` at their parent folder. electron-builder uses the package name
(`name` in `package.json`) as the install folder name on Windows, so it can differ from `appName` (the display name). In that case,
set `winInstallDirName` in the config (the generator fills in the project's `package.json` `name` automatically, so there is no input field for it).

After editing `ui/`, run `cargo build` again (the build embeds `frontendDist`, so if you only edit the JS and restart the app, the old code still runs).

The display-language dictionaries are in `app/ui/i18n/` (screens) and `core/src/i18n.rs` (messages made by Rust). `bun run test:i18n` checks the keys and placeholders of the screen dictionaries. For how to add a language, see "Multilingual support" in `CLAUDE.md`.

## Building and distributing the generator

For how users obtain and use it, see `docs/manual.md`.

```sh
bun run build:generator   # builds the distributables into dist-local/ (mac: dmg, Windows: setup.exe)
```

The launcher itself (the stub) is built into `target/stubs/` at build time and bundled with the generator (`build:stubs`).
The Windows stub cannot be cross-compiled, so when you build by hand on a mac, put the `shelf.exe` built on Windows
(`bun run build:launcher`) in `gen/prebuilt/x86_64-pc-windows-msvc/`. Without it, the build has no Windows version.

The distributables are built with GitHub Actions. Versions are managed by release-please.

1. When you push `feat` or `fix` commits to `main`, a release PR that bumps the version is created (and updated by later pushes).
2. When you want to release, approve that PR in review. If the owner approves, it is merged automatically.
3. Windows and mac are built (about 15–20 minutes), and a Release with the dmg and setup.exe is published.

If a build fails, the Release stays as a draft. If the cause was temporary, use "Re-run failed jobs" on that run.
"Run workflow" of "release" in Actions only places files in a draft (for trying a build).

As preparation, install a GitHub App in the repository, and register the Actions variable `RELEASE_APP_CLIENT_ID` and the secret `RELEASE_APP_PRIVATE_KEY`.

## The generator (for developers)

```sh
bun run dev:generator
```

`dev:generator` rebuilds the bundled stub and then starts (so changes in `app/` are reflected).
The signing key is `~/.shelf-gen/signing-key.json` (outside the repository).
