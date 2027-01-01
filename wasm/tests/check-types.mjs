import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as js from '../js/energy-basic.js';

const read = (path) => readFile(new URL(path, import.meta.url), 'utf8');
const [source, declarations, packageText] = await Promise.all([
  read('../js/energy-basic.js'), read('../js/energy-basic.d.ts'), read('../js/package.json'),
]);
assert.doesNotMatch(source, /^export\s*(?:\{|default\b)/m);
const names = (text, pattern) => Array.from(text.matchAll(pattern), (match) => match[1]).sort();
const valuePattern = /^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm;
const exports = names(source, valuePattern);
assert.deepEqual(exports, Object.keys(js).sort(), 'JavaScript value exports');
const values = names(declarations, /^(?:export\s+)?(?:declare\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm);
assert.deepEqual(values, exports, 'declaration values');
assert.deepEqual(names(declarations, valuePattern), values, 'every value declaration is exported');
const m = await js.load(await readFile(process.argv[2]));
function members(name) {
  const body = declarations.match(new RegExp(`export interface ${name} \\{([^}]+)\\}`, 's'));
  assert.ok(body, `interface ${name}`);
  const text = [...declarations.matchAll(new RegExp(`export interface ${name} \\{([^}]+)\\}`, 'gs'))].map(m => m[1]).join('\n');
  return names(text, /^\s*([A-Za-z_$][\w$]*)\s*(?:\(|:)/gm);
}
const functions = members('Functions');
assert.deepEqual([...new Set(functions)], Object.keys(m.f64).sort(), 'Functions / f64');
assert.deepEqual([...new Set(functions)], Object.keys(m.f32).sort(), 'Functions / f32');
assert.deepEqual(members('EnergyBasic'), Object.keys(m).sort(), 'EnergyBasic');
const pkg = JSON.parse(packageText);
assert.equal(Object.hasOwn(pkg, 'private'), false, 'the npm package is publishable');
assert.equal(pkg.name, '@ricemath/energy-basic');
assert.equal(pkg.type, 'module');
assert.equal(Object.hasOwn(pkg, 'dependencies'), false);
console.log(`types check: ${exports.length} exports, ${values.length} declarations, ${functions.length + members('EnergyBasic').length} members match`);
