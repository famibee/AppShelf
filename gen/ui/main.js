'use strict';

const {invoke} = window.__TAURI__.core;

// WebView(macOSのWKWebView)ではwindow.alert/confirmが何も表示されず、confirmは常にfalseになる
// （wryが実装していない）。Tauriのダイアログプラグインで代替する。無ければ標準のalert/confirmに戻す
function notify(message) {
	const dlg = window.__TAURI__ && window.__TAURI__.dialog;
	if (dlg && dlg.message) return dlg.message(String(message), {title: 'ランチャー生成ツール'});
	window.alert(message);
	return Promise.resolve();
}

async function askYesNo(message) {
	const dlg = window.__TAURI__ && window.__TAURI__.dialog;
	if (dlg && dlg.ask) return dlg.ask(String(message), {title: 'ランチャー生成ツール', kind: 'warning'});
	return window.confirm(message);
}
const $ = (id) => document.getElementById(id);

// --- タブ切り替え ---
function showTab(name) {
	document.querySelectorAll('.tab').forEach((b) => b.classList.toggle('active', b.dataset.tab === name));
	document.querySelectorAll('.panel').forEach((p) => p.classList.toggle('active', p.id === `panel-${name}`));
}
document.querySelectorAll('.tab').forEach((btn) => {
	btn.addEventListener('click', () => showTab(btn.dataset.tab));
});

// --- 状態 ---
let circle = {name: '', siteUrl: '', supportUrl: '', email: ''};
let genSettings = {launcherName: '', manifestUrl: '', manualUrl: '', launcherRepoUrl: '', launcherVersion: '', outputDir: '', volumeName: '', launcherIconPath: ''};
let apps = [];	// 各要素は下のappCardNodes.get(id)のDOMノードと対になる
let appCounter = 0;
const appCardNodes = new Map();	// id -> DOMノード
let cancelSeq = 0;	// 公開取り消しの通し番号。lastGenerateResult.cancelSeq以下の取り消しだけが、その生成物のマニフェストに反映済み
let generating = false;
let genDirty = false;
let publishing = false;
let r2Ready = false;
let lastGenerateResult = null;	// generate_launchersの戻り値（マニフェスト公開ボタンが使う）

let saveTimer = null;
function scheduleSaveState() {
	genDirty = true;	// 生成の入力が変わったかもしれない（指紋の比べ直しが要る）
	clearTimeout(saveTimer);
	saveTimer = setTimeout(() => {
		invoke('save_gen_state', {state: {circle, genSettings, apps, lastGenerate: lastGenerateResult}}).catch((e) => console.warn('save_gen_state failed', e));
	}, 300);
}

function newApp() {
	appCounter += 1;
	return {
		id: `app-${appCounter}`,
		projectFolder: null,
		appSlug: '',
		appId: '', winInstallDirName: '', displayName: '', summary: '', eventOnly: false,
		storeLabel: '', storeUrl: '',
		settingSnFileName: 'setting.sn', crypto: false,
		legacyAppName: '', legacyWinDirName: '',
		legacyFiles: [],	// 旧版（AIR）[{path, checksum, version, fileName}]
		iconPngBase64: '',
		pendingDeletes: [],	// 公開取り消し済みで、マニフェスト再公開後にR2から消すもの [{os, prefix, seq}]
		// [{path, os, version, arch, trial, kind: 'genuine'|'fallback', checksum, error, sha256, size, mtimeMs, url}]
		installers: [],
		mac: emptyLatest('mac'),	// syncLatestが、installersの中の最新版の行そのものを指させる
		win: emptyLatest('win'),
	};
}

function emptyLatest(os) {
	return {path: '', version: '', arch: os === 'mac' ? 'universal' : 'x64', sha256: '', size: 0, url: ''};
}

function basename(path) {
	return path.split(/[\\/]/).pop();
}

// --- 作品カードの描画 ---

function renderApp(app) {
	const tmpl = $('tmplApp');
	const node = tmpl.content.firstElementChild.cloneNode(true);

	const bind = (selector, prop, event = 'input') => {
		const el = node.querySelector(selector);
		el.value = app[prop] ?? '';
		el.addEventListener(event, () => { app[prop] = el.value; scheduleSaveState(); });
	};
	node.querySelector('.summary').textContent = app.summary;
	bind('.storeLabel', 'storeLabel');
	bind('.storeUrl', 'storeUrl');
	bind('.settingSnFileName', 'settingSnFileName');

	const eventOnlyEl = node.querySelector('.eventOnly');
	eventOnlyEl.checked = !!app.eventOnly;
	eventOnlyEl.addEventListener('change', () => { app.eventOnly = eventOnlyEl.checked; scheduleSaveState(); });

	node.querySelector('.cryptoNotice').hidden = !app.crypto;
	node.querySelector('.projectFolder').value = app.projectFolder || '';

	renderInstallers(app, node);
	bindLegacy(app, node);
	node.querySelector('.btnRecheck').addEventListener('click', () => refreshPatchPane(app, node));
	const useEl = node.querySelector('.useUpdateCheck');
	useEl.checked = !app.noUpdateCheck;
	useEl.addEventListener('change', () => { app.noUpdateCheck = !useEl.checked; scheduleSaveState(); refreshPatchPane(app, node); });
	node.querySelector('.btnUnpublishPatch').addEventListener('click', () => unpublishPatch(app, node));
	refreshPatchPane(app, node);

	node.querySelector('.btn-remove-app').addEventListener('click', () => {
		apps = apps.filter((a) => a.id !== app.id);
		appCardNodes.delete(app.id);
		patchLevels.delete(app.id);
		node.remove();
		if (selectedAppId === app.id) selectApp(null);	// 削除のあとは一覧に戻る
		scheduleSaveState();
		refreshMarks();
	});

	node.querySelector('.btnPickProject').addEventListener('click', async () => {
		const path = await invoke('select_folder');
		if (!path) return;
		await applyProjectFolder(app, node, path);
	});

	node.querySelector('.btnAddInstallers').addEventListener('click', async () => {
		const paths = await invoke('select_installer_files', {exts: ['dmg', 'exe']});
		await addInstallers(app, node, paths);
	});

	return node;
}

// --- 旧版（Adobe AIR 製）の購入確認 ---

function bindLegacy(app, node) {
	const nameEl = node.querySelector('.legacyAppName');
	nameEl.value = app.legacyAppName || '';
	nameEl.addEventListener('input', () => { app.legacyAppName = nameEl.value; scheduleSaveState(); });
	const winEl = node.querySelector('.legacyWinDirName');
	winEl.value = app.legacyWinDirName || '';
	winEl.addEventListener('input', () => { app.legacyWinDirName = winEl.value; scheduleSaveState(); });
	node.querySelector('.btnAddLegacy').addEventListener('click', async () => {
		const paths = await invoke('select_installer_files', {exts: ['air']});
		const status = node.querySelector('.legacyStatus');
		const failed = [];
		for (const path of paths || []) {
			status.textContent = `読み込み中: ${basename(path)}`;
			try {
				const r = await invoke('extract_air_legacy', {path});
				app.legacyFiles = (app.legacyFiles || []).filter((f) => f.path !== path);
				app.legacyFiles.push({path, checksum: r.checksumHex, version: r.version || '', fileName: r.fileName || ''});
				if (!app.legacyAppName && r.fileName) {
					app.legacyAppName = r.fileName;
					nameEl.value = r.fileName;
				}
			}
			catch (e) {
				failed.push(`${basename(path)}: ${e}`);
			}
		}
		status.textContent = '';
		renderLegacy(app, node);
		scheduleSaveState();
		if (failed.length) notify(`追加できませんでした\n${failed.join('\n')}`);
	});
	renderLegacy(app, node);
}

function renderLegacy(app, node) {
	const list = node.querySelector('.legacyList');
	list.textContent = '';
	// 表示だけ版の降順（保存する順序は変えない）
	const sorted = [...(app.legacyFiles || [])].sort((a, b) => compareVersion(b.version || '', a.version || '') || basename(b.path).localeCompare(basename(a.path)));
	for (const f of sorted) {
		const li = document.createElement('li');
		li.textContent = `${basename(f.path)}　版 ${f.version || '不明'}　✓ AIR hash ${f.checksum.slice(0, 8)}…　`;
		const del = document.createElement('button');
		del.type = 'button';
		del.textContent = '削除';
		del.addEventListener('click', () => {
			app.legacyFiles = (app.legacyFiles || []).filter((x) => x !== f);
			renderLegacy(app, node);
			scheduleSaveState();
		});
		li.appendChild(del);
		list.appendChild(li);
	}
}

async function applyProjectFolder(app, node, path) {
	app.projectFolder = path;
	const scan = await invoke('scan_project_folder', {path});
	// 表示名・appId・Winのインストール先フォルダ名は package.json から決まる値。
	// 表示名はmacの<表示名>.app・Winの<表示名>.exeを探すキーなので、手で変えると検出が壊れる。常にスキャン結果に合わせる
	app.displayName = scan.appName;
	app.appId = scan.appSlug;
	app.winInstallDirName = scan.appSlug;	// electron-builderはフォルダ名にpackage.jsonのnameを使う
	app.appSlug = scan.appSlug;
	app.crypto = scan.crypto;
	app.iconPngBase64 = scan.iconPngBase64 || '';
	app.summary = scan.summary;
	node.querySelector('.summary').textContent = app.summary;
	node.querySelector('.projectFolder').value = path;
	node.querySelector('.cryptoNotice').hidden = !app.crypto;
	if (scan.settingSnFileNameGuess) {
		app.settingSnFileName = scan.settingSnFileNameGuess;
		node.querySelector('.settingSnFileName').value = scan.settingSnFileNameGuess;
		node.querySelector('.settingSnGuessNotice').hidden = false;
	}
	else {
		node.querySelector('.settingSnGuessNotice').hidden = true;
	}
	node.querySelector('.settingSnDetails').open = !!app.crypto && !scan.settingSnFileNameGuess;
	node.querySelector('.scanWarnings').textContent = (scan.warnings || []).join(' / ');
	await refreshPatchPane(app, node);
	scheduleSaveState();
}

async function extractChecksumFor(path, settingSnFileName) {
	const isDmg = path.toLowerCase().endsWith('.dmg');
	try {
		const result = isDmg
			? await invoke('extract_setting_sn_from_dmg', {dmgPath: path, settingSnFileName})
			: await invoke('extract_setting_sn_from_nsis_exe', {exePath: path, settingSnFileName});
		return {kind: 'genuine', checksum: result.checksumHex};
	}
	catch (e) {
		// setting.sn自体が読めない（旧エンジンに体験版チェック機構が無い等）。
		// ②フォールバック（インストーラー本体のサンプリングチェックサム）に切り替える
		const checksum = await invoke('installer_checksum', {path});
		return {kind: 'fallback', checksum, error: String(e)};
	}
}

// --- SKYNovel [update_check] 用パッチ（build/package/update 一式） ---

function randomToken(len) {
	const chars = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789';
	const buf = crypto.getRandomValues(new Uint8Array(len));
	return Array.from(buf, (b) => chars[b % chars.length]).join('');
}

// 公開階層: main.snに既にある公開URL配下ならそれを維持（配布済みアプリが見に行く場所なので変えない）。
// 無ければnull（呼び出し側が新規に作る）
function existingPatchPrefix(info, config) {
	const base = (config.publicBaseUrl || '').replace(/\/+$/, '') + '/';
	if (info.currentUrl && config.publicBaseUrl && info.currentUrl.startsWith(base) && info.currentUrl.endsWith('/')) {
		return info.currentUrl.slice(base.length);
	}
	return null;
}

// 新旧チェック（元→暗号化→バンドル→update一式→R2）。R2が未設定・未確認でもローカル分は返る
async function runPatchCheck(app, info) {
	const config = await invoke('r2_load_config').catch(() => null);
	let remoteChecked = false;
	let remoteIndex = null;
	if (config && config.bucket) {
		const prefix = existingPatchPrefix(info, config);
		if (prefix) {
			try {
				remoteIndex = await invoke('r2_get_text', {config, key: `${prefix}_index.json`});
				remoteChecked = true;
			}
			catch (e) {
				const steps = await invoke('patch_check', {projectFolder: app.projectFolder, remoteChecked: false, remoteIndex: null});
				const r2 = steps.find((s) => s.id === 'r2');
				r2.level = 'warn'; r2.notes = [`R2の確認に失敗: ${e}`];
				return steps;
			}
		}
	}
	return invoke('patch_check', {projectFolder: app.projectFolder, remoteChecked, remoteIndex});
}

// 工程ごとのやること（SKYNovel側の作業。このツールからは実行しない）
const PATCH_STEP_HINTS = {
	crypto: '暗号化し直す（BlueSNovel拡張）',
	mac: 'mac版をバンドルする（npm run pkg:mac）',
	win: 'win版をバンドルする（Windows機で npm run pkg:win）',
	index: '配布形式を生成して build/package/update を作り直す',
};
const PATCH_ICON = {error: '✗', warn: '⚠', ok: '✓', skip: '–', todo: '○'};

// 更新フォルダがあるプロジェクトのときだけ欄を出す。
// 手順: 元 → 暗号化 → main.sn の url → mac/win バンドル → update 一式 → R2。
// 上流が下流より新しい工程に印を付け、最初の問題を「次はここ」にする
const patchLevels = new Map();	// app.id -> {level, text}（基本チェック＝R2公開を除く工程の最悪値と、最初の問題）
async function refreshPatchPane(app, node) {
	const steps = await refreshPatchPaneInner(app, node);
	const base = (steps || []).filter((x) => x.id !== 'r2');
	const bad = base.find((x) => x.level === 'error') || base.find((x) => x.level === 'warn');
	patchLevels.set(app.id, {level: bad ? bad.level : base.length ? 'ok' : 'none', text: bad ? `${bad.title}: ${bad.notes[0] || '確認が必要'}` : ''});
	refreshMarks();
	return steps;
}
async function refreshPatchPaneInner(app, node) {
	const pane = node.querySelector('.patch-pane');
	if (!app.projectFolder) { pane.hidden = true; return; }
	const info = await invoke('patch_inspect', {projectFolder: app.projectFolder}).catch(() => null);
	pane.hidden = !info || !info.available;
	node.querySelector('.patch-publish').hidden = pane.hidden;
	node.querySelector('.patch-use').hidden = pane.hidden;
	if (pane.hidden) return;
	const mb = (info.files.reduce((n, f) => n + f.size, 0) / 1024 / 1024).toFixed(1);
	node.querySelector('.patchInfo').textContent = `v${info.version}・${info.files.length}ファイル（${mb} MB）`;

	const list = node.querySelector('.patchSteps');
	list.textContent = '確認中…';
	let steps;
	try {
		steps = await runPatchCheck(app, info);
	}
	catch (e) {
		list.textContent = `チェックに失敗: ${e}`;
		return;
	}
	const config = await invoke('r2_load_config').catch(() => null);

	// main.sn の url 工程はJS側で判定する（公開URLはR2設定が要るため）
	const mainsn = steps.find((s) => s.id === 'mainsn');
	const hasR2 = !!(config && config.bucket && config.publicBaseUrl);
	const existing = hasR2 ? existingPatchPrefix(info, config) : null;
	let urlAction = null;
	if (app.noUpdateCheck) { mainsn.level = 'ok'; mainsn.notes.push('[update_check] を使用しない（「SKYNovel自動更新パッチの利用」で選択）'); }
	else if (!info.mainSnExists) { mainsn.level = 'error'; mainsn.notes.push('doc/prj/script/main.sn が無い'); }
	else if (!hasR2) { mainsn.level = 'skip'; mainsn.notes.push(`現在: ${info.currentUrl || '（未設定）'}（R2設定が無く判定できない）`); }
	else if (existing) { mainsn.notes.push(`現在: ${info.currentUrl}`); }
	else {
		mainsn.level = 'warn';
		mainsn.notes.push(info.currentUrl ? `公開URLの外を指している: ${info.currentUrl}` : '[update_check] の url が未設定');
		mainsn.notes.push('設定したら再バンドルが必要');
		mainsn.notes.push('SKYNovel自動更新パッチを使わない（ランチャーだけで配る）なら、この警告は無視してよい');
		urlAction = async () => {
			app.patchPrefix = app.patchPrefix || `patch/${app.appSlug}/${randomToken(40)}/`;
			const url = await invoke('r2_public_url', {config, key: app.patchPrefix});
			await invoke('patch_set_update_check_url', {projectFolder: app.projectFolder, url});
			scheduleSaveState();
		};
	}

	const next = steps.find((s) => s.level === 'error' || s.level === 'warn');
	const baseNext = steps.find((s) => s.id !== 'r2' && (s.level === 'error' || s.level === 'warn'));
	const nextEl = node.querySelector('.patchNext');
	nextEl.textContent = baseNext
		? `次にやること: ${PATCH_STEP_HINTS[baseNext.id] || (baseNext.id === 'mainsn' ? 'main.sn の url を設定' : baseNext.title)}`
		: '✓ 基本チェックはすべて最新です';
	nextEl.className = `patchNext ${baseNext ? 'has-next' : 'all-ok'}`;

	list.textContent = '';
	const r2list = node.querySelector('.patchR2');
	r2list.textContent = '';
	for (const s of steps) {
		const li = document.createElement('li');
		const isNext = s === next;
		li.className = `step step-${s.level}${isNext ? ' is-next' : ''}`;

		const head = document.createElement('div');
		head.className = 'step-head';
		head.innerHTML = '<span class="step-icon"></span><span class="step-title"></span><span class="step-time"></span>';
		head.querySelector('.step-icon').textContent = PATCH_ICON[s.level];
		head.querySelector('.step-title').textContent = s.title;
		head.querySelector('.step-time').textContent = s.time;
		li.appendChild(head);

		const body = document.createElement('div');
		body.className = 'step-body';
		for (const n of s.notes) {
			const p = document.createElement('div');
			p.className = 'step-note';
			p.textContent = n;
			body.appendChild(p);
		}
		if ((s.level === 'warn' || s.level === 'error') && PATCH_STEP_HINTS[s.id]) {
			const p = document.createElement('div');
			p.className = 'step-hint';
			p.textContent = `→ ${PATCH_STEP_HINTS[s.id]}`;
			body.appendChild(p);
		}
		if (s.id === 'mainsn' && urlAction) {
			const b = document.createElement('button');
			b.type = 'button';
			b.textContent = 'url を設定';
			b.addEventListener('click', async () => {
				b.disabled = true;
				try { await urlAction(); await refreshPatchPane(app, node); }
				catch (e) { node.querySelector('.baseStatus').textContent = `失敗: ${e}`; b.disabled = false; }
			});
			body.appendChild(b);
		}
		if (s.id === 'r2') {
			const b = document.createElement('button');
			b.type = 'button';
			b.textContent = 'R2へアップロード';
			b.className = isNext && !baseNext ? 'primary' : '';
			b.addEventListener('click', () => publishPatch(app, node));
			body.appendChild(b);
		}
		if (body.childNodes.length) li.appendChild(body);
		(s.id === 'r2' ? r2list : list).appendChild(li);
	}
	return steps;
}

// パッチの公開取り消し: main.snの[update_check]のurlが指す階層（patch/<slug>/<階層>/）以下を、R2から全部消す。
// main.snのurlは変えない（再公開すれば同じ階層へ上がり直す）。
// 取り消し中のゲームの更新確認は_index.json・latest.ymlとも404になるが、SKYNovelはこの場合、
// リリース版（debugLog無効）では黙って何もしない（通信自体ができないときだけエラーダイアログが出る）
async function unpublishPatch(app, node) {
	const status = node.querySelector('.patchStatus');
	const btn = node.querySelector('.btnUnpublishPatch');
	if (!app.appSlug || !app.projectFolder) { notify('先にプロジェクトフォルダを選んでスキャンしてください'); return; }
	btn.disabled = true;
	try {
		const config = await invoke('r2_load_config');
		if (!config || !config.bucket) { notify('先に「設定」タブでR2の設定を保存してください'); return; }
		const info = await invoke('patch_inspect', {projectFolder: app.projectFolder});
		const prefix = existingPatchPrefix(info, config);
		// 他の作品の階層を消さないよう、この作品のslug配下に限る
		// patch/<slug>/<階層>/ の深さまであること（slug直下を指していると、他の階層まで巻き込むため拒否する）
		if (!prefix || !prefix.startsWith(`patch/${app.appSlug}/`) || prefix.split('/').filter(Boolean).length < 3) {
			notify(`消す対象の階層を特定できませんでした。main.sn の [update_check] の url が、R2の公開URLの「patch/${app.appSlug}/…/」を指しているか確認してください\n現在: ${info.currentUrl || '（未設定）'}`);
			return;
		}
		const objects = await invoke('r2_list_objects', {config, prefix});
		if (objects.length === 0) { status.textContent = 'R2に公開されたパッチはありません'; return; }
		const mb = (objects.reduce((n, o) => n + o.size, 0) / 1024 / 1024).toFixed(1);
		const names = objects.map((o) => `・${o.key.slice(prefix.length)}`).join('\n');
		if (!(await askYesNo(`${app.displayName || app.appId} のSKYNovel自動更新パッチの公開を取り消し、R2から${objects.length}件（${mb} MB）を削除しますか？\n\n${prefix}\n${names}\n\n・配布済みのゲームの更新確認は、何も見つからない状態になります\n・main.sn の url は変えません（もう一度公開すれば同じ場所へ上がります）`))) {
			status.textContent = '中止しました';
			return;
		}
		status.textContent = '削除中…';
		const deleted = await invoke('r2_delete_not_in', {config, prefix, keepKeys: []});
		status.textContent = `✓ 公開を取り消しました（${deleted.length}件削除）`;
		await refreshPatchPane(app, node);
	}
	catch (e) {
		status.textContent = `失敗: ${e}`;
	}
	finally {
		btn.disabled = false;
	}
}

async function publishPatch(app, node) {
	const status = node.querySelector('.patchStatus');
	const btn = node.querySelector('.btnRecheck');
	if (app.noUpdateCheck) { notify('「SKYNovel自動更新パッチの利用」のチェックが外れています。公開するなら先にチェックを入れてください'); return; }
	if (!app.appSlug) { notify('先にプロジェクトフォルダを選んでスキャンしてください'); return; }
	btn.disabled = true;
	try {
		const config = await invoke('r2_load_config');
		if (!config || !config.bucket) { notify('先に「設定」タブでR2の設定を保存してください'); return; }
		const info = await invoke('patch_inspect', {projectFolder: app.projectFolder});
		if (!info.available) { notify('build/package/update/_index.json が見つかりません'); return; }

		// 公開フォルダ: main.snに既にある公開URL配下ならそれを維持（配布済みアプリが見に行く場所なので変えない）。
		// 無ければ推測されにくいランダム階層を新規に作る
		const prefix = existingPatchPrefix(info, config) || `patch/${app.appSlug}/${randomToken(40)}/`;

		// main.snのurlが変わる場合は、先にmain.snだけ更新して止める。今ある build/package/update は
		// 古いurlの入ったmain.snをバンドルしたものなので、そのまま上げても配布先のアプリは新しいurlを知らない。
		// 再バンドル（dmg・パッチ一式の再生成）のあと、もう一度このボタンを押す
		const url = await invoke('r2_public_url', {config, key: prefix});
		if (info.currentUrl !== url) {
			await invoke('patch_set_update_check_url', {projectFolder: app.projectFolder, url});
			status.textContent = '⚠ main.sn の [update_check] url を更新しました。アップロードはしていません。'
				+ '再バンドルして dmg・パッチ一式を作り直してから、もう一度押してください';
			await refreshPatchPane(app, node);
			return;
		}

		// 新旧チェックの警告があれば、公開してよいか確認する。R2の工程の差は、これから上げて解消するものなので除く
		const steps = (await refreshPatchPane(app, node)) || [];
		const problems = steps.filter((s) => s.id !== 'r2' && s.id !== 'mainsn' && (s.level === 'error' || s.level === 'warn'));
		if (problems.length > 0) {
			const text = problems.map((s) => `・${s.title}: ${s.notes.join(' / ')}`).join('\n');
			if (!(await askYesNo(`新旧チェックで警告があります。それでもR2へ公開しますか？\n\n${text}`))) {
				status.textContent = '中止しました（警告を確認してください）';
				return;
			}
		}

		// _index.jsonは最後（patch_inspectが並べ済み）。途中で失敗しても旧索引が旧ファイルを指したまま残る
		const keys = [];
		let i = 0;
		for (const f of info.files) {
			i += 1;
			status.textContent = `アップロード中 ${i}/${info.files.length}: ${f.name}`;
			const key = prefix + f.name;
			const exists = f.name !== '_index.json' && await invoke('r2_object_exists', {config, key});
			if (!exists) await invoke('r2_upload_file', {config, localPath: f.path, key});
			keys.push(key);
		}
		const deleted = await invoke('r2_delete_not_in', {config, prefix, keepKeys: keys}).catch((e) => { notify(`旧ファイルの削除に失敗: ${e}`); return []; });
		status.textContent = `✓ 公開しました（v${info.version}・旧${deleted.length}件削除${deleted.length ? `: ${deleted.map((k) => k.slice(prefix.length)).join(', ')}` : ''}）`;
		await refreshPatchPane(app, node);
	}
	catch (e) {
		status.textContent = `失敗: ${e}`;
	}
	finally {
		btn.disabled = false;
	}
}

// --- インストーラー一覧 ---
// 追加したファイルを1つの一覧で持つ。OSごとに版が最も大きい行（体験版を除く）が最新版で、R2で配布する。
// 購入者チェックのチェックサムは全ての行から作る（行を削除すれば、その版はチェックの対象から外れる）

function installerEntry(path, saved = {}) {
	const fname = basename(path);
	const ver = fname.match(/(\d+\.\d+(?:\.\d+)?)/);
	const arch = fname.match(/(universal|arm64|aarch64|x86_64|x64|ia32)/i);
	const os = /\.dmg$/i.test(fname) ? 'mac' : 'win';
	// 版・archは実ファイルと食い違うと更新判定を誤るので、ファイル名から読む（編集欄は無い）
	return {
		...emptyLatest(os), path, os,
		version: ver ? ver[1] : '',
		arch: arch ? ({aarch64: 'arm64', x86_64: 'x64'}[arch[1].toLowerCase()] || arch[1].toLowerCase()) : emptyLatest(os).arch,
		trial: /_ex\.[^.]+$/i.test(fname),
		...saved,
	};
}

function compareVersion(a, b) {
	const x = a.split('.').map(Number), y = b.split('.').map(Number);
	for (let i = 0; i < 3; i++) if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) - (y[i] || 0);
	return 0;
}

// 版が最も大きい行。同じ版が複数あれば、後から追加したほう
function latestOf(app, os) {
	return app.installers.filter((e) => e.os === os && e.version && !e.trial)
		.reduce((best, e) => (!best || compareVersion(e.version, best.version) >= 0 ? e : best), null);
}

// app.mac／app.winを最新版の行に合わせる。配布にはファイル全体のハッシュが要るので、無ければ測る
async function syncLatest(app) {
	for (const os of ['mac', 'win']) {
		const entry = latestOf(app, os);
		app[os] = entry || emptyLatest(os);
		if (entry && !entry.sha256) {
			const info = await invoke('file_info', {path: entry.path}).catch(() => null);
			if (info) Object.assign(entry, {sha256: info.sha256, size: info.size, mtimeMs: info.mtimeMs});
		}
	}
}

async function readChecksum(app, entry) {
	const result = await extractChecksumFor(entry.path, app.settingSnFileName);
	Object.assign(entry, {kind: result.kind, checksum: result.checksum, error: result.error || ''});
}

const installerBusy = new Map();	// app.id -> 読み込み中の表示
async function addInstallers(app, node, paths) {
	const failed = [];
	for (const path of paths || []) {
		installerBusy.set(app.id, `読み込み中: ${basename(path)}`);
		renderInstallers(app, node);
		try {
			const entry = installerEntry(path);
			await readChecksum(app, entry);
			// 同じファイルの追加し直しは、行を置き換える。サイズと更新時刻が同じ（作り直していない）ときだけ、公開URLなどを引き継ぐ
			const before = app.installers.find((e) => e.path === path);
			const st = before && await invoke('file_stat', {path}).catch(() => null);
			if (st && st.size === before.size && st.mtimeMs === before.mtimeMs) {
				const {sha256, size, mtimeMs, url} = before;
				Object.assign(entry, {sha256, size, mtimeMs, url});
			}
			app.installers = app.installers.filter((e) => e.path !== path);
			app.installers.push(entry);
			await dropKnownRecords(app, entry);
		}
		catch (e) {
			failed.push(`${basename(path)}: ${e}`);
		}
	}
	await syncLatest(app);
	installerBusy.delete(app.id);
	renderInstallers(app, node);
	scheduleSaveState();
	checkApp(app);
	if (failed.length) notify(`追加できませんでした\n${failed.join('\n')}`);
}

// 追加したファイルと同じチェックサムの「ファイル不明の記録」は、不明ではなくなったので外す。
// 本体チェックサムの記録は、追加した行がsetting.snで判定できる場合も、本体を測って突き合わせる
async function dropKnownRecords(app, added) {
	const unknown = app.installers.filter((e) => !e.path);
	if (unknown.length === 0) return;
	const body = unknown.some((e) => e.kind === 'fallback')
		? await invoke('installer_checksum', {path: added.path}).catch(() => null) : null;
	app.installers = app.installers.filter((e) => e.path
		|| !(e.kind === 'fallback' ? e.checksum === body : added.kind === 'genuine' && e.checksum === added.checksum));
}

async function removeInstaller(app, node, entry) {
	const name = entry.path ? basename(entry.path) : 'ファイル不明の記録';
	const msg = `${name} を一覧から削除しますか？\n\n・この版の購入者チェックは、ランチャーを生成し直して配り直すと外れます`
		+ (entry.url ? '\n・公開を取り消します。R2のインストーラーは、次にマニフェストをアップロードしたあとで削除します' : '')
		+ (entry.path ? '\n・手元のファイルは消しません' : '\n・元のインストーラーが手元に無い場合、この記録は二度と作れません（同じファイルを「追加」できれば戻せます）');
	if (!(await askYesNo(msg))) return;
	if (entry.url) reserveDelete(app, entry);
	app.installers = app.installers.filter((e) => e !== entry);
	await syncLatest(app);
	renderInstallers(app, node);
	scheduleSaveState();
	checkApp(app);
}

// R2のインストーラーは、マニフェストを再公開した「後」に削除する。
// 先に消すと、古いマニフェストを読む配布済みランチャーの更新が、消えたファイルを取りに行って失敗するため
function reserveDelete(app, entry) {
	// 削除対象の階層は公開URLから取る（slugが後で変わっても、実際に上げた場所を指せる）
	const m = entry.url.match(/\/(games\/[^/]+\/(?:mac|win)\/)/);
	const prefix = m ? m[1] : (app.appSlug ? `games/${app.appSlug}/${entry.os}/` : null);
	if (!prefix) { notify('R2の削除対象を特定できませんでした。設定タブの「R2のアップロード済み一覧」から手で削除してください'); return; }
	cancelSeq += 1;
	app.pendingDeletes = (app.pendingDeletes || []).filter((d) => d.os !== entry.os);
	app.pendingDeletes.push({os: entry.os, prefix, seq: cancelSeq});
}

// 公開取り消し: この版を配布しない状態に戻す（一覧には残す）
async function cancelPublish(app, node, entry) {
	const label = entry.os;
	if (!(await askYesNo(`${app.displayName || app.appId} の${label}版の公開を取り消しますか？\n\n・マニフェストから${label}版を外します（ランチャーを生成し直し、マニフェストをアップロードしたとき反映）\n・R2のインストーラーは、そのマニフェスト公開のあとで削除します`))) return;
	reserveDelete(app, entry);
	entry.url = '';
	uploadStatus.delete(`${app.id}:${entry.os}`);
	renderInstallers(app, node);
	scheduleSaveState();
}

function unpublishedText(app, os) {
	return (app.pendingDeletes || []).some((d) => d.os === os) ? '公開取り消し中（R2へ未アップロード）' : 'R2へ未アップロード';
}

// 「2. 生成」「3. 公開」の確認欄に出す、未アップロードの最新版
function unpublishedRows() {
	const rows = [];
	for (const a of apps) {
		for (const os of ['mac', 'win']) {
			if (!a[os].path || a[os].url) continue;
			rows.push({level: 'warn', text: `${a.displayName || a.appId || '（名称未設定）'}: ${os}の最新版が${unpublishedText(a, os)}。このOS向けは配布されません`, step: 'apps', appId: a.id});
		}
	}
	return rows;
}

const uploadStatus = new Map();	// `app.id:os` -> アップロードの経過・結果

function renderInstallers(app, node) {
	if (!node) return;
	node.querySelector('.installerStatus').textContent = installerBusy.get(app.id) || '';
	node.querySelector('.btnAddInstallers').disabled = installerBusy.has(app.id);
	const list = node.querySelector('.installerList');
	list.textContent = '';
	const el = (parent, tag, cls, text) => {
		const e = document.createElement(tag);
		if (cls) e.className = cls;
		if (text !== undefined) e.textContent = text;
		parent.appendChild(e);
		return e;
	};
	const button = (parent, text, onClick) => {
		const b = el(parent, 'button', '', text);
		b.type = 'button';
		b.addEventListener('click', onClick);
		return b;
	};
	const sorted = [...app.installers].sort((a, b) => compareVersion(b.version, a.version) || a.os.localeCompare(b.os));
	for (const entry of sorted) {
		const latest = app[entry.os] === entry;
		const li = el(list, 'li');
		const head = el(li, 'div', 'installerHead');
		// ファイル名は最新版だけに出す。過去版はOS・版・archで足りる（パスはマウスを乗せると出る）
		if (latest || !entry.path) el(head, 'span', 'name', entry.path ? basename(entry.path) : '（ファイル不明の記録）').title = entry.path;
		if (entry.path) {
			el(head, 'span', 'tag', `${entry.os} ${entry.version || '版不明'}${entry.trial ? ' 体験版' : ''} ${entry.arch}`).title = entry.path;
			if (latest) el(head, 'span', 'tag latest', '最新版（配布する）');
		}
		const check = !entry.kind ? '確認中…'
			: !entry.checksum ? '✗ ファイルを読めず、購入者チェックに使えません'
			: entry.kind === 'genuine' ? '✓ setting.sn確認済み'
				: 'ℹ 本体チェックサムで判定（購入者には「確認が必要」と出る）';
		el(head, 'span', 'check', check).title = entry.error || '';
		button(head, '削除', () => removeInstaller(app, node, entry));
		if (!latest) continue;

		const pub = el(li, 'div', 'publish');
		// setting.snを読めずフォールバックした理由（7-Zip未導入など）は、最新版では見える所に出す
		if (entry.kind === 'fallback' && entry.error) el(pub, 'div', 'hint', `⚠ setting.snを抽出できなかった理由: ${entry.error}`);
		// SKYNovel自動更新パッチだけを使う運用もあるので、エラーにはせず警告にとどめる
		el(pub, 'div', entry.url ? 'url' : 'url unpublished', entry.url || `⚠ ${unpublishedText(app, entry.os)}。このまま生成・公開すると、このOS向けは配布されません`);
		button(pub, 'R2へアップロード', () => uploadLatest(app, entry.os, node));
		if (entry.url) button(pub, '公開取り消し', () => cancelPublish(app, node, entry)).title = 'マニフェストから外し、R2のインストーラーも削除する';
		el(pub, 'span', '', uploadStatus.get(`${app.id}:${entry.os}`) || '');
	}
	updateOsAbsent(app, node);
}

// 配布しないOSと、R2の削除待ちを一覧の下に出す
function updateOsAbsent(app, node) {
	const lines = [];
	for (const os of ['mac', 'win']) {
		if ((app.pendingDeletes || []).some((d) => d.os === os)) lines.push(`${os}: 公開取り消し済み。ランチャーを生成し直してマニフェストをアップロードすると、R2のインストーラーも削除されます`);
		else if (!app[os].path) lines.push(`${os}: 最新版が無いので配布しません（ランチャーでは「このOS向けの更新なし」と表示）`);
	}
	if (app.installers.length > 0 && app.installers.every((e) => e === app.mac || e === app.win)) {
		lines.push('過去に出荷した版があれば追加してください（無いと、過去版の購入者には「確認が必要」と出ます）');
	}
	node.querySelector('.osAbsent').textContent = lines.join('\n');
}

// 以前の形式（過去出荷版の一覧・最新版の欄・チェックサムの配列が別々）を、1つの一覧にまとめる
function toInstallerList(app) {
	if (app.installers) return;
	const list = new Map();	// path -> 行
	for (const old of app.legacyInstallers || []) list.set(old.path, installerEntry(old.path, {kind: '', error: ''}));
	for (const os of ['mac', 'win']) {
		const cur = app[os];
		if (cur && cur.path) list.set(cur.path, installerEntry(cur.path, {...cur, kind: ''}));
	}
	app.installers = [...list.values()];
	delete app.legacyInstallers;
}

// 以前の形式は行ごとのチェックサムを持たないので、読み直す。どの行にも当たらなかった値は、
// 消さずに「ファイル不明の記録」の行にして残す（移動・削除したインストーラーの分。要らなければ削除できる）
async function migrateChecksums(app, node) {
	if (!app.checksumSetting && !app.checksumInstaller) return;
	installerBusy.set(app.id, '以前の登録内容を読み直しています…');
	renderInstallers(app, node);
	for (const entry of app.installers) {
		if (entry.checksum) continue;
		await readChecksum(app, entry).catch((e) => Object.assign(entry, {kind: 'fallback', error: String(e)}));
		renderInstallers(app, node);
	}
	for (const [kind, key] of [['genuine', 'checksumSetting'], ['fallback', 'checksumInstaller']]) {
		for (const checksum of app[key] || []) {
			if (app.installers.some((e) => e.kind === kind && e.checksum === checksum)) continue;
			app.installers.push({...emptyLatest('mac'), path: '', os: 'mac', version: '', trial: false, kind, checksum, error: ''});
		}
		delete app[key];
	}
	installerBusy.delete(app.id);
	renderInstallers(app, node);
	scheduleSaveState();
}

// 行のチェックサムを集める。読み直しが済むまでは、以前の形式の配列も含める
function checksums(app, kind, oldKey) {
	const list = app.installers.filter((e) => e.kind === kind && e.checksum).map((e) => e.checksum);
	return [...new Set([...(app[oldKey] || []), ...list])].sort();
}

async function uploadLatest(app, os, node) {
	await uploadLatestInner(app, os, node);
	renderInstallers(app, node);
	checkApp(app);
}
async function uploadLatestInner(app, os, node) {
	const entry = app[os];	// アップロード中に一覧が変わっても、送ったファイルの行に記録する
	const setStatus = (text) => { uploadStatus.set(`${app.id}:${os}`, text); renderInstallers(app, node); };
	if (!app.appSlug) { notify('先にプロジェクトフォルダを選んでスキャンしてください'); return; }
	if (!entry.path) { notify('先にインストーラーを追加してください'); return; }

	setStatus('アップロード中…');
	try {
		const config = await invoke('r2_load_config');
		if (!config || !config.bucket) { notify('先に「設定」タブでR2の設定を保存してください'); setStatus(''); return; }

		// 追加した後にインストーラーが作り直されていると、記録済みのハッシュ・サイズが古く、
		// マニフェストと実体が食い違う（Shelfが「ハッシュが一致しない」で止まる）。送る直前に測り直す
		const info = await invoke('file_info', {path: entry.path});
		entry.sha256 = info.sha256;
		entry.size = info.size;
		entry.mtimeMs = info.mtimeMs;

		const prefix = `games/${app.appSlug}/${os}/`;
		const key = `${prefix}${entry.sha256.slice(0, 16)}/${basename(entry.path)}`;

		const exists = await invoke('r2_object_exists', {config, key});
		let url;
		let status;
		if (exists) {
			url = await invoke('r2_public_url', {config, key});
			status = '✓ スキップ（内容不変）';
		}
		else {
			url = await invoke('r2_upload_file', {config, localPath: entry.path, key});
			status = '✓ アップロード完了';
		}
		entry.url = url;
		app.pendingDeletes = (app.pendingDeletes || []).filter((d) => d.os !== os);

		try {
			const deleted = await invoke('r2_delete_others_with_prefix', {config, prefix, keepKey: key});
			for (const e of app.installers) if (e !== entry && e.os === os) e.url = '';
			if (deleted > 0) status += `（旧版${deleted}件を削除）`;
		}
		catch (e) {
			status += `（旧版の削除に失敗: ${e}）`;
		}
		setStatus(status);
		scheduleSaveState();
	}
	catch (e) {
		setStatus(`失敗: ${e}`);
	}
}

function addAppCard(app) {
	apps.push(app);
	const node = renderApp(app);
	appCardNodes.set(app.id, node);
	$('apps').appendChild(node);
}

$('btnAddApp').addEventListener('click', () => { const a = newApp(); addAppCard(a); showStep('apps'); selectApp(a.id); scheduleSaveState(); refreshMarks(); });

// --- 生成 ---

function buildRequest() {
	return {
			launcherName: genSettings.launcherName,
			manifestUrl: genSettings.manifestUrl,
			manualUrl: genSettings.manualUrl,
			launcherRepoUrl: genSettings.launcherRepoUrl || '',
			launcherVersion: genSettings.launcherVersion || '',
			circle,
			outputDir: genSettings.outputDir,
			launcherIconPath: genSettings.launcherIconPath || null,
			volumeName: genSettings.volumeName || genSettings.launcherName || 'ランチャー',
			apps: apps.map((a) => ({
				appId: a.appId,
				appName: a.displayName,
				winInstallDirName: a.winInstallDirName || null,
				settingSnFileName: a.settingSnFileName,
				checksumSetting: checksums(a, 'genuine', 'checksumSetting'),
				checksumInstaller: checksums(a, 'fallback', 'checksumInstaller'),
				legacy: (a.legacyFiles || []).length && (a.legacyAppName || '').trim()
					? {appName: a.legacyAppName.trim(), winInstallDirName: a.legacyWinDirName || null, checksum: [...new Set(a.legacyFiles.map((f) => f.checksum))].sort()}
					: null,
				name: a.displayName,
				summary: a.summary,
				iconPngBase64: a.iconPngBase64,
				version: a.mac.version || a.win.version,
				mac: a.mac.url ? {arch: a.mac.arch, kind: 'dmg', sha256: a.mac.sha256, size: a.mac.size, url: a.mac.url} : null,
				win: a.win.url ? {arch: a.win.arch, kind: 'nsis', sha256: a.win.sha256, size: a.win.size, url: a.win.url} : null,
				store: a.storeUrl ? {label: a.storeLabel || '配布サイト', url: a.storeUrl} : null,
				eventOnly: a.eventOnly,
			})),
		};
}

// 生成に使った入力の指紋。前回の生成から内容が変わったかを、保存済みの生成結果とも比べられるようにする
// （再起動をまたいでも、生成結果を使い回してよいかが分かる）
function fingerprint(request) {
	const text = JSON.stringify({...request, outputDir: undefined});	// 出力先はマニフェストに影響しない
	let h1 = 5381, h2 = 52711;
	for (let i = 0; i < text.length; i++) {
		const c = text.charCodeAt(i);
		h1 = ((h1 * 33) ^ c) >>> 0;
		h2 = ((h2 * 31) ^ c) >>> 0;
	}
	return `${text.length}-${h1.toString(16)}-${h2.toString(16)}`;
}
function refreshGenStale() {
	if (!genDirty || !lastGenerateResult) return;
	genDirty = false;
	lastGenerateResult.stale = lastGenerateResult.fingerprint !== fingerprint(buildRequest());
}

$('btnPickLauncherIcon').addEventListener('click', async () => {
	const path = await invoke('select_image_file');
	if (!path) return;
	genSettings.launcherIconPath = path;
	$('launcherIconPath').value = path;
	scheduleSaveState();
});
$('btnClearLauncherIcon').addEventListener('click', () => {
	genSettings.launcherIconPath = '';
	$('launcherIconPath').value = '';
	scheduleSaveState();
});

for (const [id, key] of [['launcherName', 'launcherName'], ['manifestUrl', 'manifestUrl'], ['manualUrl', 'manualUrl'], ['launcherRepoUrl', 'launcherRepoUrl'], ['launcherVersion', 'launcherVersion'], ['volumeName', 'volumeName']]) {
	$(id).addEventListener('input', () => { genSettings[key] = $(id).value; scheduleSaveState(); });
}

$('btnGenerate').addEventListener('click', async () => {
	const log = $('generateLog');
	log.textContent = '生成中…';
	generating = true;
	refreshMarks();
	try {
		for (const a of apps) await refreshSummary(a);
		const request = buildRequest();
		const fpAtStart = fingerprint(request);
		// 生成が始まった時点の取り消し番号を控える。生成中に取り消されたものは、このマニフェストには反映されていない
		const seqAtStart = cancelSeq;
		const result = await invoke('generate_launchers', {request});
		lastGenerateResult = result;
		lastGenerateResult.cancelSeq = seqAtStart;
		lastGenerateResult.fingerprint = fpAtStart;
		lastGenerateResult.stale = false;
		genDirty = true;
		// 新しく生成したマニフェストは、まだ公開していない。前回の公開の結果が残っていると、公開済みに見える
		$('publishStatus').textContent = '';
		renderVerifyList([]);
		// 出力したファイルを、配る順に番号つきで並べる（どれをどこへ置くかが、ひと目で分かるように）
		const base = (p) => p.split(/[\\/]/).pop();
		const dir = (p) => p.slice(0, p.length - base(p).length).replace(/[\\/]$/, '');
		const outDir = [result.macDmgPath, result.winZipPath, result.updateFilePath].filter(Boolean).map(dir)[0];
		const files = [];
		if (result.macDmgPath) files.push([base(result.macDmgPath), 'mac のランチャー']);
		if (result.winExePath) files.push([base(result.winExePath), 'Windows のランチャー本体' + (genSettings.launcherIconPath ? '（アイコンを指定したので、exe のアイコンを書き換えています）' : '')]);
		if (result.winConfigPath) files.push([base(result.winConfigPath), 'Windows の設定ファイル（exe と同じフォルダに置く）']);
		if (result.winZipPath) files.push([base(result.winZipPath), 'exe と設定ファイルをまとめた zip（Windows に新しく入れる人へ配る）']);
		if (result.updateFilePath) {
			files.push([base(result.updateFilePath), '自己更新の案内（版 ' + genSettings.launcherVersion + '）']);
			files.push([base(result.updateFilePath) + '.sig', '上の署名']);
		}
		const lines = [];
		if (files.length) {
			lines.push(`✅ 生成しました。出力先: ${outDir}`, '');
			lines.push(result.updateFilePath ? `■ GitHub のリリース（版 ${genSettings.launcherVersion}）に、次の ${files.length} ファイルを添付してください` : '■ 配布するファイル（配布先が未指定なので、ランチャーは自己更新しません）');
			files.forEach(([name, note], i) => lines.push(`  ${i + 1}. ${name} … ${note}`));
			lines.push('');
		}
		if (!result.macDmgPath) lines.push(`⚠ mac: ${result.macSkippedReason}`);
		if (!result.winZipPath) lines.push(`⚠ win: ${result.winSkippedReason}`);
		lines.push('マニフェストの組み立てが完了しました。左の「3. マニフェストを公開」へ進んでください。');
		for (const a of apps) {
			const has = [a.mac.url && 'mac', a.win.url && 'win'].filter(Boolean);
			const name = a.displayName || a.appId;
			if (has.length === 0) lines.push(a.eventOnly ? `ℹ ${name}: mac/winとも版なし（イベント配布のみ）` : `⚠ ${name}: mac/winとも未登録（R2へアップロードした最新版がありません）`);
			else if (has.length === 1) lines.push(`ℹ ${name}: ${has[0]}版のみ（もう一方のOSでは更新を案内しません）`);
			if (a.mac.version && a.win.version && a.mac.version !== a.win.version) lines.push(`⚠ ${name}: macの版（${a.mac.version}）とwinの版（${a.win.version}）が違います。ランチャーにはmacの版が使われます`);
		}
		log.textContent = lines.filter(Boolean).join('\n');
		lastGenerateResult.logText = log.textContent;
		scheduleSaveState();
	}
	catch (e) {
		log.textContent = `✗ 失敗: ${e}`;
	}
	finally {
		generating = false;
		refreshMarks();
	}
});

// --- ホスティング（R2） ---

function r2CollectConfig() {
	return {
		accountId: $('r2AccountId').value.trim(),
		bucket: $('r2Bucket').value.trim(),
		accessKeyId: $('r2AccessKeyId').value.trim(),
		secretAccessKey: $('r2SecretAccessKey').value.trim(),
		publicBaseUrl: $('r2PublicBaseUrl').value.trim(),
	};
}

function r2ApplyConfig(config) {
	r2Ready = !!(config && config.bucket && config.accessKeyId && config.secretAccessKey);
	if (!config) return;
	$('r2AccountId').value = config.accountId || '';
	$('r2Bucket').value = config.bucket || '';
	$('r2AccessKeyId').value = config.accessKeyId || '';
	$('r2SecretAccessKey').value = config.secretAccessKey || '';
	$('r2PublicBaseUrl').value = config.publicBaseUrl || '';
}

// マニフェストURLは公開ベースURL+/manifest.json が通例。空のときだけ自動で入れる（別の場所に置くなら手で直せる）
// マニュアルURLの既定値（Shelf共通のプレイヤー向けマニュアル）。配布済みのランチャーに埋め込まれるので、
// 指す先のファイルの場所・名前は変えないこと。サークル独自のページにしたいときは手で直せる
const DEFAULT_MANUAL_URL = 'https://github.com/famibee/AppShelf/blob/main/docs/player-manual.md';

function autofillManifestUrl(config) {
	if (!config || !config.publicBaseUrl || genSettings.manifestUrl) return;
	genSettings.manifestUrl = `${config.publicBaseUrl.replace(/\/+$/, '')}/manifest.json`;
	$('manifestUrl').value = genSettings.manifestUrl;
	scheduleSaveState();
}

$('btnR2Save').addEventListener('click', async () => {
	try {
		await invoke('r2_save_config', {config: r2CollectConfig()});
		autofillManifestUrl(r2CollectConfig());
		r2Ready = !!(r2CollectConfig().bucket && r2CollectConfig().accessKeyId && r2CollectConfig().secretAccessKey);
		refreshMarks();
		$('r2SaveStatus').textContent = '✓ 保存しました';
	}
	catch (e) {
		$('r2SaveStatus').textContent = `失敗: ${e}`;
	}
});

// 公開前の突き合わせ。マニフェストと実体が食い違ったまま公開しない（Shelfが「ハッシュが一致しない」で止まるのを防ぐ）
async function problemsBeforePublish() {
	const problems = [];
	const manifest = JSON.parse(lastGenerateResult.manifestJson);
	const checks = [];	// ファイル全体のハッシュ計算は重いので、全部をまとめて並列に行う
	for (const a of apps) {
		const name = a.displayName || a.appId || '（名称未設定）';
		const ma = manifest.apps.find((x) => x.appId === a.appId);
		for (const os of ['mac', 'win']) {
			const rec = ma && ma.latest ? ma.latest[os] : null;
			const cur = a[os];
			if (!!rec !== !!cur.url || (rec && (rec.sha256 !== cur.sha256 || rec.url !== cur.url))) {
				problems.push(`${name} ${os}: 生成後に内容が変わっています。生成し直してください`);
				continue;
			}
			if (cur.path && cur.url) {
				checks.push(invoke('file_info', {path: cur.path}).catch(() => null).then((info) => {
					if (!info) return `${name} ${os}: インストーラーを読めません（${cur.path}）`;
					if (info.sha256 !== cur.sha256 || info.size !== cur.size) {
						return `${name} ${os}: 選択後にインストーラーが作り直されています。「追加」で選び直して再アップロードし、生成し直してください`;
					}
					return null;
				}));
			}
		}
	}
	for (const msg of await Promise.all(checks)) if (msg) problems.push(msg);
	return problems;
}

function renderVerifyList(rows) {
	const ul = $('publishVerify');
	ul.textContent = '';
	for (const r of rows) {
		const li = document.createElement('li');
		li.innerHTML = `<span class="mark ${r.level}">${MARK[r.level]}</span><span></span>`;
		li.lastChild.textContent = r.text;
		ul.appendChild(li);
	}
}

// 公開した直後に、公開URLが実際に取れるか・サイズが記録と合うかを確かめる
async function verifyPublished(manifestBytesLen) {
	const manifest = JSON.parse(lastGenerateResult.manifestJson);
	const targets = [{label: 'manifest.json', url: genSettings.manifestUrl, size: manifestBytesLen},
		{label: 'manifest.json.sig', url: `${genSettings.manifestUrl}.sig`, size: 0}];
	for (const a of manifest.apps) {
		for (const os of ['mac', 'win']) {
			const art = a.latest && a.latest[os];
			if (art) targets.push({label: `${a.name} ${os}`, url: art.url, size: art.size});
		}
	}
	const results = await invoke('check_public_urls', {urls: targets.map((t) => t.url)});
	const rows = targets.map((t, i) => {
		const r = results[i];
		if (r.status !== 200) return {level: 'error', text: `${t.label}: 取得できません（HTTP ${r.status || '接続失敗'}）`};
		if (t.size && r.length && r.length !== t.size) {
			return {level: t.label === 'manifest.json' ? 'warn' : 'error', text: `${t.label}: サイズが記録と違います（実際 ${r.length} / 記録 ${t.size}）`};
		}
		return {level: 'ok', text: `${t.label}: 取得できました`};
	});
	renderVerifyList(rows);
	return rows;
}

$('btnPublishManifest').addEventListener('click', async () => {
	const status = $('publishStatus');
	if (!lastGenerateResult) { notify('先に「2. ランチャーを生成」を実行してください'); return; }
	publishing = true;
	$('btnPublishManifest').disabled = true;
	renderVerifyList([]);
	try {
		status.textContent = '公開前の確認中…';
		const problems = await problemsBeforePublish();
		if (problems.length > 0) {
			renderVerifyList(problems.map((text) => ({level: 'error', text})));
			status.textContent = '✗ 公開しませんでした（上の問題を直してください）';
			return;
		}

		status.textContent = 'アップロード中…';
		const config = r2CollectConfig();
		const manifestBytes = Array.from(new TextEncoder().encode(lastGenerateResult.manifestJson));
		await invoke('r2_upload_bytes', {config, bytes: manifestBytes, key: 'manifest.json'});
		// 署名はbase64のテキストのまま置く（ランチャーはテキストとして読んでbase64デコードする。
		// デコード済みの生バイトを置くと署名検証に失敗し、カードが「確認できません」になる）
		const sigBytes = Array.from(new TextEncoder().encode(lastGenerateResult.manifestSignatureB64));
		await invoke('r2_upload_bytes', {config, bytes: sigBytes, key: 'manifest.json.sig'});

		// 公開URLが実際に取れるかを確かめてから、取り消した版のインストーラーを消す
		// （公開に失敗しているときに旧版まで消すと、配布済みランチャーの更新が全滅するため）
		status.textContent = '公開URLを確認中…';
		const rows = await verifyPublished(manifestBytes.length);
		lastGenerateResult.verifyFailed = rows.some((r) => r.level === 'error');
		if (lastGenerateResult.verifyFailed) {
			status.textContent = '✗ 公開はしましたが、取得できないURLがあります（上を確認してください）。取り消した版のR2削除は見送りました';
			return;
		}

		// マニフェストから外したOSのインストーラーを、公開が済んだ今になって消す
		// （このマニフェストの生成後に取り消したものは、まだ参照されているので消さない）
		const removed = [];
		for (const a of apps) {
			const keep = [];
			for (const d of a.pendingDeletes || []) {
				if (a[d.os] && a[d.os].url) continue;	// 取り消し後に同じOSを上げ直した。新しいファイルを消さない
				if (d.seq > (lastGenerateResult.cancelSeq || 0)) { keep.push(d); continue; }
				try {
					const keys = await invoke('r2_delete_not_in', {config, prefix: d.prefix, keepKeys: []});
					removed.push(...keys);
				}
				catch (e) { keep.push(d); notify(`R2の削除に失敗（${d.prefix}）: ${e}`); }
			}
			a.pendingDeletes = keep;
			const node = appCardNodes.get(a.id);
			if (node) renderInstallers(a, node);
		}
		scheduleSaveState();
		lastGenerateResult.published = true;
		status.textContent = `✓ 公開しました。公開URLも確認できました${removed.length ? `（取り消した版のインストーラー${removed.length}件をR2から削除）` : ''}`;
	}
	catch (e) {
		status.textContent = `失敗: ${e}`;
	}
	finally {
		publishing = false;
		refreshMarks();
	}
});

$('btnR2Refresh').addEventListener('click', async () => {
	const tbody = $('r2List').querySelector('tbody');
	tbody.textContent = '';
	try {
		const config = r2CollectConfig();
		const objects = await invoke('r2_list_objects', {config, prefix: null});
		for (const obj of objects) {
			const tr = document.createElement('tr');
			const sizeMb = (obj.size / 1024 / 1024).toFixed(2);
			tr.innerHTML = `<td>${obj.key}</td><td>${sizeMb} MB</td><td>${obj.lastModified}</td><td></td>`;
			const delBtn = document.createElement('button');
			delBtn.type = 'button';
			delBtn.textContent = '削除';
			delBtn.addEventListener('click', async () => {
				if (!(await askYesNo(`${obj.key} を削除しますか？`))) return;
				await invoke('r2_delete_object', {config, key: obj.key});
				$('btnR2Refresh').click();
			});
			tr.lastElementChild.appendChild(delBtn);
			tbody.appendChild(tr);
		}
	}
	catch (e) {
		notify(`一覧取得に失敗: ${e}`);
	}
});

// --- 起動時の読み込み ---

async function loadInitialState() {
	const state = await invoke('load_gen_state').catch(() => null);
	if (state) {
		circle = state.circle || circle;
		genSettings = state.genSettings || genSettings;
		lastGenerateResult = state.lastGenerate || null;
		if (lastGenerateResult) { genDirty = true; $('generateLog').textContent = lastGenerateResult.logText || ''; }
		$('circleName').value = circle.name || '';
		$('circleSiteUrl').value = circle.siteUrl || '';
		$('circleSupportUrl').value = circle.supportUrl || '';
		$('circleEmail').value = circle.email || '';
		$('launcherName').value = genSettings.launcherName || '';
		$('manifestUrl').value = genSettings.manifestUrl || '';
		$('manualUrl').value = genSettings.manualUrl || '';
		$('launcherRepoUrl').value = genSettings.launcherRepoUrl || '';
		$('launcherVersion').value = genSettings.launcherVersion || '';
		$('volumeName').value = genSettings.volumeName || '';
		$('launcherIconPath').value = genSettings.launcherIconPath || '';

		for (const saved of state.apps || []) {
			for (const d of saved.pendingDeletes || []) cancelSeq = Math.max(cancelSeq, d.seq || 0);
			toInstallerList(saved);
			await syncLatest(saved);
			addAppCard(saved);
			appCounter = Math.max(appCounter, Number(String(saved.id).split('-')[1]) || 0);
		}
	}
	if (!genSettings.manualUrl) { genSettings.manualUrl = DEFAULT_MANUAL_URL; $('manualUrl').value = DEFAULT_MANUAL_URL; scheduleSaveState(); }
	genSettings.outputDir = await invoke('default_output_dir').catch(() => '');
	genDirty = true;
	if (apps.length === 0) { addAppCard(newApp()); selectApp(apps[0].id); }
	else selectApp(null);

	for (const [id, key] of [['circleName', 'name'], ['circleSiteUrl', 'siteUrl'], ['circleSupportUrl', 'supportUrl'], ['circleEmail', 'email']]) {
		$(id).addEventListener('input', () => { circle[key] = $(id).value; scheduleSaveState(); });
	}

	const r2config = await invoke('r2_load_config').catch(() => null);
	r2ApplyConfig(r2config);
	autofillManifestUrl(r2config);

	refreshMarks();

	for (const a of apps) await migrateChecksums(a, appCardNodes.get(a.id));

	try {
		$('signingPublicKey').value = await invoke('load_signing_public_key');
	}
	catch (e) {
		$('signingPublicKey').value = `（取得失敗: ${e}）`;
	}
}

loadInitialState();

// --- ドラッグ＆ドロップ ---
// Tauri（WebView）はドロップされたファイルのパスをDOMのdropイベントでは渡さないため、
// ウィンドウ側のonDragDropEventを使う。落とした位置は見ない（位置の単位や原点はOSごとに違う。tauri#10744）。
// フォルダ（.dmg/.exe以外）=プロジェクトフォルダ／.dmg/.exe=インストーラー一覧へ追加。
// 作品を開いていればそのカードに反映し、開いていなければプロジェクトフォルダから作品を作る
function openCard() {
	const node = appCardNodes.get(selectedAppId);
	// 別のタブ・工程を表示している間は、offsetParentがnullになる
	if (!node || node.offsetParent === null) return null;
	return {app: apps.find((a) => a.id === selectedAppId), node};
}

// 落としたプロジェクトフォルダの作品を開く。まだ無ければ追加する。プロジェクトでなければ作らない
async function openProject(path) {
	let app = apps.find((a) => a.projectFolder === path);
	if (!app) {
		const scan = await invoke('scan_project_folder', {path});
		if (!scan.appSlug) {
			await notify(`ゲームのプロジェクトフォルダではないため、作品を追加しません（package.json の name が読めません）：\n${path}`);
			return null;
		}
		app = newApp();
		addAppCard(app);
		await applyProjectFolder(app, appCardNodes.get(app.id), path);
		refreshMarks();
	}
	showTab('works');
	showStep('apps');
	selectApp(app.id);
	return {app, node: appCardNodes.get(app.id)};
}

window.__TAURI__.webviewWindow.getCurrentWebviewWindow().onDragDropEvent(async (event) => {
	const p = event.payload;
	const hit = openCard();
	document.querySelectorAll('.app-card.dragover').forEach((c) => c.classList.remove('dragover'));
	if (p.type === 'enter' || p.type === 'over') { hit?.node.classList.add('dragover'); return; }
	if (p.type !== 'drop') return;
	try {
		const isInstaller = (x) => /\.(dmg|exe)$/i.test(x);
		const folders = p.paths.filter((x) => !isInstaller(x));
		const installers = p.paths.filter(isInstaller);
		let target = hit;
		if (target) {
			if (folders.length > 0) await applyProjectFolder(target.app, target.node, folders[0]);
		}
		else {
			if (folders.length === 0) {
				notify('インストーラーは、作品を開いてからドロップしてください（プロジェクトフォルダを落とすと、作品を追加できます）。');
				return;
			}
			const opened = [];
			for (const path of folders) {
				const o = await openProject(path);
				if (o) opened.push(o);
			}
			if (installers.length > 0 && opened.length !== 1) {
				notify('インストーラーは追加していません。どの作品のものか分からないので、作品を開いてからドロップしてください。');
			}
			else target = opened[0];
		}
		if (target) await addInstallers(target.app, target.node, installers);
		scheduleSaveState();
	}
	catch (e) {
		notify(`ドロップの処理に失敗しました：${e}`);
	}
});


// --- 作品一覧と並べ替え ---
// ファイルのドロップ受け付け（onDragDropEvent）が有効な間、WindowsのWebView2ではHTML5のドラッグ＆ドロップが
// 使えないので、pointerイベントで並べ替える。appsの順が、左ペイン・ランチャーの表示順になる
let listSig = '';
let sorting = false;	// ドラッグ中は一覧を作り直さない
let suppressClick = false;	// ドラッグを終えたときのclickで作品を開かない

function renderAppList(statuses) {
	if (sorting) return;
	const rows = apps.map((a) => ({id: a.id, name: a.displayName || a.appId || '（未設定の作品）', icon: a.iconPngBase64 || '', level: statuses.get(a.id).level}));
	const sig = JSON.stringify(rows);
	if (sig === listSig) return;
	listSig = sig;
	const list = $('appList');
	list.textContent = '';
	for (const r of rows) {
		const li = document.createElement('li');
		li.dataset.appId = r.id;
		const b = document.createElement('button');
		b.type = 'button';
		b.className = 'appRow';
		const icon = document.createElement(r.icon ? 'img' : 'span');
		icon.className = 'appIcon';
		if (r.icon) { icon.src = `data:image/png;base64,${r.icon}`; icon.alt = ''; icon.draggable = false; }
		const name = document.createElement('span');
		name.className = 'appName';
		name.textContent = r.name;
		const mark = document.createElement('span');
		mark.className = 'mark';
		setMark(mark, r.level);
		b.append(icon, name, mark);
		b.addEventListener('click', () => { if (!suppressClick) selectApp(r.id); });
		b.addEventListener('pointerdown', (ev) => startSort(ev, li));
		li.appendChild(b);
		list.appendChild(li);
	}
}

function startSort(down, li) {
	if (down.button !== 0 || sorting) return;
	const list = $('appList');
	const move = (ev) => {
		if (!sorting && Math.abs(ev.clientY - down.clientY) < 5) return;
		sorting = true;
		li.classList.add('sorting');
		const before = [...list.children].find((x) => {
			if (x === li) return false;
			const r = x.getBoundingClientRect();
			return ev.clientY < r.top + r.height / 2;
		}) || null;
		if (li.nextElementSibling !== before) list.insertBefore(li, before);
	};
	const end = () => {
		window.removeEventListener('pointermove', move);
		window.removeEventListener('pointerup', end);
		window.removeEventListener('pointercancel', end);
		if (!sorting) return;
		sorting = false;
		li.classList.remove('sorting');
		suppressClick = true;
		setTimeout(() => { suppressClick = false; });
		const order = [...list.children].map((x) => x.dataset.appId);
		if (order.some((id, i) => apps[i].id !== id)) {
			apps = order.map((id) => apps.find((a) => a.id === id));
			scheduleSaveState();
		}
		listSig = '';
		refreshMarks();
	};
	window.addEventListener('pointermove', move);
	window.addEventListener('pointerup', end);
	window.addEventListener('pointercancel', end);
}

// --- 工程のマーク・左ペイン ---
// 右ペインには選択中の作品1件だけを出す。未選択（null）なら作品一覧を出す
let selectedAppId = null;
function selectApp(id) {
	selectedAppId = id;
	for (const [aid, node] of appCardNodes) node.classList.toggle('selected', aid === id);
	$('appListView').hidden = id !== null;
	const sel = apps.find((a) => a.id === id);
	if (sel) checkApp(sel);
	refreshMarks();
}

// 各工程の状態を ✓/⚠/✗/– で出し、「次にやること」を示す。状態は画面の値から毎回計算し直す
const MARK = {ok: '✓', warn: '⚠', error: '✗', none: '–'};
const RANK = {ok: 0, none: 1, warn: 2, error: 3};
const worst = (levels) => levels.reduce((w, l) => (RANK[l] > RANK[w] ? l : w), 'ok');

function appStatus(app) {
	const notes = [];
	const add = (level, text) => notes.push({level, text});
	if (!app.projectFolder) add('error', 'プロジェクトフォルダが未選択');
	else if (!app.appId) add('error', 'プロジェクトを読み込めていません（選び直してください）');
	for (const os of ['mac', 'win']) {
		if (app[os].path && !app[os].url) add('warn', `${os}の最新版がR2へ未アップロード`);
	}
	if (!app.mac.path && !app.win.path && !app.eventOnly) {
		add('warn', 'mac・winとも最新版が未登録');
	}
	if (app.mac.version && app.win.version && app.mac.version !== app.win.version) {
		add('warn', `macの版（${app.mac.version}）とwinの版（${app.win.version}）が違う`);
	}
	if ((app.legacyFiles || []).length && !(app.legacyAppName || '').trim()) add('warn', '旧版を追加しているが、旧版のインストール先名が未入力（旧版の確認は、生成するランチャーに入らない）');
	if (app.installers.length === 0 && !app.checksumSetting && !app.checksumInstaller) add('warn', 'インストーラーが未登録（購入者チェックが「確認が必要」になる）');
	// setting.snを抽出できず、インストーラー本体のチェックサムで代替した版（kind: 'fallback'）は、設計どおりの動作なので警告しない
	for (const text of fileChecks.get(app.id) || []) add('warn', text);
	// 基本チェック（元・暗号化・main.sn・バンドル・update一式）はShelf更新とパッチの共通の土台なので作品のマークにも出す。
	// パッチのR2公開（任意）は含めない
	const base = patchLevels.get(app.id);
	if (base && (base.level === 'error' || base.level === 'warn')) add('warn', `基本チェック: ${base.text}`);
	return {level: worst(notes.map((n) => n.level)), notes};
}

function generateChecks(appLevels) {
	const rows = [];
	const need = (ok, text) => rows.push(ok ? {level: 'ok', text: text.ok} : {level: 'error', text: text.ng, goto: 'settings'});
	need(!!circle.name, {ok: 'サークル名', ng: 'サークル名が未入力'});
	need(!!genSettings.launcherName, {ok: 'ランチャー名', ng: 'ランチャー名が未入力'});
	need(!!genSettings.manifestUrl, {ok: 'マニフェストURL', ng: 'マニフェストURLが未入力'});
	const lv = worst(appLevels);
	if (lv === 'error') rows.push({level: 'error', text: '作品に未完了の項目があります（左の「1. 作品」を確認）', step: 'apps'});
	else if (lv === 'warn') rows.push({level: 'warn', text: '作品に確認事項があります（左の「1. 作品」を確認）', step: 'apps'});
	else rows.push({level: 'ok', text: '作品'});
	if (lastGenerateResult && lastGenerateResult.stale) rows.push({level: 'warn', text: '前回の生成のあとに内容が変わっています。生成し直してください'});
	return rows.concat(unpublishedRows());
}

function publishChecks() {
	const rows = [];
	rows.push(r2Ready ? {level: 'ok', text: 'R2の認証情報'} : {level: 'error', text: 'R2の認証情報が未保存', goto: 'settings'});
	if (!lastGenerateResult) rows.push({level: 'error', text: 'ランチャーが未生成です', step: 'generate'});
	else if (lastGenerateResult.stale) rows.push({level: 'error', text: '生成のあとに内容が変わっています。生成し直してください', step: 'generate'});
	else rows.push({level: 'ok', text: '生成済みのマニフェスト'});
	return rows.concat(unpublishedRows());
}

function renderChecks(ul, rows) {
	const sig = JSON.stringify(rows);
	if (ul.dataset.sig === sig) return;
	ul.dataset.sig = sig;
	ul.textContent = '';
	for (const r of rows) {
		const li = document.createElement('li');
		li.innerHTML = `<span class="mark ${r.level}">${MARK[r.level]}</span><span></span>`;
		li.lastChild.textContent = r.text;
		if (r.goto || r.step) {
			const b = document.createElement('button');
			b.type = 'button';
			b.className = 'goto';
			b.textContent = r.goto ? '設定へ' : '開く';
			b.addEventListener('click', () => { if (r.goto) showTab(r.goto); else showStep(r.step); if (r.appId) selectApp(r.appId); });
			li.appendChild(b);
		}
		ul.appendChild(li);
	}
}

function showStep(step) {
	showTab('works');
	document.querySelectorAll('.stepNav > .navItem[data-step]').forEach((b) => b.classList.toggle('active', b.dataset.step === step));
	document.querySelectorAll('.stepPane').forEach((p) => p.classList.toggle('active', p.id === `pane-${step}`));
}
document.querySelectorAll('.stepNav > .navItem[data-step]').forEach((b) => b.addEventListener('click', () => {
	showStep(b.dataset.step);
	if (b.dataset.step === 'apps') selectApp(null);	// 「1. 作品」は一覧
}));

function setMark(el, level) {
	el.textContent = MARK[level];
	el.className = el.className.replace(/\b(ok|warn|error|none)\b/g, '').trim() + ` ${level}`;
}

let navSig = '';
function refreshMarks() {
	if (!$('navApps')) return;
	refreshGenStale();
	const statuses = new Map(apps.map((a) => [a.id, appStatus(a)]));
	const appLevels = [...statuses.values()].map((s) => s.level);

	// カード見出し・左ペインの作品行
	const sig = apps.map((a) => `${a.id}:${a.displayName}`).join('|');
	if (sig !== navSig) {
		navSig = sig;
		const nav = $('navApps');
		nav.textContent = '';
		for (const a of apps) {
			const b = document.createElement('button');
			b.type = 'button';
			b.className = 'navItem';
			b.dataset.appId = a.id;
			b.innerHTML = '<span class="mark"></span><span class="navTitle"></span>';
			b.addEventListener('click', () => {
				showStep('apps');
				selectApp(a.id);
			});
			nav.appendChild(b);
		}
	}
	for (const a of apps) {
		const st = statuses.get(a.id);
		const row = $('navApps').querySelector(`[data-app-id="${a.id}"]`);
		if (row) {
			setMark(row.querySelector('.mark'), st.level);
			row.querySelector('.navTitle').textContent = a.displayName || a.appId || '（未設定の作品）';
		}
		const node = appCardNodes.get(a.id);
		if (node) {
			setMark(node.querySelector('.appMark'), st.level);
			const first = st.notes.find((n) => n.level === st.level);
			node.querySelector('.appMarkNote').textContent = first ? `${first.text}${st.notes.length > 1 ? ` ほか${st.notes.length - 1}件` : ''}` : '';
			node.querySelector('.appMarkNote').title = st.notes.map((n) => `${MARK[n.level]} ${n.text}`).join('\n');
		}
	}

	const gRows = generateChecks(appLevels);
	renderChecks($('generateChecks'), gRows);
	const gBlocked = gRows.some((r) => r.level === 'error');
	$('btnGenerate').disabled = generating || gBlocked;

	const pRows = publishChecks();
	renderChecks($('publishChecks'), pRows);
	const pBlocked = pRows.some((r) => r.level === 'error');
	$('btnPublishManifest').disabled = publishing || pBlocked;

	const r = lastGenerateResult;
	const levels = {
		apps: worst(appLevels.length ? appLevels : ['none']),
		generate: gBlocked ? 'error' : !r ? 'none' : r.stale ? 'warn' : 'ok',
		publish: !r ? 'none' : r.stale ? 'warn' : r.verifyFailed ? 'error' : r.published ? 'ok' : 'none',
	};
	for (const [k, lv] of Object.entries(levels)) setMark(document.querySelector(`[data-mark="${k}"]`), lv);

	renderAppList(statuses);

	// 次にやること
	let hint = '✓ すべて完了しています';
	for (const row of $('navApps').children) row.classList.toggle('active', row.dataset.appId === selectedAppId && $('pane-apps').classList.contains('active'));
	const firstApp = apps.find((a) => statuses.get(a.id).level !== 'ok');
	if (firstApp) hint = `next: 作品「${firstApp.displayName || firstApp.appId || '未設定'}」— ${statuses.get(firstApp.id).notes[0].text}`;
	else if (levels.generate !== 'ok') hint = `next: ランチャーを生成${gBlocked ? '（' + gRows.find((x) => x.level === 'error').text + '）' : ''}`;
	else if (levels.publish !== 'ok') hint = r.verifyFailed ? 'next: 公開URLを確認（取得できないURLあり）' : 'next: マニフェストを公開';
	$('nextHint').textContent = hint;
}

// 状態は画面の値から計算するので、操作のあとと一定間隔で取り直す（軽い処理）
['input', 'change', 'click'].forEach((ev) => document.addEventListener(ev, () => setTimeout(refreshMarks, 50)));
setInterval(refreshMarks, 1500);

// --- 最新版インストーラーが古くなっていないかの軽いチェック ---
// 手元: ハッシュは重い（数百MBで数秒）ので、記録した更新時刻・サイズとの比較（stat）だけで見る。
//       更新時刻が未記録の古い記録に限り、一度だけハッシュで確かめて記録する。
// R2: 記録した公開URLをHEADで1回確かめる（取得できるか・サイズが記録と合うか）。
// 作品を選んだとき・インストーラーを選び直した/上げたとき・30秒おきに、選択中の作品だけ行う
async function refreshSummary(app) {
	if (!app.projectFolder) return;
	const scan = await invoke('scan_project_folder', {path: app.projectFolder}).catch(() => null);
	// package.jsonを読めないときは、前に読んだ説明を残す
	if (!scan || !scan.appSlug || scan.summary === app.summary) return;
	app.summary = scan.summary;
	const node = appCardNodes.get(app.id);
	if (node) node.querySelector('.summary').textContent = app.summary;
	scheduleSaveState();
}

const fileChecks = new Map();	// app.id -> 警告文の配列
const checking = new Set();
async function checkApp(app) {
	if (checking.has(app.id)) return;
	checking.add(app.id);
	try {
		await refreshSummary(app);
		const notes = [];
		const urls = [];
		const stale = (os) => notes.push(`${os}: 最新版インストーラーが選択後に作り直されている（「追加」で選び直して再アップロードが必要）`);
		for (const os of ['mac', 'win']) {
			const o = app[os];
			if (o.path) {
				const st = await invoke('file_stat', {path: o.path}).catch(() => null);
				if (!st) notes.push(`${os}: 選択したインストーラーが見つからない（${basename(o.path)}）`);
				else if (o.size && st.size !== o.size) stale(os);
				else if (o.mtimeMs && st.mtimeMs !== o.mtimeMs) stale(os);
				else if (!o.mtimeMs && o.sha256) {
					const info = await invoke('file_info', {path: o.path}).catch(() => null);
					if (info && info.sha256 !== o.sha256) stale(os);
					else if (info) {
						o.mtimeMs = info.mtimeMs;
						scheduleSaveState();
					}
				}
			}
			if (o.url) urls.push({os, o});
		}
		if (urls.length) {
			const res = await invoke('check_public_urls', {urls: urls.map((u) => u.o.url)}).catch(() => null);
			if (res) res.forEach((r, i) => {
				const {os, o} = urls[i];
				if (r.status !== 200) notes.push(`${os}: 公開URLが取得できない（HTTP ${r.status || '接続失敗'}）。R2へ上げ直してください`);
				else if (r.length && o.size && r.length !== o.size) notes.push(`${os}: R2上のサイズが記録と違う（R2 ${r.length} / 記録 ${o.size}）`);
			});
		}
		fileChecks.set(app.id, notes);
	}
	finally {
		checking.delete(app.id);
		refreshMarks();
	}
}
setInterval(() => { const a = apps.find((x) => x.id === selectedAppId); if (a) checkApp(a); }, 30000);

// 生成ツール自身の新しい版の通知（通知だけ。取得・実行はしない。失敗しても黙って無視する）
invoke('check_generator_update').then((u) => {
	if (!u) return;
	const n = $('updateNotice');
	n.hidden = false;
	n.textContent = `ランチャー生成ツールの新しい版 ${u.latest}（今は ${u.current}）があります。`;
	const a = document.createElement('button');
	a.type = 'button';
	a.textContent = 'リリースページを開く';
	a.addEventListener('click', () => invoke('open_url', {url: u.url}));
	n.append(' ', a);
}).catch((e) => console.warn('generator update check failed', e));
