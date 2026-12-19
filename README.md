# AppShelf

SKYNovel/BlueSNovel製ゲーム（同一サークルの複数作品）をまとめて管理するランチャー。
プレイヤーはマニュアルなしで使える想定。Lockstep（複数機器での同時動作テスト治具）とは
別アプリ。使い方は `docs/player-manual.md`（プレイヤー向け）と `docs/manual.md`（制作者向け）、未完了事項は `TODO.md`、開発時の留意事項は `CLAUDE.md` を参照。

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
2. **「例外を追加する」**を押し、生成ツールのインストール先フォルダと、ランチャー（exe）のあるフォルダを選んで追加する。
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
