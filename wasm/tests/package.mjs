// npm package test: node --test wasm/tests/package.mjs
// Packs wasm/js with npm pack, installs the tarball offline into a temporary folder,
// imports @ricemath/energy-basic from there and checks load() and load(bytes) against one
// recorded fixture result (RICEMATH_ENERGY_BASIC_RESULTS, default target/wasm/fixture_results.tsv).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
const built = ['energy-basic.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];

function run(command, args, cwd) {
  return execFileSync(command, args, { cwd, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'] });
}

if (!built.every((file) => existsSync(join(js, file)))) run('bash', [join(root, 'wasm', 'build-npm.sh')], root);

function recordedRow() {
  let path = process.env.RICEMATH_ENERGY_BASIC_RESULTS ?? join(root, 'target', 'wasm', 'fixture_results.tsv');
  let text;
  if (existsSync(path)) text = readFileSync(path, 'utf8');
  else text = run('cargo', ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-energy-basic-wasm', '--example', 'fixture_results'], root);
  for (const line of text.split('\n')) {
    const [marker, type, name, , args, status, results] = line.split('\t');
    if (marker === 'R' && type === 'f64' && status === '0' && results !== '') return { name, args, results };
  }
  throw new Error(`no successful f64 row in ${path}`);
}

function decode(text) {
  if (text === '') return [];
  const words = BigUint64Array.from(text.split(','), (v) => BigInt(`0x${v}`));
  return Array.from(new Float64Array(words.buffer));
}

function hex(values) {
  return Array.from(new BigUint64Array(values.buffer, values.byteOffset, values.length),
    (v) => v.toString(16).padStart(16, '0')).join(',');
}

const versionOf = (text) => /^version\s*=\s*"([^"]+)"/m.exec(text)?.[1];

test('package.json is publishable and matches the crate version', () => {
  assert.equal(Object.hasOwn(pkg, 'private'), false);
  assert.equal(pkg.name, '@ricemath/energy-basic');
  assert.equal(pkg.version, versionOf(readFileSync(join(root, 'Cargo.toml'), 'utf8')));
  assert.deepEqual([...pkg.files].sort(), ['energy-basic.js', 'energy-basic.d.ts', 'README.md', ...built].sort());
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
});

test('npm pack tarball installs offline and load() works with and without bytes', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'energy-basic-npm-'));
  try {
    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', dir], js));
    const listed = packed.files.map((file) => file.path).sort();
    assert.deepEqual(listed, [...pkg.files, 'package.json'].sort(), 'tarball holds exactly the files list');
    assert.ok(listed.includes('energy-basic.wasm'), 'tarball lists the .wasm file');

    const app = join(dir, 'app');
    mkdirSync(app);
    writeFileSync(join(app, 'package.json'), '{"name":"probe","private":true,"type":"module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(dir, packed.filename)], app);
    const entry = createRequire(join(app, 'probe.js')).resolve('@ricemath/energy-basic');
    assert.ok(entry.startsWith(join(app, 'node_modules')), 'resolved from the installed tarball');
    const { load } = await import(pathToFileURL(entry).href);

    const row = recordedRow();
    const m = await load();
    assert.equal(m.version, pkg.version);
    assert.equal(hex(m.f64.call(row.name, decode(row.args))), row.results, `${row.name} from load()`);

    const bytes = readFileSync(join(app, 'node_modules', '@ricemath', 'energy-basic', 'energy-basic.wasm'));
    const fromBytes = await load(bytes);
    assert.equal(hex(fromBytes.f64.call(row.name, decode(row.args))), row.results, `${row.name} from load(bytes)`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
