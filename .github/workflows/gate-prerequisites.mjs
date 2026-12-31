import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, chmodSync, symlinkSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test, { after } from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = (
  'c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofmt gofumpt goimports golangci-lint ' +
  'mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy podchecker prove R Rscript ' +
  'python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier qemu-aarch64-static aarch64-linux-gnu-gcc ' +
  'javac java javadoc jar dotnet gfortran maturin gprbuild gprls gnatformat gnatcheck gnatprove ' +
  'kotlinc php swift swiftc pkg-config make bash sh git dirname basename readlink find sort grep sed awk head tail ' +
  'cat cut cp mv rm mkdir mktemp tar gzip diff cmp wc tee touch uname env nice rustc ld as ar'
).split(' ');
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

const temporaryRoots = [];
after(() => {
  for (const root of temporaryRoots) rmSync(root, { recursive: true, force: true });
});

function fixture({
  missingTool, missingTarget, rustupFails, missingModule, missingComponent, missingJs,
} = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  temporaryRoots.push(root);
  const bin = join(root, 'bin');
  mkdirSync(bin);
  mkdirSync(join(root, 'tools'));
  writeFileSync(join(root, 'tools/gate.sh'), gate);
  for (const name of [...tools, 'eslint', 'prettier']) {
    if (name === missingTool || name === missingJs) continue;
    let body = 'exit 0';
    if (name === 'cargo') {
      body = `case "$*" in
        'fmt --version') ${missingComponent === 'rustfmt' ? 'exit 1' : 'exit 0'};;
        'clippy --version') ${missingComponent === 'clippy' ? 'exit 1' : 'exit 0'};;
        *) echo 'unexpected cargo invocation' >&2; exit 73;;
      esac`;
    } else if (name === 'rustup') {
      body = rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
    } else if (name === 'perl' && missingModule?.startsWith('FFI')) {
      body = `case "$*" in *FFI::Platypus*) exit 1;; esac`;
    } else if (name === 'perl' && missingModule === 'Test2::V0') {
      body = `case "$*" in *Test2::V0*) exit 1;; esac`;
    } else if (name === 'Rscript' && missingModule === 'testthat') {
      body = 'exit 1';
    } else if (name === 'python3' && ['pytest', 'pip', 'venv'].includes(missingModule)) {
      body = `case "$*" in *'import ${missingModule}'*) exit 1;; esac`;
    } else if (name === 'gprls' && missingModule === 'AUnit') {
      body = 'exit 1';
    } else if (name === 'php' && missingModule === 'PHP ffi') {
      body = 'exit 1';
    } else if (name === 'dirname') {
      body = 'exec /usr/bin/dirname "$@"';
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
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const name of tools) {
  test(`missing tool ${name} fails before builds`, () => rejects({ missingTool: name }, `MISSING TOOL: ${name}`));
}
for (const name of targets) {
  test(`missing target ${name} fails before builds`, () => rejects({ missingTarget: name }, `MISSING TOOL: ${name}`));
}
test('rustup failure is reported', () => rejects({ rustupFails: true }, 'MISSING TOOL: Rust target list'));
for (const name of ['FFI::Platypus', 'Test2::V0', 'pytest', 'pip', 'venv', 'AUnit', 'PHP ffi']) {
  test(`missing module ${name} fails before builds`, () => rejects({ missingModule: name }, `MISSING TOOL: ${name}`));
}
test('missing R package testthat fails before builds', () => rejects({ missingModule: 'testthat' }, 'MISSING TOOL: testthat'));
for (const name of ['rustfmt', 'clippy']) {
  test(`missing component ${name} fails before builds`, () => rejects({ missingComponent: name }, `MISSING TOOL: ${name}`));
}
for (const name of ['eslint', 'prettier', '@types/node', 'typescript-eslint']) {
  const message = name.includes('/') || name === 'typescript-eslint'
    ? `MISSING TOOL: ${name}`
    : `MISSING TOOL: ${name}`;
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
test('gate has no missing-tool skip or automatic target install', () => {
  assert.doesNotMatch(gate, /SKIPPED|build is skipped|rustup target add/);
  assert.doesNotMatch(gate, /import (?:maturin|build)/);
  assert.ok(gate.indexOf('export RICEMATH_REPO_TESTS=1') < gate.indexOf('step "cargo test"'));
});
// The Ada section of the gate runs alone, with PATH limited to a stub folder, so a missing tool is the only cause.
function adaRejects({ withGprbuild, withGprls }, message) {
  const root = mkdtempSync(join(tmpdir(), 'gate-ada-'));
  temporaryRoots.push(root);
  const bin = join(root, 'bin');
  mkdirSync(bin);
  mkdirSync(join(root, 'tools'));
  if (withGprbuild) writeFileSync(join(bin, 'gprbuild'), '#!/bin/sh\nexit 0\n');
  writeFileSync(join(bin, 'gnatprove'), '#!/bin/sh\nexit 0\n', { mode: 0o755 });
  if (withGprls) writeFileSync(join(bin, 'gprls'), '#!/bin/sh\nexit 1\n');
  for (const file of ['gprbuild', 'gprls']) {
    try { chmodSync(join(bin, file), 0o755); } catch { /* the file is absent */ }
  }
  const header = gate.slice(gate.indexOf('step() {'), gate.indexOf('# AUnit is a project dependency'));
  const ada = gate.slice(gate.indexOf('export RICEMATH_ADA_OBJ'), gate.indexOf('perl_files() {'));
  const script = join(root, 'tools/ada-part.sh');
  writeFileSync(script, `set -euo pipefail\n${header}\n${ada}\n`);
  const env = { PATH: bin, HOME: root };
  const result = spawnSync('/bin/bash', [script], { cwd: root, env, encoding: 'utf8', timeout: 5000 });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /GATE GREEN|Ada tests did not pass/);
}
test('missing gprbuild fails the Ada step and names it', () => adaRejects({ withGprbuild: false, withGprls: false }, 'MISSING TOOL: gprbuild'));
test('missing AUnit fails the Ada test step and names it', () => adaRejects({ withGprbuild: true, withGprls: true }, 'MISSING TOOL: AUnit'));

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
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\n/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  const steps = [
    'container:',
    'fetch-depth: 0',
    'git config --global --add safe.directory "$GITHUB_WORKSPACE"',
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

const repository = new URL('../..', import.meta.url).pathname;
const cargoPath = `${process.env.HOME}/.cargo/bin:${process.env.PATH}`;
function repositoryList() {
  const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
    cwd: repository, env: { ...process.env, PATH: cargoPath }, encoding: 'utf8', timeout: 50000,
  });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.split('\n').filter((line) => line !== '');
}
function packageCheck(list, { cargoFails } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-package-'));
  temporaryRoots.push(root);
  const bin = join(root, 'bin');
  mkdirSync(bin);
  writeFileSync(join(root, 'list.txt'), list.map((line) => `${line}\n`).join(''));
  writeFileSync(join(root, 'Cargo.toml'), '[package]\n');
  writeFileSync(join(bin, 'cargo'), `#!/bin/bash\n${cargoFails ? "echo 'stub failure' >&2; exit 1" : 'cat list.txt'}\n`);
  chmodSync(join(bin, 'cargo'), 0o755);
  const marker = 'step "crates.io package: file list and size"\n';
  assert.ok(gate.includes(marker), 'gate must check the crates.io package');
  const body = gate.split(marker)[1].split('\nstep "')[0];
  return spawnSync('/bin/bash', ['-c', body], {
    cwd: root, env: { HOME: root, PATH: `${bin}:${process.env.PATH}` }, encoding: 'utf8', timeout: 5000,
  });
}
test('package check passes the file list of this repository', () => {
  const result = packageCheck(repositoryList());
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});
test('package check rejects an extra path and names it', () => {
  const result = packageCheck([...repositoryList(), 'tools/gate.sh']);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: path not allowed in the package: tools\/gate\.sh/);
});
test('package check rejects a list without LICENSE-MIT', () => {
  const result = packageCheck(repositoryList().filter((line) => line !== 'LICENSE-MIT'));
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /required file missing from the package: LICENSE-MIT/);
});
test('package check fails when cargo fails', () => {
  const result = packageCheck(['Cargo.toml'], { cargoFails: true });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /cargo package --list failed \(exit 1\): stub failure/);
});
function releaseWorkflowAsserts(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
  assert.equal(workflow.match(/^on:/gm).length, 1);
  assert.doesNotMatch(workflow, /pull_request|schedule:|branches:/);
  assert.equal(workflow.match(/secrets\./g), null, 'the release workflow must not use a stored secret');
  assert.equal(workflow.match(/id-token: write/g).length, 1);
  assert.equal(workflow.match(/CARGO_REGISTRY_TOKEN/g).length, 1);
  assert.match(workflow, /CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
  const [check, publish] = workflow.split(/^  publish-crate:$/m);
  assert.ok(publish, 'job publish-crate must exist');
  assert.match(check, /^  check:$/m);
  assert.doesNotMatch(check, /id-token|environment:/);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write\n      attestations: write\n    steps:$/m);
  assert.match(publish, /run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
  return { check, publish };
}
test('release workflow with a stored secret or id-token outside publish-crate fails the check', () => {
  const workflow = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
  const storedToken = workflow.replace('${{ steps.auth.outputs.token }}', '${{ secrets.CARGO_REGISTRY_TOKEN }}');
  assert.throws(() => releaseWorkflowAsserts(storedToken));
  const tokenInCheck = workflow.replace('    runs-on: ubuntu-24.04\n    steps:\n      - uses: actions/checkout',
    '    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:\n      - uses: actions/checkout');
  assert.throws(() => releaseWorkflowAsserts(tokenInCheck));
});
test('release workflow without the environment crates-io fails the check', () => {
  const workflow = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
  assert.throws(() => releaseWorkflowAsserts(workflow.replace('    environment: crates-io\n', '')));
});
test('release workflow publishes only from a version tag through trusted publishing', () => {
  const workflow = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
  assert.equal(workflowCheck(workflow).status, 0);
  const { check, publish } = releaseWorkflowAsserts(workflow);
  assert.doesNotMatch(check, /tools\/gate\.sh|gate-setup\.sh/);
  for (const step of ['cargo test --workspace --locked --release', 'test "${GITHUB_REF_NAME}" = "v${v}"',
    'cargo package --locked']) {
    assert.ok(check.includes(step), `check must run ${step}`);
  }
  assert.match(publish, /id: exists/);
  assert.match(publish, /https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(workflow, /^  LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-energy-basic$/m);
  for (const line of workflow.split('\n').filter((text) => text.includes('uses:'))) {
    assert.match(line, /uses: [\w./-]+@[0-9a-f]{40} # \S+$/);
  }
  assert.match(workflow, /^# Publishes to crates\.io when a v\* tag is pushed\./);
});

const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
const ci = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');

// Given the shared gate image, the gate job runs inside it by its sha256 digest.
test('gate job runs in the shared image by sha256 digest', () => {
  assert.match(ci, /^    container:$/m);
  assert.match(ci, /^      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m);
  assert.doesNotMatch(ci, /ricemath-gate:(?!.*@sha256:)/);
});

// Given a full-history checkout, the gate job fetches all of git history.
test('gate checkout uses fetch-depth 0', () => {
  assert.match(ci, /- uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/);
});

// Given the image checkout is owned by another user, git must trust the workspace.
test('gate job sets safe.directory on the workspace', () => {
  assert.ok(ci.split('\n').includes('      - run: git config --global --add safe.directory "$GITHUB_WORKSPACE"'));
});

// Given the shared image holds every tool, the setup script must install none.
test('gate-setup.sh installs no tool', () => {
  const commands = setup.split('\n').filter((line) => !line.trimStart().startsWith('#'));
  for (const pattern of [/\bapt(-get)?\b/, /\bsudo\b/, /\bnpm install\b/, /\bpip(3)? install\b/, /\bgo install\b/,
    /\bcargo install\b/, /\brustup\b/, /\bcurl\b/, /\bwget\b/]) {
    assert.deepEqual(commands.filter((line) => pattern.test(line)), [], `setup must not match ${pattern}`);
  }
});

// Given an excluded Cargo workspace, fetch every tracked lockfile before the offline gate.
test('setup fetches every tracked Cargo lockfile', () => {
  const lines = setup.split('\n');
  assert.ok(lines.includes("for lock in $(git ls-files '*Cargo.lock'); do"));
  assert.ok(lines.includes('  cargo fetch --locked --manifest-path "$folder/Cargo.toml"'));
});

function wheelLicenceWorkflowAsserts(workflow, name = 'wheels.yml') {
  const builds = [...workflow.matchAll(/maturin build/g)];
  assert.ok(builds.length > 0, `${name} must contain wheel builds`);
  for (const match of builds) {
    const stepStart = workflow.lastIndexOf('\n      - ', match.index) + 1;
    const nextStep = workflow.indexOf('\n      - ', match.index);
    const step = workflow.slice(stepStart, nextStep < 0 ? workflow.length : nextStep);
    const buildIndex = match.index - stepStart;
    const stageIndex = step.indexOf('bash tools/python/stage_licences.sh');
    assert.ok(stageIndex >= 0 && stageIndex < buildIndex,
      `${name}: every maturin build step must stage licence files first`);
    assert.ok(step.indexOf('python3 -I tools/python/check_wheel_licences.py wheelhouse', buildIndex) > buildIndex,
      `${name}: every wheel build step must check wheel licences after building`);
  }
  const sdistStart = workflow.indexOf('\n  sdist:');
  const sdistEnd = workflow.indexOf('\n  freethreaded:', sdistStart);
  if (sdistStart >= 0 && sdistEnd >= 0) {
    assert.doesNotMatch(workflow.slice(sdistStart, sdistEnd), /stage_licences|check_wheel_licences/,
      'source package job must not run wheel licence steps');
  }
}

test('wheel workflow stages and checks licences around every wheel build', () => {
  const workflow = readFileSync(new URL('./wheels.yml', import.meta.url), 'utf8');
  wheelLicenceWorkflowAsserts(workflow);
});
test('wheel workflow check refuses a build step without licence staging', () => {
  const workflow = readFileSync(new URL('./wheels.yml', import.meta.url), 'utf8');
  const changed = workflow.replace('bash tools/python/stage_licences.sh', 'bash tools/python/other-step.sh');
  assert.throws(() => wheelLicenceWorkflowAsserts(changed), /must stage licence files first/);
});

// Given several absent commands, the preflight names every one before any build starts.
test('preflight reports all missing tools together', () => {
  const { root, env } = fixture({ missingTool: 'cc', missingJs: 'eslint' });
  const result = spawnSync('/bin/bash', ['tools/gate.sh'], { cwd: root, env, encoding: 'utf8', timeout: 2000 });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /MISSING TOOL: cc\n/);
  assert.match(result.stderr, /MISSING TOOL: eslint\n/);
  assert.doesNotMatch(result.stdout + result.stderr, /unexpected cargo invocation|GATE GREEN/);
});

for (const [folder, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet'], ['csharp', 'dotnet']]) {
  test(`${folder} script fails when ${tool} is missing`, () => {
    const root = mkdtempSync(join(tmpdir(), 'gate-language-'));
    temporaryRoots.push(root);
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, folder));
    const name = folder === 'csharp' ? 'pack.sh' : 'gate.sh';
    const script = join(root, folder, name);
    writeFileSync(script, readFileSync(new URL(`../../${folder}/${name}`, import.meta.url)));
    for (const command of ['dirname', 'readlink']) symlinkSync(`/usr/bin/${command}`, join(bin, command));
    const result = spawnSync('/bin/bash', [script], {
      cwd: root, env: { PATH: bin, HOME: root }, encoding: 'utf8', timeout: 2000,
    });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, new RegExp(`MISSING TOOL: ${tool}`));
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED/);
  });
}

test('called gate scripts have no missing-tool skip', () => {
  for (const path of ['tools/lint.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh', 'csharp/pack.sh']) {
    assert.doesNotMatch(readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8'), /SKIPPED/);
  }
});

test('QEMU accepts the non-static executable as an alternative', () => {
  const { root, env } = fixture({ missingTool: 'qemu-aarch64-static' });
  writeFileSync(join(env.PATH, 'qemu-aarch64'), '#!/bin/bash\nexit 0\n', { mode: 0o755 });
  const result = spawnSync('/bin/bash', ['tools/gate.sh'], { cwd: root, env, encoding: 'utf8', timeout: 2000 });
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.doesNotMatch(result.stderr, /MISSING TOOL/);
});
