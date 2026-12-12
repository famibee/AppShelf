# AppShelf

SKYNovel/BlueSNovel製ゲーム（同一サークルの複数作品）をまとめて管理するランチャー。
プレイヤーはマニュアルなしで使える想定。Lockstep（複数機器での同時動作テスト治具）とは
別アプリ。使い方は `docs/player-manual.md`（プレイヤー向け）と `docs/manual.md`（制作者向け）、未完了事項は `TODO.md`、開発時の留意事項は `CLAUDE.md` を参照。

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
npm install
# core のテスト（rustupのRust版を明示する。Homebrew版がPATHで勝つため）
PATH="$HOME/.cargo/bin:$PATH" RUSTC="$HOME/.cargo/bin/rustc" RUSTDOC="$HOME/.cargo/bin/rustdoc" cargo test -p shelf_core

# 開発用フィクスチャの生成（設定・マニフェスト・署名・偽インストール一式を dev-fixtures/ に作る）
PATH="$HOME/.cargo/bin:$PATH" RUSTC="$HOME/.cargo/bin/rustc" cargo run -p shelf_core --bin gen_dev_fixtures

# モックで起動（実機の/Applicationsを汚さない）
SHELF_CONFIG=$PWD/dev-fixtures/config.json \
SHELF_MAC_APPS_DIR=$PWD/dev-fixtures/fake-install \
PATH="$HOME/.cargo/bin:$PATH" RUSTC="$HOME/.cargo/bin/rustc" \
npm run dev:launcher
```

開発用フィクスチャは mac のパス・`.app` 構成が前提。Win で使うには、config の `manifestUrl` を
`file:///C:/...` 形式にし、`.app` ではなく `<名前>\resources\app.asar` の構成で偽インストールを作り、
`SHELF_WIN_DIRS` でその親フォルダを指す。Win の実インストール先は electron-builder がパッケージ名
（`package.json` の `name`）をフォルダ名に使うため、`appName`（表示名）と違うことがある。その場合は
config の `winInstallDirName` を設定する（生成ツールはプロジェクトの `package.json` の `name` を自動で入れるので、入力欄は無い）。

`ui/` を直したら `cargo build` をやり直す（`frontendDist` を埋め込む構成のため、JS だけ
直してアプリを再起動しても古いコードのまま）。

## ランチャーを作る手順

1. Win機で `npm run build:launcher` し、できた `shelf.exe`（`dist-local/`）を Mac の
   `gen/prebuilt/x86_64-pc-windows-msvc/` に置く（初回・ランチャー本体を変えたときだけ）
2. Mac で `npm run dev:generator` を起動
3. 設定タブ（サークル情報・署名鍵・R2・生成設定）と作品管理タブ（作品）を入力して「ランチャーを生成」。出力先は常にダウンロードフォルダ
4. 生成後、マニフェストを R2 に公開
5. できた dmg と exe を配る（GitHub Releases で配る方針。手順は未整備。`TODO.md` 参照）

生成ツールはこのリポジトリが手元にあるMacでしか動かない（生成のたびに `app/` のmacスタブを
ビルドし直す）ので、dmg 化して配布するものではない。`build:generator` は不要。
`build:launcher` はスタブ単体の動作確認用で、成果物は `dist-local/`（gitignore済み）に出る。
Winインストーラー（NSIS exe）から `setting.sn` を抽出して購入者チェックに使うには、生成するMacに
7-Zip（`brew install sevenzip`）が要る。無いと本体チェックサムによる代替になり、生成ツールの作品カードに警告が出る。

## 生成ツール（開発者向け）

```sh
npm run dev:generator
```

使い方は `docs/manual.md`「ランチャーに自分のゲームを登録する」参照。署名鍵は
`~/.shelf-gen/signing-key.json`（リポジトリ外）、Win向けstubは
`gen/prebuilt/x86_64-pc-windows-msvc/shelf.exe`（.gitignore済み、Windows実機でビルドして
macへコピーして配置）。
