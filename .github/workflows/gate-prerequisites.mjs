import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, chmodSync, symlinkSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test, { after } from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = (
  'c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint ' +
  'mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove ' +
  'python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc'
).split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

const temporaryRoots = [];
after(() => {
  for (const root of temporaryRoots) rmSync(root, { recursive: true, force: true });
});

function fixture({
  missingTool, missingTarget, rustupFails, missingModule, missingComponent, missingJs, allowComponents,
} = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  temporaryRoots.push(root);
  const bin = join(root, 'bin');
  mkdirSync(bin);
  mkdirSync(join(root, 'tools'));
  writeFileSync(join(root, 'tools/gate.sh'), gate);
  symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
  for (const name of [...tools, 'eslint', 'prettier']) {
    if (name === missingTool || name === missingJs) continue;
    let body = 'exit 0';
    if (name === 'cargo') {
      body = missingComponent || allowComponents ? `case "$*" in
        'fmt --version') ${missingComponent === 'rustfmt' ? 'exit 1' : 'exit 0'};;
        'clippy --version') ${missingComponent === 'clippy' ? 'exit 1' : 'exit 0'};;
        *) echo 'unexpected cargo invocation' >&2; exit 73;;
      esac` : "echo 'unexpected cargo invocation' >&2; exit 73";
    } else if (name === 'rustup') {
      body = rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
    } else if (name === 'perl' && missingModule?.startsWith('FFI')) {
      body = `case "$*" in *FFI::Platypus*) exit 1;; esac`;
    } else if (name === 'perl' && missingModule === 'Test2::V0') {
      body = `case "$*" in *Test2::V0*) exit 1;; esac`;
    } else if (name === 'python3' && missingModule === 'pytest') {
      body = 'exit 1';
    }
    const path = join(bin, name);
    writeFileSync(path, `#!/bin/bash\n${body}\n`);
    chmodSync(path, 0o755);
  }
  const jsTools = join(root, 'js-tools');
  for (const name of ['@types/node', 'typescript-eslint']) {
    if (name !== missingJs) mkdirSync(join(jsTools, 'node_modules', name), { recursive: true });
  }
  return { root, env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: jsTools } };
}

function rejects(options, message) {
  const { root, env } = fixture(options);
  const result = spawnSync('/bin/bash', ['tools/gate.sh'], { cwd: root, env, encoding: 'utf8', timeout: 2000 });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const name of tools) {
  test(`missing tool ${name} fails before builds`, () => rejects({ missingTool: name }, `required tool ${name} is not installed`));
}
for (const name of targets) {
  test(`missing target ${name} fails before builds`, () => rejects({ missingTarget: name }, `required Rust target ${name} is not installed (rustup target add ${name})`));
}
test('rustup failure is reported', () => rejects({ rustupFails: true }, 'cannot list installed Rust targets'));
for (const name of ['FFI::Platypus', 'Test2::V0', 'pytest']) {
  test(`missing module ${name} fails before builds`, () => rejects({ missingModule: name }, `required ${name === 'pytest' ? 'Python' : 'Perl'} module ${name} is missing`));
}
for (const name of ['rustfmt', 'clippy']) {
  test(`missing component ${name} fails before builds`, () => rejects({ missingComponent: name }, `required Rust component ${name} is not installed`));
}
for (const name of ['eslint', 'prettier', '@types/node', 'typescript-eslint']) {
  const message = name.includes('/') || name === 'typescript-eslint'
    ? `required Office.js package ${name} is missing`
    : `required tool ${name} is not installed`;
  test(`missing Office.js prerequisite ${name} fails before builds`, () => rejects({ missingJs: name }, message));
}

function workflowCheck(content) {
  const { root, env } = fixture();
  if (content !== undefined) {
    mkdirSync(join(root, '.github/workflows'), { recursive: true });
    writeFileSync(join(root, '.github/workflows/ci.yml'), content);
  }
  // Execute the gate's own validation step, without running unrelated builds.
  const marker = 'step "workflow actions are pinned by full commit hash"\n';
  assert.ok(gate.includes(marker), 'gate must check workflow pins');
  const body = gate.split(marker)[1].split('\nstep "')[0];
  return spawnSync('/bin/bash', ['-c', body], { cwd: root, env: { ...env, PATH: process.env.PATH }, encoding: 'utf8', timeout: 2000 });
}
test('workflow check accepts no workflow folder', () => assert.equal(workflowCheck().status, 0));
test('workflow check rejects an unpinned action', () => {
  const result = workflowCheck('steps:\n  - uses: actions/checkout@v4\n');
  assert.equal(result.status, 1);
  assert.match(result.stderr, /ci.yml:2/);
});
test('workflow check accepts a full hash with its tag', () => assert.equal(workflowCheck(`steps:\n  - uses: actions/checkout@${'a'.repeat(40)} # v4\n`).status, 0));
for (const line of [`actions/checkout@${'a'.repeat(39)} # v4`, `actions/checkout@${'a'.repeat(40)}`, `actions/checkout@${'g'.repeat(40)} # v4`]) {
  test(`workflow check rejects ${line}`, () => assert.equal(workflowCheck(`steps:\n  - uses: ${line}\n`).status, 1));
}

test('all prerequisites present allows the first build check', () => {
  const { root, env } = fixture({ allowComponents: true });
  const result = spawnSync('/bin/bash', ['tools/gate.sh'], { cwd: root, env, encoding: 'utf8', timeout: 2000 });
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stderr, /gate: ERROR:/);
});
test('only repository-file guards may skip a check', () => {
  const skips = gate.split('\n').filter((line) => line.includes('SKIPPED:'));
  assert.equal(skips.length, 5);
  for (const line of skips) {
    assert.match(line, /SKIPPED: (?:no C files|excel\/(?:tools\/addin\.mjs|manifest\.xml) is missing|setuptools or wheel is not installed)/);
  }
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|\bxll_ready\b/);
});
test('workflow check accepts a folder without yml files', () => {
  const { root, env } = fixture();
  mkdirSync(join(root, '.github/workflows'), { recursive: true });
  writeFileSync(join(root, '.github/workflows/check.mjs'), '');
  const body = gate.split('step "workflow actions are pinned by full commit hash"\n')[1].split('\nstep "')[0];
  const result = spawnSync('/bin/bash', ['-c', body], { cwd: root, env: { ...env, PATH: process.env.PATH }, encoding: 'utf8', timeout: 2000 });
  assert.equal(result.status, 0, result.stderr);
});

function releaseCheck(citation, zenodo) {
  const { root, env } = fixture();
  writeFileSync(join(root, 'CITATION.cff'), citation);
  writeFileSync(join(root, '.zenodo.json'), zenodo);
  const marker = 'step "release files: CITATION.cff and .zenodo.json"\n';
  assert.ok(gate.includes(marker), 'gate must check release metadata');
  const body = gate.split(marker)[1].split('\nstep "')[0];
  return spawnSync('/bin/bash', ['-c', body], {
    cwd: root, env: { ...env, PATH: process.env.PATH }, encoding: 'utf8', timeout: 2000,
  });
}

const citation = readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8');
const zenodo = () => readFileSync(new URL('../../.zenodo.json', import.meta.url), 'utf8');

test('real release files pass with empty owner fields', () => {
  const result = releaseCheck(citation, zenodo());
  assert.equal(result.status, 0, result.stderr);
});
for (const field of ['doi', 'date-released', 'orcid']) {
  test(`citation with filled ${field} fails release check`, () => {
    const result = releaseCheck(`${citation}\n${field}: "filled"\n`, zenodo());
    assert.equal(result.status, 1, result.stderr);
  });
}
for (const field of ['doi', 'publication_date', 'orcid', 'title', 'license']) {
  test(`Zenodo with invalid ${field} fails release check`, () => {
    const data = JSON.parse(zenodo());
    if (field === 'orcid') data.creators[0].orcid = 'filled';
    else data[field] = 'filled';
    const result = releaseCheck(citation, JSON.stringify(data));
    assert.equal(result.status, 1, result.stderr);
  });
}
test('invalid Zenodo JSON fails release check', () => {
  assert.equal(releaseCheck(citation, '{').status, 1);
});

test('citation permits explicitly empty owner fields', () => {
  const result = releaseCheck(`${citation}\norcid: ""\ndoi: ""\ndate-released: ""\n`, zenodo());
  assert.equal(result.status, 0, result.stderr);
});
test('citation rejects an author ORCID', () => {
  const result = releaseCheck(`${citation}\n  - orcid: "filled"\n`, zenodo());
  assert.equal(result.status, 1, result.stderr);
});
for (const [field, replacement] of [['cff-version', '9.9.9'], ['title', '""'], ['license', '"MIT"']]) {
  test(`citation rejects invalid ${field}`, () => {
    const invalid = citation.replace(new RegExp(`^${field}:.*$`, 'm'), `${field}: ${replacement}`);
    assert.equal(releaseCheck(invalid, zenodo()).status, 1);
  });
}
test('CI runs setup, prerequisites and offline gate for pushes and pull requests', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.equal(workflowCheck(workflow).status, 0);
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  const steps = [
    'rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt',
    'rustup default 1.100.1',
    'rustup override set 1.100.1',
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ];
  let previous = -1;
  for (const step of steps) {
    const index = workflow.indexOf(step);
    assert.ok(index > previous, `CI must run ${step} in order`);
    previous = index;
  }
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
});
