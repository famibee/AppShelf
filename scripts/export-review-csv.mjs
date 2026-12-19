// 母語話者に確認してもらうための対訳表（CSV）を、言語ごとに docs/translation-review/<言語>.csv へ書き出す。
// 画面の辞書（app/ui/i18n/*.js）と、Rust 側のメッセージ（core/src/i18n.rs）の両方を、1 つの表にまとめる。
// 使い方: bun run review:csv（辞書を直したら、もう一度実行して表を作り直す）
// 列: 種別 / キー / 使われる場面 / 日本語（原文）/ English（参考）/ 現在の訳 / 修正案（空欄）/ コメント（空欄）
// 修正案は、直したい行だけ書いてもらう。{n}・{0} のような波括弧の部分は、値が入る場所なので、消さずにそのまま残す。
import { readFileSync, readdirSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';

const root = fileURLToPath(new URL('../', import.meta.url));
const outDir = join(root, 'docs', 'translation-review');
const LANGS = ['ja', 'en', 'es', 'zh-Hans', 'zh-Hant', 'ar', 'hi', 'ko', 'fr', 'pt-BR'];
const LANG_NAMES = { 'ja': '日本語', 'en': 'English', 'es': 'Español', 'zh-Hans': '简体中文', 'zh-Hant': '繁體中文', 'ar': 'العربية', 'hi': 'हिन्दी', 'ko': '한국어', 'fr': 'Français', 'pt-BR': 'Português (Brasil)' };

// 画面の辞書
const dir = join(root, 'app', 'ui', 'i18n');
const win = { I18N_DICTS: {} };
for (const f of readdirSync(dir).filter((n) => n.endsWith('.js'))) vm.runInNewContext(readFileSync(join(dir, f), 'utf8'), { window: win });
const dicts = win.I18N_DICTS;

// 使われる場面は、キーごとの説明（app/ui/i18n/_context.json）から引く。無いキーは、接頭辞からの大まかな説明にする
const context = JSON.parse(readFileSync(join(dir, '_context.json'), 'utf8'));
const SCENES = {
	title: 'ウィンドウのタイトル・ダイアログのタイトル',
	btn: 'ボタン',
	section: '一覧の見出し',
	empty: '一覧が空のときの表示',
	lang: '言語の選択',
	status: '作品カードの状態表示（短いラベル）',
	note: '作品カードの補足',
	act: 'ボタン（作品ごと・全体の操作）',
	prog: '取得・インストールの進み具合の表示',
	ver: '版（バージョン）の表記',
	msg: 'ダイアログのメッセージ（操作の結果・失敗の知らせ）',
	footer: '画面下部のリンク・表記',
};
const sceneOf = (key) => context.screen[key] || SCENES[key.split('.')[0]] || '画面の文字';

// Rust 側のメッセージ（core/src/i18n.rs の table）。Rust のコードを書き換えずに、文字列の表だけを読む
const rs = readFileSync(join(root, 'core', 'src', 'i18n.rs'), 'utf8');
const tableSrc = rs.slice(rs.indexOf('fn table('));
function parseRustTable(src) {
	const out = new Map();
	const head = /^\t\t(\w+) => \[/gm;
	let m;
	while ((m = head.exec(src))) {
		let i = head.lastIndex, depth = 1;
		const items = [];
		while (depth > 0 && i < src.length) {
			const c = src[i];
			if (c === '"') {
				let s = '';
				i++;
				while (src[i] !== '"') {
					if (src[i] === '\\') { i++; s += src[i] === 'n' ? '\n' : src[i] === 't' ? '\t' : src[i]; }
					else s += src[i];
					i++;
				}
				items.push(s);
			}
			else if (c === '[') depth++;
			else if (c === ']') depth--;
			i++;
		}
		out.set(m[1], items);
		head.lastIndex = i;
	}
	return out;
}
const rust = parseRustTable(tableSrc);
for (const [k, v] of rust) if (!context.message[k]) throw new Error(`_context.json の message に ${k} の説明がない`);
for (const [k, v] of rust) if (v.length !== LANGS.length) throw new Error(`Rust の ${k} の訳の数が ${v.length}（${LANGS.length} 個のはず）`);

const esc = (s) => `"${String(s ?? '').replace(/"/g, '""')}"`;
const header = ['種別', 'キー', '使われる場面', '日本語（原文）', 'English（参考）', `現在の訳`, '修正案（直す行だけ）', 'コメント'];

mkdirSync(outDir, { recursive: true });
let files = 0;
LANGS.forEach((code, idx) => {
	if (code === 'ja') return;
	const rows = [];
	for (const key of Object.keys(dicts.ja)) rows.push(['画面', key, sceneOf(key), dicts.ja[key], dicts.en[key], dicts[code][key], '', '']);
	for (const [name, items] of rust) rows.push(['メッセージ', name, context.message[name] || 'Rust が作る失敗・案内の文（{0}・{1} は値が入る場所）', items[0], items[1], items[idx] || '（訳なし。英語を表示）', '', '']);
	const head = [header.map((h, i) => (i === 5 ? `現在の訳（${LANG_NAMES[code]}）` : h))];
	const csv = '\uFEFF' + [...head, ...rows].map((r) => r.map(esc).join(',')).join('\r\n') + '\r\n';
	writeFileSync(join(outDir, `${code}.csv`), csv);
	files++;
});
console.log(`${files} 言語の対訳表を ${outDir} に書いた（画面 ${Object.keys(dicts.ja).length} 件、メッセージ ${rust.size} 件）`);
