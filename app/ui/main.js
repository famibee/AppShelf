'use strict';

// カードUI本体。判定ロジックは全てRust側（shelf_core）にあり、ここは表示と
// ボタン操作の配線だけ（旧 patch_app/ui と同じ作り）。

const { invoke } = window.__TAURI__.core;

// WebView(macOSのWKWebView)ではwindow.alert/confirmが何も表示されず、confirmは常にfalseになる
// （wryが実装していない）。Tauriのダイアログプラグインで代替する。無ければ標準のalert/confirmに戻す
// 失敗の通知は kind を 'error' にする（既定の 'info' だと、エラーなのに青い i のアイコンが出る）
function notify(message, kind = 'error') {
	const dlg = window.__TAURI__ && window.__TAURI__.dialog;
	if (dlg && dlg.message) return dlg.message(String(message), {title: t('title'), kind});
	window.alert(message);
	return Promise.resolve();
}

async function askYesNo(message, okLabel, cancelLabel) {
	const dlg = window.__TAURI__ && window.__TAURI__.dialog;
	if (dlg && dlg.ask) return dlg.ask(String(message), {title: t('title'), kind: 'info', okLabel, cancelLabel});
	return window.confirm(message);
}

// 作品のアイコンを添えた確認。<dialog> で出す（Esc・「キャンセル」は false）
function askWithIcon(message, okLabel, cancelLabel, iconPngBase64) {
	const dlg = document.getElementById('confirmDialog');
	const icon = document.getElementById('confirmIcon');
	icon.hidden = !iconPngBase64;
	if (iconPngBase64) icon.src = `data:image/png;base64,${iconPngBase64}`;
	document.getElementById('confirmMessage').textContent = message;
	document.getElementById('confirmOk').textContent = okLabel;
	document.getElementById('confirmCancel').textContent = cancelLabel;
	dlg.returnValue = 'cancel';
	return new Promise((resolve) => {
		dlg.addEventListener('close', () => resolve(dlg.returnValue === 'ok'), { once: true });
		dlg.showModal();
	});
}
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);

// 状態のコード（Rust の status）→ 辞書のキー。表示のたびに、いまの言語で引く
const STATUS_KEY = {
	checking: 'status.checking',
	upToDate: 'status.upToDate',
	updateAvailable: 'status.updateAvailable',
	noUpdateForOs: 'status.noUpdateForOs',
	archMigration: 'status.archMigration',
	legacyOwned: 'status.legacyOwned',
	notGenuine: 'status.notGenuine',
	needsConfirmation: 'status.needsConfirmation',
	notInstalledEventOnly: 'status.notInstalledEventOnly',
	manifestError: 'status.manifestError',
	manifestErrorInstalled: 'status.manifestError',
};
const statusLabel = (status) => STATUS_KEY[status] ? t(STATUS_KEY[status]) : '';

const BADGE_CLASS = {
	upToDate: 'badge-ok',
	updateAvailable: 'badge-warn',
	archMigration: 'badge-warn',
	legacyOwned: 'badge-warn',
	noUpdateForOs: 'badge-muted',
	notGenuine: 'badge-error',
	needsConfirmation: 'badge-error',
	manifestError: 'badge-error',
	manifestErrorInstalled: 'badge-error',
};

// 上段（何らかのローカルインストールを検出できている）に出す状態。
// needsConfirmationも「フォルダは見つかったが中身を自動検証できない」だけなので上段に出す
const LOCAL_INSTALL_STATES = new Set([
	'upToDate', 'updateAvailable', 'archMigration', 'noUpdateForOs', 'notGenuine', 'needsConfirmation', 'manifestErrorInstalled',
]);

// 「起動」ボタンを出す状態。正規の版か確かめられなくても起動は妨げない
const CAN_LAUNCH_STATES = LOCAL_INSTALL_STATES;

const cardNodes = new Map();	// appId -> カードのDOMノード
const cards = new Map();	// appId -> 最新のカード情報
const busy = new Set();	// 更新処理中（順番待ちを含む）の appId
const lastProgress = new Map();	// appId → 直近の取得の進捗（言語を切り替えたとき、文言を作り直すため）
let selfUpdateNote = null;	// ランチャー自身の更新の通知 {key, args}（同上）
const waiting = new Map();	// 順番待ちの appId -> その回の目印
let installQueue = Promise.resolve();	// インストーラーを同時に走らせないための順番
let manualUrl = '';
let launcherNameFromConfig = '';
let launcherVersionFromConfig = '';
let circleView = null;	// 言語を切り替えたときにフッターを作り直すため

function el(tag, text, className) {
	const node = document.createElement(tag);
	if (text != null) node.textContent = text;
	if (className) node.className = className;
	return node;
}

function makeButton(label, handler, className = 'btnAction') {
	const btn = el('button', label, className);
	btn.type = 'button';
	btn.addEventListener('click', handler);
	return btn;
}

async function onLaunchClick(card, btn) {
	btn.disabled = true;
	try {
		await invoke('launch_app', { appId: card.appId });
	}
	catch (e) {
		notify(t('msg.launchFailed', {e}));
		btn.disabled = false;
	}
}

// 自動で更新できなかったことを知らせ、ダウンロード先のフォルダを開けるようにする。
// フォルダのパスは長く、ダイアログでは途中で切れるので、文には入れない
async function notifyWithFolder(message) {
	if (!await askYesNo(message, t('act.openFolder'), t('act.close'))) return;
	try {
		await invoke('open_download_folder');
	}
	catch (e) {
		await notify(t('msg.folderFailed', {e}));
	}
}

// 更新は1つずつ処理する（回線とインストーラーが取り合うため）
async function updateCard(appId) {
	if (busy.has(appId)) return;
	busy.add(appId);
	lastProgress.delete(appId);
	const token = {};
	waiting.set(appId, token);
	const turn = installQueue;
	let release;
	installQueue = new Promise((resolve) => { release = resolve; });
	refreshNode(appId);

	let outcome, failure;
	try {
		await turn;
		if (waiting.get(appId) !== token) return 'cancelled';	// 順番待ちの間に取り消された
		waiting.delete(appId);
		refreshNode(appId);
		outcome = await invoke('install_update', { appId });
	}
	catch (e) {
		failure = e;
	}
	finally {
		release();	// ダイアログを閉じるのを待たずに次へ進める
	}

	if (failure !== undefined) {
		await notify(t('msg.updateFailed', {name: cards.get(appId).appName, e: failure}));
	}
	else if (outcome.startsWith('openFailed:')) {
		await notifyWithFolder(t('msg.openFailed', {name: cards.get(appId).appName, e: outcome.slice('openFailed:'.length)}));
	}
	else if (outcome === 'downloadedOnly') {
		await notifyWithFolder(t('msg.downloadedOnly'));
	}
	busy.delete(appId);
	lastProgress.delete(appId);
	refreshNode(appId);
	return outcome;
}

function cancelUpdate(appId) {
	if (waiting.delete(appId)) {
		busy.delete(appId);
		lastProgress.delete(appId);
		refreshNode(appId);
	}
	else invoke('cancel_download', { appId });
}

function refreshNode(appId) {
	applyCard(cardNodes.get(appId), cards.get(appId));
	renderUpdateAll();
}

const UPDATABLE_STATES = new Set(['updateAvailable', 'archMigration']);

function updatableIds() {
	return [...cards.values()].filter((c) => UPDATABLE_STATES.has(c.status)).map((c) => c.appId);
}

function renderUpdateAll() {
	const ids = updatableIds();
	const btn = $('btnUpdateAll');
	btn.hidden = ids.length === 0;
	btn.disabled = busy.size > 0;
	btn.textContent = t('act.updateAll', {n: ids.length});
}

const toMB = (bytes) => Math.round(bytes / 1024 / 1024);

// ランチャー自身の更新の通知。言語を切り替えたとき作り直せるよう、キーと引数を覚えておく
function showSelfUpdateNote(key, args) {
	selfUpdateNote = {key, args};
	const n = $('selfUpdateNotice');
	n.hidden = false;
	n.textContent = t(key, args);
}

function showProgress(payload) {
	const { appId, received, total } = payload;
	const node = cardNodes.get(appId);
	if (!node || !busy.has(appId)) return;
	lastProgress.set(appId, payload);
	const bar = node.querySelector('progress');
	let text = t('prog.downloading', {mb: toMB(received)});
	if (total > 0) {
		const percent = Math.min(100, Math.floor(received * 100 / total));
		bar.value = percent;
		text = percent < 100
			? t('prog.downloadingTotal', {mb: toMB(received), total: toMB(total), percent})
			: t('prog.installing');
		node.querySelector('.btnCancel').hidden = percent >= 100;
	}
	node.querySelector('.progressText').textContent = text;
	// 取得が始まったので、順番待ちの印は外す（残すと、あとの applyCard が「準備中」に戻してしまう）
	node.querySelector('.cardProgress').dataset.queued = '';
}

// 版の表記。更新があれば「手元の版 → 最新の版」にする
function renderVersion(versionEl, card) {
	versionEl.textContent = '';
	const { installedVersion: local, latestVersion: latest } = card;
	// 確認が必要な作品も、このOS向けの配布物があれば同じ表記にする
	const updatable = UPDATABLE_STATES.has(card.status) || (card.status === 'needsConfirmation' && card.hasArtifact && card.latestIsNewer);
	if (updatable && local && latest && local !== latest) {
		versionEl.append(`${local} → `, el('span', latest, 'versionNew'));
	}
	else if (card.status === 'legacyOwned') {
		// 旧版は別のアプリとして残る（上書きしない）。新版を入手できることを、版つきで見せる
		if (latest && card.hasArtifact) {
			if (card.legacyVersion) versionEl.append(t('ver.legacyToNew', {legacy: card.legacyVersion}));
			versionEl.append(el('span', latest, 'versionNew'));
		}
		else if (card.legacyVersion) versionEl.append(t('ver.legacy', {legacy: card.legacyVersion}));
	}
	else if (LOCAL_INSTALL_STATES.has(card.status) && local) {
		versionEl.textContent = `v${local}`;
	}
	// このOS向けの配布物が無いときの「最新」は他OSの版なので出さない（誤解のもと）。
	// イベント配布のみの作品は配布物を持たないので、版は出す
	else if (latest && (card.hasArtifact || card.status === 'notInstalledEventOnly')) {
		versionEl.textContent = t('ver.latest', {v: latest});
	}
}

// 配布元の既定のマニュアル（docs/player-manual.md）は、選んだ言語の翻訳版（player-manual.<言語>.md）を開く。
// サークルが別のURLを指定しているときは、そのまま開く。日本語は元のまま
function localizedManualUrl(url) {
	if (!url || i18n.lang === 'ja') return url;
	return url.replace(/\/player-manual\.md(?=$|[?#])/, `/player-manual.${i18n.lang}.md`);
}

function onOpenUrlClick(url) {
	return () => invoke('open_url', { url }).catch((e) => notify(t('msg.openUrlFailed', {e})));
}

async function onPickLegacyInstallerClick(card, btn) {
	btn.disabled = true;
	try {
		const result = await invoke('pick_legacy_installer', { appId: card.appId });
		if (result === 'cancelled') { /* 何もしない */ }
		else if (result === 'confirmed') {
			// 確認結果は保存しない。この場で更新するかを聞くだけ
			const { hasArtifact, latestVersion, unlisted } = cards.get(card.appId);
			if (!hasArtifact) {
				const reason = latestVersion ? t('msg.reason.noOs')
					: unlisted ? t('msg.reason.unlisted')
						: t('msg.reason.noInfo');
				await notify(t('msg.confirmedBut', {reason}), 'info');
			}
			else if (await askWithIcon(t('msg.askUpdate'), t('act.update'), t('btn.cancel'), cards.get(card.appId).iconPngBase64)) {
				await updateCard(card.appId);
			}
		}
		else {
			notify(t('msg.notMatched'), 'info');
		}
	}
	catch (e) {
		notify(t('msg.verifyFailed', {e}));
	}
	finally {
		btn.disabled = false;
	}
}

function applyCard(node, card) {
	node.dataset.state = card.status;
	node.querySelector('.cardName').textContent = card.appName;

	renderVersion(node.querySelector('.cardVersion'), card);
	const summaryEl = node.querySelector('.cardSummary');
	summaryEl.textContent = card.summary;
	// 作品の説明は制作者が書いた文字列（言語が画面と違うことがある）なので、向きは文字から決める
	summaryEl.dir = 'auto';

	const icon = node.querySelector('.cardIconImg');
	if (card.iconPngBase64) {
		icon.src = `data:image/png;base64,${card.iconPngBase64}`;
		icon.hidden = false;
	}

	const updating = busy.has(card.appId);
	const progress = node.querySelector('.cardProgress');
	const progressText = node.querySelector('.progressText');
	const queued = waiting.has(card.appId);
	if (updating && (queued || progress.hidden || progress.dataset.queued === '1')) {
		progressText.textContent = queued ? t('prog.queued') : t('prog.preparing');
		// 順番待ちかどうかは、表示した文字でなく印で覚える（言語を切り替えると文字が変わるため）
		progress.dataset.queued = queued ? '1' : '';
		node.querySelector('progress').removeAttribute('value');
		node.querySelector('.btnCancel').hidden = false;
	}
	progress.hidden = !updating;
	const cancelBtn = node.querySelector('.btnCancel');
	cancelBtn.onclick = () => {
		cancelBtn.disabled = true;
		cancelUpdate(card.appId);
	};
	if (!updating) cancelBtn.disabled = false;

	const badge = node.querySelector('.statusBadge');
	// 旧版を確認できても、新版の配布情報が取れない・このOS向けが無いときは、その旨を添える
	const legacyNote = card.status === 'legacyOwned' && !card.hasArtifact
		? t(card.latestVersion ? 'note.legacy.noOs' : card.unlisted ? 'note.legacy.unlisted' : 'note.legacy.noInfo') : '';
	badge.textContent = updating ? t('status.updating') : card.unlisted && card.status.startsWith('manifestError')
		? t('status.noDist') : statusLabel(card.status) + legacyNote;
	badge.className = `statusBadge ${BADGE_CLASS[card.status] ?? ''}`;

	const actions = node.querySelector('.cardActions');
	actions.textContent = '';
	if (updating) return;

	if (CAN_LAUNCH_STATES.has(card.status)) {
		actions.appendChild(makeButton(t('act.launch'), (e) => onLaunchClick(card, e.target)));
	}
	if (card.status === 'updateAvailable' || card.status === 'archMigration') {
		actions.appendChild(makeButton(t('act.update'), () => updateCard(card.appId), 'btnPrimary'));
	}
	if (card.status === 'legacyOwned') {
		if (card.hasArtifact) actions.appendChild(makeButton(t('act.getNew'), () => updateCard(card.appId), 'btnPrimary'));
		else if (!card.latestVersion && !card.unlisted) {
			actions.appendChild(makeButton(t('act.retry'), () => invoke('refresh').catch((e) => notify(t('msg.retryFailed', {e})))));
		}
	}
	if (card.status === 'needsConfirmation') {
		actions.appendChild(makeButton(t('act.pickInstaller'), (e) => onPickLegacyInstallerClick(card, e.target), 'btnPrimary'));
	}
	// 製品版と確かめられないときは、入手先と説明への出口を出す
	if (card.status === 'notGenuine' || card.status === 'needsConfirmation') {
		if (card.storeUrl) actions.appendChild(makeButton(card.storeLabel || t('act.openStore'), onOpenUrlClick(card.storeUrl)));
		if (manualUrl) actions.appendChild(makeButton(t('act.details'), () => onOpenUrlClick(localizedManualUrl(manualUrl))()));
	}
	if (card.status === 'notInstalled' && card.storeUrl) {
		actions.appendChild(makeButton(card.storeLabel || t('act.openSite'), onOpenUrlClick(card.storeUrl)));
	}
	if (!card.unlisted && (card.status === 'manifestError' || card.status === 'manifestErrorInstalled')) {
		actions.appendChild(makeButton(t('act.retry'), () => invoke('refresh').catch((e) => notify(t('msg.retryFailed', {e})))));
	}
}

function renderCard(card) {
	const tmpl = $('tmplCard');
	const node = tmpl.content.firstElementChild.cloneNode(true);
	i18n.translateTree(node);
	applyCard(node, card);
	return node;
}

function placeCard(card) {
	// 旧版を確認できた作品は、新版を入手できる案内なので、薄く表示する下段には置かない
	const installed = LOCAL_INSTALL_STATES.has(card.status) || card.status === 'legacyOwned';
	const container = installed ? $('installedCards') : $('notInstalledCards');

	cards.set(card.appId, card);
	let node = cardNodes.get(card.appId);
	if (node) {
		applyCard(node, card);
		if (node.parentElement !== container) container.appendChild(node);
	}
	else {
		node = renderCard(card);
		cardNodes.set(card.appId, node);
		container.appendChild(node);
	}
	for (const [s, c] of [['installedSection', 'installedCards'], ['notInstalledSection', 'notInstalledCards']]) {
		$(s).hidden = $(c).children.length === 0;
	}
	renderUpdateAll();
}

function showLauncherName() {
	// 見出しの横に、ランチャーの版を小さく添える（自己更新で版が上がったかが、見て分かる）
	const h = $('launcherName');
	h.textContent = launcherNameFromConfig || t('title');
	if (launcherVersionFromConfig) h.append(' ', el('span', `v${launcherVersionFromConfig}`, 'launcherVersion'));
}

function renderCircleFooter(view) {
	circleView = view;
	if (!view.circleName) return;
	$('circleFooter').hidden = false;
	$('circleName').textContent = view.circleName;

	const links = [];
	if (view.circleSiteUrl) links.push([t('link.official'), view.circleSiteUrl]);
	if (view.circleSupportUrl) links.push([t('link.support'), view.circleSupportUrl]);
	if (view.circleEmail) links.push([view.circleEmail, `mailto:${view.circleEmail}`]);

	const nav = $('circleLinks');
	nav.textContent = '';
	for (const [label, url] of links) {
		const a = el('a', label);
		a.href = '#';
		a.addEventListener('click', (e) => { e.preventDefault(); invoke('open_url', { url }); });
		nav.appendChild(a);
	}
}

async function loadInitialView() {
	let view;
	try {
		view = await invoke('initial_view');
	}
	catch (e) {
		$('emptyNotice').hidden = false;
		// 失敗の理由を出すので、言語を切り替えても定型文に書き換えられないよう data-i18n を外す
		$('emptyNotice').removeAttribute('data-i18n');
		$('emptyNotice').textContent = t('msg.initFailed', {e});
		return;
	}

	launcherNameFromConfig = view.launcherName || '';
	launcherVersionFromConfig = view.launcherVersion || '';
	showLauncherName();
	manualUrl = view.manualUrl || '';
	$('btnManual').addEventListener('click', () => invoke('open_url', { url: localizedManualUrl(view.manualUrl) }));
	renderCircleFooter(view);

	if (view.cards.length === 0) {
		$('emptyNotice').hidden = false;
		return;
	}
	for (const card of view.cards) placeCard(card);

	// ランチャー自身の更新（配布先が設定されているときだけ動く。更新したら再起動する）
	invoke('launcher_self_update').catch((e) => showSelfUpdateNote('msg.selfUpdateFailed', {e}));

	// 起動直後にキャッシュを先に出し、裏でマニフェストを取り直す（オフラインでも画面が出る）
	invoke('refresh').catch((e) => console.warn('refresh failed', e));
}

listen('card-changed', (e) => placeCard(e.payload));
listen('circle-changed', (e) => renderCircleFooter(e.payload));
listen('download-progress', (e) => showProgress(e.payload));
listen('launcher-updating', (e) => showSelfUpdateNote('msg.selfUpdating', {v: e.payload}));

$('btnUpdateAll').addEventListener('click', async () => {
	for (const appId of updatableIds()) {
		// 待っている間にカードから個別に更新された作品は飛ばす
		if (updatableIds().includes(appId)) await updateCard(appId);
	}
});

$('btnRefresh').addEventListener('click', () => {
	$('btnRefresh').disabled = true;
	invoke('refresh')
		.catch((e) => notify(t('msg.refreshFailed', {e})))
		.finally(() => { $('btnRefresh').disabled = false; });
});

// 言語の切り替え。選択肢は「OS の言語に従う」（既定）と、各言語の自分の表記の名前
const langSelect = $('langSelect');

function buildLangSelect() {
	langSelect.textContent = '';
	langSelect.appendChild(new Option(t('lang.auto'), 'auto'));
	for (const l of I18N_LANGS) langSelect.appendChild(new Option(l.name, l.code));
	langSelect.value = i18n.choice;
}

// 言語を切り替えたとき、すでに出ている文字を作り直す
function rerenderForLanguage() {
	buildLangSelect();
	showLauncherName();
	for (const [appId, node] of cardNodes) {
		i18n.translateTree(node);
		applyCard(node, cards.get(appId));
	}
	renderUpdateAll();
	if (circleView) renderCircleFooter(circleView);
	if (selfUpdateNote) showSelfUpdateNote(selfUpdateNote.key, selfUpdateNote.args);
	// 取得中の文言も、直近の進捗から作り直す（applyCard が「準備中」に戻した分も、ここで上書きする）
	for (const p of lastProgress.values()) showProgress(p);
}

langSelect.addEventListener('change', () => i18n.setChoice(langSelect.value));
i18n.onChange(rerenderForLanguage);
i18n.init();
buildLangSelect();
showLauncherName();

loadInitialView();
