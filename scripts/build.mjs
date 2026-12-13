// ビルド。配るものは dist-local/ へコピーする。
// 使い方: bun scripts/build.mjs launcher|stubs|generator
//         （package.json の build:launcher / build:stubs / build:generator から呼ぶ）
// launcher  = ランチャー本体（app/）の単体ビルド。動作確認用
// stubs     = 生成ツールに同梱するランチャー本体を target/stubs/ に作る
// generator = stubs のあと、配布用の生成ツール（gen/）をビルドする
//
// Win 向けの本体はクロスコンパイルできない。mac では、Windows でビルドした exe を
// gen/prebuilt/x86_64-pc-windows-msvc/shelf.exe に置いておくと同梱される。
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, readFileSync, readdirSync, existsSync, rmSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { homedir } from 'node:os';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const role = process.argv[2];
if (!['launcher', 'stubs', 'generator'].includes(role)) {
	console.error('launcher（ランチャー本体）・stubs（同梱する本体）・generator（生成ツール）のどれかを指定してください');
	process.exit(1);
}

const isMac = process.platform === 'darwin';
const isWin = process.platform === 'win32';
if (!isMac && !isWin) {
	console.error('mac か Windows で実行してください');
	process.exit(1);
}

// rustup版を優先する（Homebrew版がPATHで勝つ罠。macのみ。Winはrustupだけのはず）
const env = { ...process.env };
// ~/.cargo/bin が無い環境（GitHub Actions の mac など）では、PATH の rustc をそのまま使う
const cargoBin = join(homedir(), '.cargo', 'bin');
if (isMac && existsSync(join(cargoBin, 'rustc'))) {
	env.PATH = `${cargoBin}:${env.PATH}`;
	env.RUSTC = join(cargoBin, 'rustc');
}

const releaseDir = isMac
	? join(root, 'target', 'universal-apple-darwin', 'release')
	: join(root, 'target', 'release');
const out = join(root, 'dist-local');
const stubs = join(root, 'target', 'stubs');	// Syncthing の対象外

function run(cmd, args, options = {}) {
	const r = spawnSync(cmd, args, { env, stdio: 'inherit', ...options });
	if (r.status !== 0) process.exit(r.status ?? 1);
}

function tauriBuild(dir, extra = []) {
	// CLI の JS を、このスクリプトを動かしている実行系（bun）で直接起動する。node_modules/.bin の中身は、OSと入れ方（npm・bun）で違う
	const cli = join(root, 'node_modules', '@tauri-apps', 'cli', 'tauri.js');
	const args = [cli, 'build', ...(isMac ? ['--target', 'universal-apple-darwin'] : []), ...extra];
	run(process.execPath, args, { cwd: join(root, dir) });
}

// dir 内で suffix に合うファイルを、name にして dist-local/ へコピーする
function publish(dir, suffix, name) {
	const found = existsSync(dir) ? readdirSync(dir).filter((f) => f.endsWith(suffix)) : [];
	if (found.length === 0) {
		console.error(`成果物が見つかりません: ${join(dir, `*${suffix}`)}`);
		process.exit(1);
	}
	mkdirSync(out, { recursive: true });
	// 版を上げる前の古いファイルが残っていても、いちばん新しい版を取る
	found.sort((a, b) => a.localeCompare(b, undefined, { numeric: true }));
	copyFileSync(join(dir, found.at(-1)), join(out, name));
	console.log(`出力: ${join(out, name)}`);
}

function buildStubs() {
	mkdirSync(stubs, { recursive: true });
	const winStub = join(stubs, 'launcher-win.exe');
	const zip = join(stubs, 'launcher-mac.zip');
	// 古いものを同梱しない
	rmSync(winStub, { force: true });
	rmSync(zip, { force: true });
	if (isMac) {
		tauriBuild('app', ['--bundles', 'app']);
		run('/usr/bin/ditto', ['-c', '-k', '--keepParent', join(releaseDir, 'bundle', 'macos', 'Shelf.app'), zip]);
		const prebuilt = join(root, 'gen', 'prebuilt', 'x86_64-pc-windows-msvc', 'shelf.exe');
		if (existsSync(prebuilt)) copyFileSync(prebuilt, winStub);
		else console.warn(`Win 向けの本体が無いので、同梱しません: ${prebuilt}`);
	} else {
		tauriBuild('app', ['--no-bundle']);
		copyFileSync(join(releaseDir, 'shelf.exe'), winStub);
	}
}

if (role === 'launcher') {
	tauriBuild('app');
	if (isMac) publish(join(releaseDir, 'bundle', 'dmg'), '_universal.dmg', 'launcher-stub_universal.dmg');
	else publish(releaseDir, 'shelf.exe', 'shelf.exe');
} else {
	buildStubs();
	if (role === 'generator') {
		tauriBuild('gen');
		const { version } = JSON.parse(readFileSync(join(root, 'gen', 'src-tauri', 'tauri.conf.json'), 'utf8'));
		// GitHub の Releases は、ファイル名の非ASCII文字を落とすので、英字の名前にする
		if (isMac) publish(join(releaseDir, 'bundle', 'dmg'), `_${version}_universal.dmg`, `launcher-generator_${version}_universal.dmg`);
		else publish(join(releaseDir, 'bundle', 'nsis'), `_${version}_x64-setup.exe`, `launcher-generator_${version}_x64-setup.exe`);
	}
}
