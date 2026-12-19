// 画面の辞書（app/ui/i18n/*.js）の整合を調べる。日本語（基準）に対して、全言語で
// (1) キーの過不足がない、(2) {引数} の名前がそろっている、(3) 空の訳がない、(4) i18n.js の言語の一覧と一致する、(5) 全キーに使われる場面の説明（_context.json）がある。
// 使い方: bun run test:i18n（終了コードが 0 以外なら不整合）
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';

const dir = fileURLToPath(new URL('../app/ui/i18n/', import.meta.url));
const win = { I18N_DICTS: {} };
for (const f of readdirSync(dir).filter((n) => n.endsWith('.js'))) {
	vm.runInNewContext(readFileSync(join(dir, f), 'utf8'), { window: win });
}
const dicts = win.I18N_DICTS;
const base = dicts.ja;
const args = (s) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort().join(',');
let errors = 0;
const fail = (m) => { errors++; console.error('✗ ' + m); };

const listed = [...readFileSync(new URL('../app/ui/i18n.js', import.meta.url), 'utf8').matchAll(/\{ code: '([^']+)'/g)].map((m) => m[1]).sort();
if (listed.join() !== Object.keys(dicts).sort().join()) fail(`i18n.js の言語（${listed}）と、辞書のファイル（${Object.keys(dicts).sort()}）が違う`);

for (const [code, d] of Object.entries(dicts)) {
	for (const k of Object.keys(base)) {
		if (!(k in d)) fail(`${code}: キー ${k} がない`);
		else if (!String(d[k]).trim()) fail(`${code}: ${k} が空`);
		else if (args(d[k]) !== args(base[k])) fail(`${code}: ${k} の引数が違う（基準 {${args(base[k])}}、実際 {${args(d[k])}}）`);
	}
	for (const k of Object.keys(d)) if (!(k in base)) fail(`${code}: 余分なキー ${k}`);
}
// (5) 全キーに「使われる場面」の説明がある（_context.json。対訳表と、訳す人の手がかりになる）
const context = JSON.parse(readFileSync(join(dir, '_context.json'), 'utf8')).screen || {};
for (const k of Object.keys(base)) if (!String(context[k] || '').trim()) fail(`_context.json に ${k} の説明がない`);
for (const k of Object.keys(context)) if (!(k in base)) fail(`_context.json に余分なキー ${k}`);
console.log(`${Object.keys(dicts).length} 言語、${Object.keys(base).length} キーを調べた。不整合 ${errors} 件`);
process.exit(errors ? 1 : 0);
