// README test: node --test wasm/tests/readme.mjs
// Runs the first "## Example (Node)" block of wasm/js/README.md on the built package and compares
// its output with the "// prints:" comments. Checks the section order, the links and the old name.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const readmePath = join(js, 'README.md');
const oldName = 'ricemath-energy-basic-rust';
const marker = '// prints: ';
const sections = ['## Install', '## Quick start', '## Functions', '## Errors', '## Number types', '## Accuracy',
  '## Release notes', '## Help', '## Technical notes'];

// Returns the lines that name the old repository, as "line N: text".
function oldNameLines(text) {
  return text.split('\n').flatMap((line, i) => (line.includes(oldName) ? [`line ${i + 1}: ${line}`] : []));
}

// Returns the links that do not start with https://.
function badLinks(text) {
  const found = [];
  for (const m of text.matchAll(/\]\(([^)]*)\)/g)) found.push(m[1]);
  for (const m of text.matchAll(/(?<![(\w])(?:https?|ftp|file):\/\/[^\s)`]*/g)) found.push(m[0]);
  return found.filter((link) => !link.startsWith('https://') && !link.startsWith('#'));
}

function firstBlock(text, heading) {
  const lines = text.split('\n');
  let i = lines.indexOf(heading);
  assert.ok(i >= 0, `${heading} is missing`);
  while (i < lines.length && lines[i] !== '```js') i += 1;
  const body = [];
  for (i += 1; i < lines.length && lines[i] !== '```'; i += 1) body.push(lines[i]);
  return body;
}

test('first Node example prints the output in its comments', () => {
  if (!existsSync(join(js, 'energy-basic.wasm'))) execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { cwd: root, stdio: 'inherit' });
  const body = firstBlock(readFileSync(readmePath, 'utf8'), '### Node: get a result');
  const expected = body.flatMap((line) => {
    const at = line.indexOf(marker);
    return at >= 0 ? [line.slice(at + marker.length)] : [];
  });
  assert.ok(expected.length > 0, 'the example has no "// prints:" comment');
  const dir = mkdtempSync(join(tmpdir(), 'readme-'));
  try {
    mkdirSync(join(dir, 'node_modules', '@ricemath'), { recursive: true });
    symlinkSync(js, join(dir, 'node_modules', '@ricemath', 'energy-basic'), 'dir');
    writeFileSync(join(dir, 'example.mjs'), body.join('\n'));
    const out = execFileSync(process.execPath, ['example.mjs'], { cwd: dir, encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

// Runs each js block that has a "// prints:" comment and compares its output with the comments.
test('every js example of the page prints the output in its comments', () => {
  if (!existsSync(join(js, 'energy-basic.wasm'))) execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { cwd: root, stdio: 'inherit' });
  const blocks = [...readFileSync(readmePath, 'utf8').matchAll(/^( *)```js\n([\s\S]*?)\n\1```$/gm)]
    .map((m) => m[2].split('\n').map((l) => l.slice(m[1].length)))
    .filter((body) => body.some((l) => l.includes(marker)));
  assert.ok(blocks.length >= 30, `only ${blocks.length} runnable examples`);
  const dir = mkdtempSync(join(tmpdir(), 'readme-all-'));
  try {
    mkdirSync(join(dir, 'node_modules', '@ricemath'), { recursive: true });
    symlinkSync(js, join(dir, 'node_modules', '@ricemath', 'energy-basic'), 'dir');
    blocks.forEach((body, i) => {
      const expected = body.flatMap((l) => (l.includes(marker) ? [l.slice(l.indexOf(marker) + marker.length)] : []));
      writeFileSync(join(dir, `example${i}.mjs`), body.join('\n'));
      const out = execFileSync(process.execPath, [`example${i}.mjs`], { cwd: dir, encoding: 'utf8' });
      assert.deepEqual(out.trimEnd().split('\n'), expected, `example ${i}`);
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('sections are in order and every link starts with https://', () => {
  const text = readFileSync(readmePath, 'utf8');
  const found = text.split('\n').filter((line) => sections.includes(line));
  assert.deepEqual(found, sections);
  assert.ok(text.startsWith('# @ricemath/energy-basic, for JavaScript and TypeScript\n'));
  assert.deepEqual(badLinks(text), []);
  assert.ok(text.includes('https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/wasm.md'));
});

test('no line names the old repository', () => {
  assert.deepEqual(oldNameLines(readFileSync(readmePath, 'utf8')), []);
});

test('the checks fail and name the line for bad text', () => {
  assert.deepEqual(oldNameLines(`ok\nsee ${oldName} here`), [`line 2: see ${oldName} here`]);
  assert.deepEqual(badLinks('[a](http://x.test) and [b](docs/wasm.md)'), ['http://x.test', 'docs/wasm.md']);
});
