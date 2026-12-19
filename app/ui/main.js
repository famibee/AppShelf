'use strict';

// カードUI本体。判定ロジックは全てRust側（shelf_core）にあり、ここは表示と
// ボタン操作の配線だけ（旧 patch_app/ui と同じ作り）。

const { invoke } = window.__TAURI__.core;

// WebView(macOSのWKWebView)ではwindow.alert/confirmが何も表示されず、confirmは常にfalseになる
// （wryが実装していない）。Tauriのダイアログプラグインで代替する。無ければ標準のalert/confirmに戻す
function notify(message) {
	const dlg = window.__TAURI__ && window.__TAURI__.dialog;
	if (dlg && dlg.message) return dlg.message(String(message), {title: 'ランチャー'});
	window.alert(message);
	return Promise.resolve();
}

async function askYesNo(message, okLabel, cancelLabel) {
	const dlg = window.__TAURI__ && window.__TAURI__.dialog;
	if (dlg && dlg.ask) return dlg.ask(String(message), {title: 'ランチャー', kind: 'info', okLabel, cancelLabel});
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

const STATUS_LABEL = {
	checking: '確認中…',
	upToDate: '✓ 最新です',
	updateAvailable: '更新あり',
	noUpdateForOs: 'このOS向けの更新なし',
	archMigration: '更新あり（移行）',
	legacyOwned: 'AIRNovel製の旧版を確認',
	notGenuine: '製品版を確認できません',
	needsConfirmation: '確認が必要',
	notInstalled: '',
	notInstalledEventOnly: 'イベント配布のみ',
	manifestError: '確認できません',
	manifestErrorInstalled: '確認できません',
};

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
const waiting = new Map();	// 順番待ちの appId -> その回の目印
let installQueue = Promise.resolve();	// インストーラーを同時に走らせないための順番
let manualUrl = '';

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
		notify(`起動できませんでした：${e}`);
		btn.disabled = false;
	}
}

// 自動で更新できなかったことを知らせ、ダウンロード先のフォルダを開けるようにする。
// フォルダのパスは長く、ダイアログでは途中で切れるので、文には入れない
async function notifyWithFolder(message) {
	if (!await askYesNo(message, 'フォルダを開く', '閉じる')) return;
	try {
		await invoke('open_download_folder');
	}
	catch (e) {
		await notify(`フォルダを開けませんでした：${e}`);
	}
}

// 更新は1つずつ処理する（回線とインストーラーが取り合うため）
async function updateCard(appId) {
	if (busy.has(appId)) return;
	busy.add(appId);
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
		await notify(`「${cards.get(appId).appName}」の更新に失敗しました：${failure}`);
	}
	else if (outcome.startsWith('openFailed:')) {
		await notifyWithFolder(`「${cards.get(appId).appName}」の更新に失敗しました：自動での更新ができず、取得したファイルも開けませんでした（${outcome.slice('openFailed:'.length)}）。セキュリティソフトが止めた可能性があります。`);
	}
	else if (outcome === 'downloadedOnly') {
		await notifyWithFolder('自動での更新ができなかったため、取得したファイルを開きました。表示されたインストーラーの指示に従ってください。インストーラーが表示されない場合は、セキュリティソフトが止めた可能性があります。');
	}
	busy.delete(appId);
	refreshNode(appId);
	return outcome;
}

function cancelUpdate(appId) {
	if (waiting.delete(appId)) {
		busy.delete(appId);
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
	btn.textContent = `${ids.length} 個の作品を更新`;
}

const toMB = (bytes) => Math.round(bytes / 1024 / 1024);

function showProgress({ appId, received, total }) {
	const node = cardNodes.get(appId);
	if (!node || !busy.has(appId)) return;
	const bar = node.querySelector('progress');
	let text = `ダウンロード中 ${toMB(received)} MB`;
	if (total > 0) {
		const percent = Math.min(100, Math.floor(received * 100 / total));
		bar.value = percent;
		text = percent < 100
			? `ダウンロード中 ${toMB(received)} MB / ${toMB(total)} MB · ${percent}%`
			: 'インストール中…';
		node.querySelector('.btnCancel').hidden = percent >= 100;
	}
	node.querySelector('.progressText').textContent = text;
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
			if (card.legacyVersion) versionEl.append(`旧版 v${card.legacyVersion} → 新版 `);
			versionEl.append(el('span', latest, 'versionNew'));
		}
		else if (card.legacyVersion) versionEl.append(`旧版 v${card.legacyVersion}`);
	}
	else if (LOCAL_INSTALL_STATES.has(card.status) && local) {
		versionEl.textContent = `v${local}`;
	}
	// このOS向けの配布物が無いときの「最新」は他OSの版なので出さない（誤解のもと）。
	// イベント配布のみの作品は配布物を持たないので、版は出す
	else if (latest && (card.hasArtifact || card.status === 'notInstalledEventOnly')) {
		versionEl.textContent = `最新: ${latest}`;
	}
}

function onOpenUrlClick(url) {
	return () => invoke('open_url', { url }).catch((e) => notify(`開けませんでした：${e}`));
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
				const reason = latestVersion ? 'このOS向けの最新版がないため、ここからは更新できません。'
					: unlisted ? '最新の配布情報にこの作品がないため、ここからは更新できません。'
						: '最新版の情報を取得できていません。「更新を確認」を押してから、もう一度インストーラーを選んでください。';
				await notify(`確認できました。ただし、${reason}`);
			}
			else if (await askWithIcon('確認できました。最新版に更新しますか？', '更新', 'キャンセル', cards.get(card.appId).iconPngBase64)) {
				await updateCard(card.appId);
			}
		}
		else {
			notify('選んだファイルは、このアプリの過去の正規版として確認できませんでした。');
		}
	}
	catch (e) {
		notify(`確認に失敗しました：${e}`);
	}
	finally {
		btn.disabled = false;
	}
}

function applyCard(node, card) {
	node.dataset.state = card.status;
	node.querySelector('.cardName').textContent = card.appName;

	renderVersion(node.querySelector('.cardVersion'), card);
	node.querySelector('.cardSummary').textContent = card.summary;

	const icon = node.querySelector('.cardIconImg');
	if (card.iconPngBase64) {
		icon.src = `data:image/png;base64,${card.iconPngBase64}`;
		icon.hidden = false;
	}

	const updating = busy.has(card.appId);
	const progress = node.querySelector('.cardProgress');
	const progressText = node.querySelector('.progressText');
	const queued = waiting.has(card.appId);
	if (updating && (queued || progress.hidden || progressText.textContent === '順番待ち…')) {
		progressText.textContent = queued ? '順番待ち…' : '準備中…';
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
		? (card.latestVersion ? '（このOS向けの新版なし）' : card.unlisted ? '（新版の配布情報なし）' : '（新版の情報を取得できません）') : '';
	badge.textContent = updating ? '更新中…' : card.unlisted && card.status.startsWith('manifestError')
		? '配布情報がありません' : (STATUS_LABEL[card.status] ?? '') + legacyNote;
	badge.className = `statusBadge ${BADGE_CLASS[card.status] ?? ''}`;

	const actions = node.querySelector('.cardActions');
	actions.textContent = '';
	if (updating) return;

	if (CAN_LAUNCH_STATES.has(card.status)) {
		actions.appendChild(makeButton('起動', (e) => onLaunchClick(card, e.target)));
	}
	if (card.status === 'updateAvailable' || card.status === 'archMigration') {
		actions.appendChild(makeButton('更新', () => updateCard(card.appId), 'btnPrimary'));
	}
	if (card.status === 'legacyOwned') {
		if (card.hasArtifact) actions.appendChild(makeButton('新版を入手', () => updateCard(card.appId), 'btnPrimary'));
		else if (!card.latestVersion && !card.unlisted) {
			actions.appendChild(makeButton('再試行', () => invoke('refresh').catch((e) => notify(`再試行に失敗：${e}`))));
		}
	}
	if (card.status === 'needsConfirmation') {
		actions.appendChild(makeButton('当時のインストーラーを選ぶ', (e) => onPickLegacyInstallerClick(card, e.target), 'btnPrimary'));
	}
	// 製品版と確かめられないときは、入手先と説明への出口を出す
	if (card.status === 'notGenuine' || card.status === 'needsConfirmation') {
		if (card.storeUrl) actions.appendChild(makeButton(card.storeLabel || '購入先を開く', onOpenUrlClick(card.storeUrl)));
		if (manualUrl) actions.appendChild(makeButton('詳しく見る', onOpenUrlClick(manualUrl)));
	}
	if (card.status === 'notInstalled' && card.storeUrl) {
		actions.appendChild(makeButton(card.storeLabel || '配布サイトを開く', onOpenUrlClick(card.storeUrl)));
	}
	if (!card.unlisted && (card.status === 'manifestError' || card.status === 'manifestErrorInstalled')) {
		actions.appendChild(makeButton('再試行', () => invoke('refresh').catch((e) => notify(`再試行に失敗：${e}`))));
	}
}

function renderCard(card) {
	const tmpl = $('tmplCard');
	const node = tmpl.content.firstElementChild.cloneNode(true);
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

function renderCircleFooter(view) {
	if (!view.circleName) return;
	$('circleFooter').hidden = false;
	$('circleName').textContent = view.circleName;

	const links = [];
	if (view.circleSiteUrl) links.push(['公式サイト', view.circleSiteUrl]);
	if (view.circleSupportUrl) links.push(['不具合の報告', view.circleSupportUrl]);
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
		$('emptyNotice').textContent = `起動時の読み込みに失敗しました：${e}`;
		return;
	}

	$('launcherName').textContent = view.launcherName || 'ランチャー';
	manualUrl = view.manualUrl || '';
	$('btnManual').addEventListener('click', () => invoke('open_url', { url: view.manualUrl }));
	renderCircleFooter(view);

	if (view.cards.length === 0) {
		$('emptyNotice').hidden = false;
		return;
	}
	for (const card of view.cards) placeCard(card);

	// ランチャー自身の更新（配布先が設定されているときだけ動く。更新したら再起動する）
	invoke('launcher_self_update').catch((e) => {
		$('selfUpdateNotice').hidden = false;
		$('selfUpdateNotice').textContent = `ランチャー自身の更新に失敗しました：${e}`;
	});

	// 起動直後にキャッシュを先に出し、裏でマニフェストを取り直す（オフラインでも画面が出る）
	invoke('refresh').catch((e) => console.warn('refresh failed', e));
}

listen('card-changed', (e) => placeCard(e.payload));
listen('circle-changed', (e) => renderCircleFooter(e.payload));
listen('download-progress', (e) => showProgress(e.payload));
listen('launcher-updating', (e) => {
	const n = $('selfUpdateNotice');
	n.hidden = false;
	n.textContent = `ランチャーの新しい版（${e.payload}）を取得しています。終わると自動で再起動します…`;
});

$('btnUpdateAll').addEventListener('click', async () => {
	for (const appId of updatableIds()) {
		// 待っている間にカードから個別に更新された作品は飛ばす
		if (updatableIds().includes(appId)) await updateCard(appId);
	}
});

$('btnRefresh').addEventListener('click', () => {
	$('btnRefresh').disabled = true;
	invoke('refresh')
		.catch((e) => notify(`更新確認に失敗しました：${e}`))
		.finally(() => { $('btnRefresh').disabled = false; });
});

loadInitialView();
