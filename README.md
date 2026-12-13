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
2. 出したいときに、その PR をマージする。
3. Windows と mac でビルドして（約40分）、dmg と setup.exe を置いた Release が公開される。

ビルドが失敗すると Release は下書きのまま残る。原因が一時的なら、その実行の「Re-run failed jobs」でやり直す。
Actions の「release」の「Run workflow」は、下書きに置くだけ（ビルドの試し用）。

準備として、GitHub App をリポジトリに入れ、Actions の変数 `RELEASE_APP_CLIENT_ID` と secret `RELEASE_APP_PRIVATE_KEY` を登録する。

## 生成ツール（開発者向け）

```sh
bun run dev:generator
```

`dev:generator` は、同梱する本体を作り直してから起動する（`app/` を直した内容が反映される）。
署名鍵は `~/.shelf-gen/signing-key.json`（リポジトリ外）。
