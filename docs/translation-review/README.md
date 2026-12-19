# 訳の確認用の対訳表 / Translation review sheets

ランチャーの画面とメッセージの訳（AI の下書き）を、母語の方に確認してもらうための表です。誤りに気づいたら、**修正案を issue か Pull Request で教えてください**。
These sheets list the launcher's translations (AI drafts). If you notice a mistake, please send a correction by issue or pull request.

- 言語ごとに 1 ファイル（`<言語>.csv`）。列は 種別・キー・使われる場面・日本語（原文）・English（参考）・現在の訳・修正案・コメント。
  Columns: type, key, where it is used, Japanese (original), English (reference), current translation, suggested fix, comment.
- 直したい行の「修正案」だけを書いてください。`{n}`・`{0}` のような波括弧の部分は値が入る場所なので、そのまま残してください。
  Fill in "suggested fix" only for rows you want to change. Keep the `{n}` / `{0}` parts as they are: values are inserted there.
- 「訳なし。英語を表示」の行は、その言語の訳がまだ無く、英語で表示されます。訳があれば、修正案の欄に書いてください。
  Rows marked "no translation" are shown in English for now; please add a translation if you can.
- 反映の仕方: 画面の辞書は `app/ui/i18n/<言語>.js`、メッセージは `core/src/i18n.rs`。表は `bun run review:csv` で作り直します（手で直さないでください）。
- プレイヤー向けマニュアル（`docs/player-manual.<言語>.md`）の訳の誤りも、同じ方法で教えてください。
