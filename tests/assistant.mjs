// Assistant catalogue regression checks, using Node's built-in test runner.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const run = (...args) => spawnSync('python3', args, {
  encoding: 'utf8', timeout: 15000,
  env: { ...process.env, PYTHONPATH: 'python', PYTHONDONTWRITEBYTECODE: '1' },
});
const good = (result) => assert.equal(result.status, 0, result.stdout + result.stderr);

test('Given a missing function or wrong example, when checked, then the fault is named', () => {
  good(run('tools/check_assistant.py', 'pyrmathenergybasic', '--self-test'));
});

test('Given all questions and examples, when checked, then ranks and results agree', () => {
  good(run('tools/check_assistant.py', 'pyrmathenergybasic'));
});

test('Given the package, when its resource is opened, then it equals the documentation', () => {
  good(run('-c', `
from importlib.resources import files
from pathlib import Path
assert files('pyrmathenergybasic').joinpath('assistant.json').read_bytes() == Path('docs/assistant/functions.json').read_bytes()
`));
});

test('Given typed records and nested results, when converted, then fields remain JSON objects', () => {
  good(run('-c', `
from tools.check_assistant import build, simple, same, public
from collections import namedtuple
from collections.abc import Sequence
import pyrmathenergybasic as p
Record = namedtuple('Record', 'value nested')
assert simple(Record(1., Record(2., [3.]))) == dict(value=1., nested=dict(value=2., nested=[3.]))
assert simple((1., [2., 3.])) == [1., [2., 3.]]
net = dict(c_air=1., c_mass=2., g_air_out=3., g_air_mass=4., g_mass_out=5.)
assert simple(build(p.TwoNode, net)) == net
assert build(Sequence[p.TwoNode], [net])[0] == p.TwoNode(**net)
assert simple(p.heating_energy_from_degree_days(2000., 200., .8)) == dict(heat_kwh=9600., energy_kwh=12000.)
assert same([1., dict(value=2.)], [1. + 1e-14, dict(value=2.)])
assert not same([1., 2.], [1.])
assert not same(dict(a=1.), dict(b=1.))
assert not any(name.endswith('_f32') for name in public(p))
`));
});

test('Given the catalogue, when its metadata is read, then forms and question groups are complete', () => {
  good(run('-c', `
import inspect, json
from pathlib import Path
import pyrmathenergybasic as p
from tools.check_assistant import public
text = Path('docs/assistant/functions.json').read_text()
data = json.loads(text)
entries = data['functions']
assert data['library'] == 'pyrmathenergybasic'
assert [e['function'] for e in entries] == sorted(public(p))
assert len({g['id'] for g in data['groups']}) == len(data['groups'])
questions = [line.split('\\t') for line in Path('docs/assistant/questions.tsv').read_text().splitlines()]
assert {name for question, name in questions} == set(public(p))
assert {e['group'] for e in entries} == {g['id'] for g in data['groups']}
for entry in entries:
    name = entry['function']
    assert entry['forms'] == [name + suffix for suffix in ('_f32', '_u', '_propagate', '_exact') if hasattr(p, name + suffix)]
    assert all(isinstance(alias, str) and alias for alias in entry['other_names'])
    assert any(alias.startswith('ENERGYBASIC.') for alias in entry['other_names'])
    assert entry['source']
    assert entry['notice'] in Path('README.md').read_text()
    assert all(part['unit'] and part['meaning'] for part in entry['inputs'] + entry['outputs'])
    assert set(entry['example']['arguments']) == set(inspect.signature(getattr(p, name)).parameters)
`));
});
