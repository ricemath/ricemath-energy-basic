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
const repositoryOf = (text) => /^repository\s*=\s*"([^"]+)"/m.exec(text)?.[1];
const oldName = 'ricemath-energy-basic-rust';

// Returns one message per metadata problem. Each message names the field that is wrong.
function metadataProblems(meta, cargoText) {
  const problems = [];
  const repository = repositoryOf(cargoText);
  if (!repository) problems.push('Cargo.toml "repository" is missing');
  if (meta.repository?.url !== `git+${repository}.git`) {
    problems.push(`package.json "repository.url" must be "git+" + Cargo.toml repository + ".git"`);
  }
  if (!String(meta.homepage ?? '').startsWith(repository)) {
    problems.push('package.json "homepage" must start with the Cargo.toml repository');
  }
  if (!String(meta.bugs?.url ?? '').startsWith(repository)) {
    problems.push('package.json "bugs.url" must start with the Cargo.toml repository');
  }
  if (!Array.isArray(meta.keywords) || meta.keywords.length === 0) {
    problems.push('package.json "keywords" must be a non-empty list');
  }
  if (meta.version !== versionOf(cargoText)) {
    problems.push('package.json "version" must equal the Cargo.toml version');
  }
  return problems;
}

test('package.json metadata names the repository in Cargo.toml', () => {
  const cargoText = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  assert.deepEqual(metadataProblems(pkg, cargoText), []);
  assert.equal(pkg.repository.url, `git+${repositoryOf(cargoText)}.git`, 'package.json "repository.url"');
  assert.equal(pkg.repository.url, 'git+https://github.com/ricemath/ricemath-energy-basic.git');
  assert.equal(pkg.repository.directory, 'wasm/js');
});

test('a package.json with the old repository name fails and names the field', () => {
  const cargoText = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const bad = structuredClone(pkg);
  bad.repository.url = `git+https://github.com/ricemath/${oldName}.git`;
  const problems = metadataProblems(bad, cargoText);
  assert.ok(problems.some((p) => p.includes('"repository.url"')), problems.join('; '));
});

test('package.json is publishable and matches the crate version', () => {
  assert.equal(Object.hasOwn(pkg, 'private'), false);
  assert.equal(pkg.name, '@ricemath/energy-basic');
  assert.equal(pkg.version, versionOf(readFileSync(join(root, 'Cargo.toml'), 'utf8')));
  assert.deepEqual([...pkg.files].sort(), ['energy-basic.js', 'energy-basic.d.ts', 'number-forms.js', 'number-runtime.js', 'README.md', ...built].sort());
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

    const unpacked = join(dir, 'unpacked');
    mkdirSync(unpacked);
    run('tar', ['-xzf', join(dir, packed.filename), '-C', unpacked], dir);
    for (const file of listed) {
      const text = readFileSync(join(unpacked, 'package', file), 'latin1');
      assert.ok(!text.includes(oldName), `tarball file "${file}" contains "${oldName}"`);
    }
    for (const file of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
      assert.deepEqual(
        readFileSync(join(unpacked, 'package', file)),
        readFileSync(join(root, file)),
        `npm package ${file} matches the root copy`,
      );
    }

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
