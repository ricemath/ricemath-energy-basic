// Run the notebook checks without Jupyter or a test framework dependency.
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const folder = mkdtempSync(join(tmpdir(), 'energy-notebook-'));
const run = (...args) => spawnSync('python3', args, { encoding: 'utf8', timeout: 15000 });
const good = (result) => assert.equal(result.status, 0, result.stdout + result.stderr);

test('Given Markdown, when generated twice, then the bytes match', () => {
  const first = join(folder, 'first.ipynb');
  const second = join(folder, 'second.ipynb');
  good(run('tools/gen_notebook.py', '--output', first));
  good(run('tools/gen_notebook.py', '--output', second));
  assert.deepEqual(readFileSync(first), readFileSync(second));
  assert.deepEqual(readFileSync(first), readFileSync('notebooks/first_steps.ipynb'));
  good(run('tools/gen_notebook.py', '--check'));
});

test('Given the notebook, when replayed, then stored outputs and references agree', () => {
  good(run('tools/check_notebook.py'));
});

test('Given a changed stored number, when checked, then failure names its cell', () => {
  const notebook = JSON.parse(readFileSync('notebooks/first_steps.ipynb', 'utf8'));
  const cell = notebook.cells.find((item) => item.outputs?.some((o) => o.text?.join('').includes('HDD mean:')));
  assert.ok(cell);
  const output = cell.outputs.find((item) => item.output_type === 'stream');
  output.text = [output.text.join('').replace(/HDD mean: [\d.]+/, 'HDD mean: 999')];
  const changed = join(folder, 'changed.ipynb');
  writeFileSync(changed, JSON.stringify(notebook));
  const result = run('tools/check_notebook.py', '--notebook', changed);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(cell.id), result.stderr);
});

test('Given optional plotting, when matplotlib is present or absent, then bytes match', () => {
  for (const present of [true, false]) {
    const result = run('-c', `
import builtins, runpy, sys, types
original = builtins.__import__
plot = types.ModuleType('matplotlib.pyplot')
plot.subplots = lambda: (None, types.SimpleNamespace(plot=lambda *a, **k: None))
plot.close = lambda *a: None
plot.show = lambda: None
module = types.ModuleType('matplotlib')
module.pyplot = plot
if ${present ? 'True' : 'False'}:
    sys.modules['matplotlib'] = module
    sys.modules['matplotlib.pyplot'] = plot
else:
    def without_plot(name, *args, **kwargs):
        if name.startswith('matplotlib'):
            raise ImportError('optional plot absent')
        return original(name, *args, **kwargs)
    builtins.__import__ = without_plot
sys.argv = ['tools/gen_notebook.py', '--check']
runpy.run_path(sys.argv[0], run_name='__main__')
`);
    good(result);
  }
});

test('Given numeric text, when compared, then tolerance is relative and prose is exact', () => {
  good(run('-c', `
import importlib.util
spec = importlib.util.spec_from_file_location('checker', 'tools/check_notebook.py')
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)
assert checker.text_agrees('value: 1.0000000000005', 'value: 1.0')
assert checker.text_agrees('value: 1e-30', 'value: 1.0000000000005e-30')
assert not checker.text_agrees('value: 1.000000000002', 'value: 1.0')
assert not checker.text_agrees('value: 0.0000000000001', 'value: 0.0')
assert not checker.text_agrees('value: 1', 'other: 1')
assert not checker.text_agrees('value: 1e999', 'value: 1e999')
`));
});

test('Given a changed expression result or missing output, when checked, then it fails', () => {
  for (const missing of [true, false]) {
    const notebook = JSON.parse(readFileSync('notebooks/first_steps.ipynb', 'utf8'));
    const cell = notebook.cells.find((item) => item.outputs?.some((o) => o.output_type === 'execute_result'));
    assert.ok(cell);
    if (missing) cell.outputs = [];
    else cell.outputs[0].data['text/plain'] = ['999'];
    const path = join(folder, `expression-${missing}.ipynb`);
    writeFileSync(path, JSON.stringify(notebook));
    const result = run('tools/check_notebook.py', '--notebook', path);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(cell.id), result.stderr);
  }
});

test('Given the generated notebook, when inspected, then its format and outputs are portable', () => {
  const notebook = JSON.parse(readFileSync('notebooks/first_steps.ipynb', 'utf8'));
  assert.equal(notebook.nbformat, 4);
  assert.equal(notebook.nbformat_minor, 5);
  assert.equal(notebook.metadata.kernelspec.name, 'python3');
  assert.ok(notebook.cells.length >= 12 && notebook.cells.length <= 20);
  assert.equal(new Set(notebook.cells.map((cell) => cell.id)).size, notebook.cells.length);
  assert.ok(notebook.cells.some((cell) => cell.source.join('').includes('%pip install -q pyrmathenergybasic==0.1.2')));
  for (const cell of notebook.cells) {
    assert.match(cell.id, /^[a-zA-Z0-9_-]{1,64}$/);
    for (const output of cell.outputs ?? []) {
      assert.ok(['stream', 'execute_result'].includes(output.output_type));
      if (output.data) assert.deepEqual(Object.keys(output.data), ['text/plain']);
    }
  }
});
