# Changelog

## [1.0.1](https://github.com/famibee/AppShelf/compare/1.0.0...1.0.1) (2026-12-20)


### Bug Fixes

* **gen:** 旧版（AIR）の追加で落ちる不具合を直し、旧版の確認を mac・Win の実機で検証して「開発中」を外す ([4d09d69](https://github.com/famibee/AppShelf/commit/4d09d69650e23ef63e79232b01ca440f3ff55f38))

## [1.0.0](https://github.com/famibee/AppShelf/compare/0.4.2...1.0.0) (2026-12-19)


### Features

* **app:** ランチャーの版を、タイトルバーと見出しの横に表示する ([356c277](https://github.com/famibee/AppShelf/commit/356c2771ec2a8f2339540b6599ceecaddb3b1251))
* **core:** 旧版（Adobe AIR 製）の購入確認と新版の入手案内を追加（開発中・動作確認前） ([59a94a6](https://github.com/famibee/AppShelf/commit/59a94a61ce5e3700b1f2d3b777b893059f8c8de4))
* **gen:** Windows の設定を exe の外へ別置きし、zip で配布 ([8b9e2ee](https://github.com/famibee/AppShelf/commit/8b9e2ee6cfec9b9d7ee8cffa517f29cf32f7abd4))
* **gen:** インストーラーの登録を1つの一覧にまとめ、行ごとに削除できるようにする ([5155b03](https://github.com/famibee/AppShelf/commit/5155b03b92ef5bf0efe1976f7ad07b4c605ce19c))
* **gen:** インストーラーの登録を1つの一覧にまとめ、行ごとに削除できるようにする ([a35800b](https://github.com/famibee/AppShelf/commit/a35800b974c83c442f3194cf0f3d592d2e07992e))
* **gen:** インストーラーの登録を1つの一覧にまとめ、行ごとに削除できるようにする ([e021c5d](https://github.com/famibee/AppShelf/commit/e021c5de0b8c52dfcf6739ad9e2442e0be4db6a7))
* **gen:** 作品一覧を追加し、ドラッグで表示順を変えられるようにする ([2e80578](https://github.com/famibee/AppShelf/commit/2e80578f52d1b8be1f498c847e7cfa9cd479a7ce))
* **gen:** 生成ツールを単体で配布できるようにし、Windowsにも対応する ([45432d3](https://github.com/famibee/AppShelf/commit/45432d352e73ac70b4627dd4e69c8ed1e534835d))
* **gen:** 生成ツール自身の新しい版を通知する ([80956d9](https://github.com/famibee/AppShelf/commit/80956d9598a83d50bfc46cc792b4b4b503964d9b))
* **i18n:** ランチャーの画面とメッセージを10言語に対応 ([9abe221](https://github.com/famibee/AppShelf/commit/9abe22177a7870e76e96b41ddf5dd0ae2d9f7fda))
* **launcher:** GitHub のリリースを見てランチャー自身を自動更新する ([ec917a3](https://github.com/famibee/AppShelf/commit/ec917a3e7432f132286e2c1f209af67920348d5d))
* **launcher:** ランチャーの画面・メッセージ・マニュアルを 10 言語に対応 ([18e5783](https://github.com/famibee/AppShelf/commit/18e578377b7e9f3496a6e73c3a9a143bffb89623))
* ゲームランチャーとその生成ツール ([ab89107](https://github.com/famibee/AppShelf/commit/ab89107957284021f36d4a2139110665b7bdbee6))
* 自動更新パッチを使わない意思表示と、当時のインストーラー確認の表示を改善 ([50f5df6](https://github.com/famibee/AppShelf/commit/50f5df6783bec79552f7ea9c5438f049253e7a45))


### Bug Fixes

* **build:** ~/.cargo/bin が無い mac では PATH の rustc を使う ([8c2e0e6](https://github.com/famibee/AppShelf/commit/8c2e0e642197aad6d49c3c094877aa040fc321a8))
* **build:** GitHub ActionsのWindowsビルドを直す ([34352a0](https://github.com/famibee/AppShelf/commit/34352a064bd61d60873afedb8d22720f5882ccca))
* **build:** アップロードする本体のパスを直し、手順を bun に揃える ([a26df20](https://github.com/famibee/AppShelf/commit/a26df203f8f0d68805f7fcc8be3ef34117d74ec0))
* **ci:** キャッシュの効果を測るため、ワークフローの説明を直す（動作は変えない） ([aa2950e](https://github.com/famibee/AppShelf/commit/aa2950e88c5678558f6ad7425dc709539d4fbb86))
* **core:** 旧版（AIR 製）の確認を、マニフェストが取れないときも表示し、レビュー指摘を反映（開発中） ([33a1788](https://github.com/famibee/AppShelf/commit/33a1788c075d5819082a6d0fd620d73e7d039717))
* **core:** 旧版（AIR 製）の確認を、マニフェストが取れないときも表示し、レビュー指摘を反映（開発中） ([12c6f4f](https://github.com/famibee/AppShelf/commit/12c6f4fb019eb4b65794dfab60ef1371f8e95034))
* **gen:** 「ランチャーの版」の入力欄を、生成ボタンの近くへ移す ([3ccbd82](https://github.com/famibee/AppShelf/commit/3ccbd823c79de418209cbbc95d0d9e4dc7d19e93))
* **gen:** 7z のエラー文の文字化けと、前回の公開結果が生成後も残る表示を直す ([ca2318d](https://github.com/famibee/AppShelf/commit/ca2318d1372a3cb92f3eee79fb2b1c954b0338f8))
* **gen:** R2通信をcurl --aws-sigv4に置き換え、Windowsでは7.75以降のcurl.exeが要る ([1285f6f](https://github.com/famibee/AppShelf/commit/1285f6fa2c511837b7ec4427530c212cf61b50df))
* **gen:** ドラッグ＆ドロップが効かないのを直し、ドロップで作品を追加できるようにする ([cb72b10](https://github.com/famibee/AppShelf/commit/cb72b108181a5181dc8e71e264fd3885bb6ac304))
* **gen:** 出力ファイル名をASCIIに限定しGitHubリリースでの変名による食い違いを防ぐ ([efab617](https://github.com/famibee/AppShelf/commit/efab617c31746ea5f646409118d7bdd634790ffe))
* **gen:** 同梱するランチャー本体の置き場を target/stubs にする ([7bdb806](https://github.com/famibee/AppShelf/commit/7bdb80651977dad09261db743b76605575467149))
* **gen:** 生成ログを、リリースに添付するファイルの番号つき一覧にする ([9910bee](https://github.com/famibee/AppShelf/commit/9910bee35f4353498fc21492d3f13b95cbd45181))
* **i18n:** 取得が始まったら順番待ちの印を外し、古い WebView でも動くよう hasOwn をやめる ([c623eec](https://github.com/famibee/AppShelf/commit/c623eecd40011059f720143d6ade8950ba14a5a3))
* **i18n:** 引数の置き換えを1回の走査にし、順番待ちの判定とエラー文の上書きを直す ([0826d9a](https://github.com/famibee/AppShelf/commit/0826d9a0b25cf404c6a2e1794edceee305a0e775))
* **launcher:** 取得したインストーラーを開けなかったときに「開きました」と表示しない ([13a210a](https://github.com/famibee/AppShelf/commit/13a210ac1629389812227e8d1451e566e6ecf6ef))
* **launcher:** 次に何もできなくなる行き止まりと、更新まわりの不具合を直す ([c4ff6ae](https://github.com/famibee/AppShelf/commit/c4ff6aeffc824326d5463b5dd5df84133b511ad0))
* **release:** 0.1.1 に戻ってしまった版を 0.4.2 に戻し、次のリリースを 1.0.0 にする ([c80c491](https://github.com/famibee/AppShelf/commit/c80c491368b93ae29d0a35a8e24e142925588009))
* 濁点を含む作品のWindowsでの起動と、版の表示を修正 ([d372999](https://github.com/famibee/AppShelf/commit/d372999ea15daaa895ee7f3ebef23bb4a32d2d65))


### Performance Improvements

* **ci:** リリースのビルドで、Rust の依存のビルドを使い回す ([1fd667b](https://github.com/famibee/AppShelf/commit/1fd667bbf7fe1035f81f65df0b0d9c33c23f1988))
* **gen:** 公開前のハッシュ確認を並列にし、開発ビルドでも SHA-256 を最適化する ([d350f0f](https://github.com/famibee/AppShelf/commit/d350f0f06eb8a6e8b5ef0f31ce3699235b1e87e7))


### Miscellaneous Chores

* release 0.1.1 ([52d15e4](https://github.com/famibee/AppShelf/commit/52d15e4919d662960476ef1d4e893cc6fdbb458e))

## [0.4.2](https://github.com/famibee/AppShelf/compare/0.4.1...0.4.2) (2026-12-19)


### Bug Fixes

* **ci:** キャッシュの効果を測るため、ワークフローの説明を直す（動作は変えない） ([aa2950e](https://github.com/famibee/AppShelf/commit/aa2950e88c5678558f6ad7425dc709539d4fbb86))

## [0.4.1](https://github.com/famibee/AppShelf/compare/0.4.0...0.4.1) (2026-12-19)


### Performance Improvements

* **ci:** リリースのビルドで、Rust の依存のビルドを使い回す ([1fd667b](https://github.com/famibee/AppShelf/commit/1fd667bbf7fe1035f81f65df0b0d9c33c23f1988))

## [0.4.0](https://github.com/famibee/AppShelf/compare/0.3.0...0.4.0) (2026-12-19)


### Features

* **app:** ランチャーの版を、タイトルバーと見出しの横に表示する ([356c277](https://github.com/famibee/AppShelf/commit/356c2771ec2a8f2339540b6599ceecaddb3b1251))
* **core:** 旧版（Adobe AIR 製）の購入確認と新版の入手案内を追加（開発中・動作確認前） ([59a94a6](https://github.com/famibee/AppShelf/commit/59a94a61ce5e3700b1f2d3b777b893059f8c8de4))
* **gen:** Windows の設定を exe の外へ別置きし、zip で配布 ([8b9e2ee](https://github.com/famibee/AppShelf/commit/8b9e2ee6cfec9b9d7ee8cffa517f29cf32f7abd4))
* **i18n:** ランチャーの画面とメッセージを10言語に対応 ([9abe221](https://github.com/famibee/AppShelf/commit/9abe22177a7870e76e96b41ddf5dd0ae2d9f7fda))
* **launcher:** ランチャーの画面・メッセージ・マニュアルを 10 言語に対応 ([18e5783](https://github.com/famibee/AppShelf/commit/18e578377b7e9f3496a6e73c3a9a143bffb89623))


### Bug Fixes

* **core:** 旧版（AIR 製）の確認を、マニフェストが取れないときも表示し、レビュー指摘を反映（開発中） ([33a1788](https://github.com/famibee/AppShelf/commit/33a1788c075d5819082a6d0fd620d73e7d039717))
* **core:** 旧版（AIR 製）の確認を、マニフェストが取れないときも表示し、レビュー指摘を反映（開発中） ([12c6f4f](https://github.com/famibee/AppShelf/commit/12c6f4fb019eb4b65794dfab60ef1371f8e95034))
* **gen:** 「ランチャーの版」の入力欄を、生成ボタンの近くへ移す ([3ccbd82](https://github.com/famibee/AppShelf/commit/3ccbd823c79de418209cbbc95d0d9e4dc7d19e93))
* **gen:** 生成ログを、リリースに添付するファイルの番号つき一覧にする ([9910bee](https://github.com/famibee/AppShelf/commit/9910bee35f4353498fc21492d3f13b95cbd45181))
* **i18n:** 取得が始まったら順番待ちの印を外し、古い WebView でも動くよう hasOwn をやめる ([c623eec](https://github.com/famibee/AppShelf/commit/c623eecd40011059f720143d6ade8950ba14a5a3))
* **i18n:** 引数の置き換えを1回の走査にし、順番待ちの判定とエラー文の上書きを直す ([0826d9a](https://github.com/famibee/AppShelf/commit/0826d9a0b25cf404c6a2e1794edceee305a0e775))


### Performance Improvements

* **gen:** 公開前のハッシュ確認を並列にし、開発ビルドでも SHA-256 を最適化する ([d350f0f](https://github.com/famibee/AppShelf/commit/d350f0f06eb8a6e8b5ef0f31ce3699235b1e87e7))

## [0.3.0](https://github.com/famibee/AppShelf/compare/0.2.4...0.3.0) (2026-12-18)


### Features

* 自動更新パッチを使わない意思表示と、当時のインストーラー確認の表示を改善 ([50f5df6](https://github.com/famibee/AppShelf/commit/50f5df6783bec79552f7ea9c5438f049253e7a45))

## [0.2.4](https://github.com/famibee/AppShelf/compare/0.2.3...0.2.4) (2026-12-17)


### Bug Fixes

* 濁点を含む作品のWindowsでの起動と、版の表示を修正 ([d372999](https://github.com/famibee/AppShelf/commit/d372999ea15daaa895ee7f3ebef23bb4a32d2d65))

## [0.2.3](https://github.com/famibee/AppShelf/compare/0.2.2...0.2.3) (2026-12-16)


### Bug Fixes

* **launcher:** 取得したインストーラーを開けなかったときに「開きました」と表示しない ([13a210a](https://github.com/famibee/AppShelf/commit/13a210ac1629389812227e8d1451e566e6ecf6ef))

## [0.2.2](https://github.com/famibee/AppShelf/compare/0.2.1...0.2.2) (2026-12-15)


### Bug Fixes

* **gen:** R2通信をcurl --aws-sigv4に置き換え、Windowsでは7.75以降のcurl.exeが要る ([1285f6f](https://github.com/famibee/AppShelf/commit/1285f6fa2c511837b7ec4427530c212cf61b50df))

## [0.2.1](https://github.com/famibee/AppShelf/compare/0.2.0...0.2.1) (2026-12-15)


### Bug Fixes

* **gen:** 出力ファイル名をASCIIに限定しGitHubリリースでの変名による食い違いを防ぐ ([efab617](https://github.com/famibee/AppShelf/commit/efab617c31746ea5f646409118d7bdd634790ffe))

## [0.2.0](https://github.com/famibee/AppShelf/compare/0.1.3...0.2.0) (2026-12-15)


### Features

* **gen:** 生成ツール自身の新しい版を通知する ([80956d9](https://github.com/famibee/AppShelf/commit/80956d9598a83d50bfc46cc792b4b4b503964d9b))
* **launcher:** GitHub のリリースを見てランチャー自身を自動更新する ([ec917a3](https://github.com/famibee/AppShelf/commit/ec917a3e7432f132286e2c1f209af67920348d5d))

## [0.1.3](https://github.com/famibee/AppShelf/compare/0.1.2...0.1.3) (2026-12-14)


### Bug Fixes

* **launcher:** 次に何もできなくなる行き止まりと、更新まわりの不具合を直す ([c4ff6ae](https://github.com/famibee/AppShelf/commit/c4ff6aeffc824326d5463b5dd5df84133b511ad0))

## [0.1.2](https://github.com/famibee/AppShelf/compare/0.1.1...0.1.2) (2026-12-13)


### Bug Fixes

* **gen:** ドラッグ＆ドロップが効かないのを直し、ドロップで作品を追加できるようにする ([cb72b10](https://github.com/famibee/AppShelf/commit/cb72b108181a5181dc8e71e264fd3885bb6ac304))

## [0.1.1](https://github.com/famibee/AppShelf/compare/0.1.0...0.1.1) (2026-12-13)


### Miscellaneous Chores

* release 0.1.1 ([52d15e4](https://github.com/famibee/AppShelf/commit/52d15e4919d662960476ef1d4e893cc6fdbb458e))
