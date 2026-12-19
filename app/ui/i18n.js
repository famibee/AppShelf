'use strict';

// 画面の多言語化の仕組み。辞書は i18n/<言語>.js（window.I18N_DICTS に登録される）。
// 言語の決め方: 利用者が選んだ言語（localStorage の `launcherLanguage`）があればそれ、
// 「OS の言語に従う」（既定）なら navigator.languages の先頭から、対応する言語。どれも対応外なら英語。
// OS の言語は、表示言語を決めるためだけに読む。外へは送らない（Rust 側のメッセージを同じ言語にするため、
// 決めた言語のコードだけを、このランチャー自身の `set_language` へ渡す）。
// 訳がないキーは、英語、日本語の順に落とす。Rust 側（core/src/i18n.rs）と、言語のコード・選び方をそろえる。

const I18N_LANGS = [
	{ code: 'ja', name: '日本語' },
	{ code: 'en', name: 'English' },
	{ code: 'es', name: 'Español' },
	{ code: 'zh-Hans', name: '简体中文' },
	{ code: 'zh-Hant', name: '繁體中文' },
	{ code: 'ar', name: 'العربية', rtl: true },
	{ code: 'hi', name: 'हिन्दी' },
	{ code: 'ko', name: '한국어' },
	{ code: 'fr', name: 'Français' },
	{ code: 'pt-BR', name: 'Português (Brasil)' },
];

const i18n = (() => {
	const STORAGE_KEY = 'launcherLanguage';
	const dicts = window.I18N_DICTS || {};
	let choice = 'auto';
	let lang = 'en';
	const listeners = [];

	// OS の言語タグ（ja-JP・zh_TW・pt-PT など）から、対応する言語のコードを返す。対応外は null
	function fromTag(tag) {
		const t = String(tag).trim().replace(/_/g, '-').toLowerCase().split(/[.@]/)[0];
		const parts = t.split('-');
		switch (parts[0]) {
			case 'ja': case 'en': case 'es': case 'ar': case 'hi': case 'ko': case 'fr': return parts[0];
			case 'pt': return 'pt-BR';
			case 'zh': return parts.slice(1).some((p) => ['tw', 'hk', 'mo', 'hant'].includes(p)) ? 'zh-Hant' : 'zh-Hans';
			default: return null;
		}
	}

	function detect(tags) {
		for (const tag of tags) {
			const code = fromTag(tag);
			if (code) return code;
		}
		return 'en';
	}

	function t(key, params) {
		let s = (dicts[lang] && dicts[lang][key]) ?? (dicts.en && dicts.en[key]) ?? (dicts.ja && dicts.ja[key]) ?? key;
		// 1 回の走査で置き換える（値に `{名前}` があっても、あとで書き換えられないように）
		if (params) s = s.replace(/\{(\w+)\}/g, (m, k) => (Object.prototype.hasOwnProperty.call(params, k) ? String(params[k]) : m));
		return s;
	}

	// data-i18n="キー" の要素の文字を、いまの言語にする
	function translateTree(root) {
		for (const node of root.querySelectorAll('[data-i18n]')) node.textContent = t(node.dataset.i18n);
	}

	function apply() {
		const info = I18N_LANGS.find((l) => l.code === lang);
		document.documentElement.lang = lang;
		document.documentElement.dir = info && info.rtl ? 'rtl' : 'ltr';
		translateTree(document);
	}

	// Rust 側のメッセージも同じ言語にする。失敗しても表示には影響しない
	function tellRust() {
		const inv = window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke;
		if (inv) inv('set_language', { lang }).catch((e) => console.warn('set_language failed', e));
	}

	function resolve() {
		lang = choice === 'auto' ? detect(navigator.languages || [navigator.language || 'en']) : choice;
	}

	function init() {
		let saved = null;
		try { saved = localStorage.getItem(STORAGE_KEY); } catch (e) { /* 保存できない環境では、毎回「OS の言語に従う」 */ }
		choice = saved && I18N_LANGS.some((l) => l.code === saved) ? saved : 'auto';
		resolve();
		apply();
		tellRust();
	}

	function setChoice(next) {
		choice = next === 'auto' || I18N_LANGS.some((l) => l.code === next) ? next : 'auto';
		try {
			if (choice === 'auto') localStorage.removeItem(STORAGE_KEY); else localStorage.setItem(STORAGE_KEY, choice);
		} catch (e) { /* 保存できなくても、この起動の間は有効 */ }
		resolve();
		apply();
		tellRust();
		for (const fn of listeners) fn(lang);
	}

	return {
		t, init, setChoice, translateTree, fromTag, detect,
		onChange: (fn) => listeners.push(fn),
		get lang() { return lang; },
		get choice() { return choice; },
	};
})();
const t = i18n.t;
