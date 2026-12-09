# @ricemath/energy-basic

Basic building energy methods (degree days, infiltration, RC networks) as a WebAssembly module
with a small JavaScript wrapper. The wrapper computes nothing; every value comes from the module.

## Install

```sh
npm install @ricemath/energy-basic
```

## Example (Node 22 or later)

```js
import { load } from '@ricemath/energy-basic';

// With no argument, load() reads energy-basic.wasm from the package.
const m = await load();
console.log(m.version);

// Heating degree days of one day by the mean method: tMin, tMax, base (degrees C).
const hdd = m.f64.hddMean(2, 10, 15.5);
console.log(hdd);
```

`load(bytes)` also accepts an `ArrayBuffer`, a typed array or a compiled `WebAssembly.Module`.
In a browser, `load()` fetches `energy-basic.wasm` next to `energy-basic.js`.

The full interface, the error codes and the f32 functions are in
[docs/wasm.md](https://github.com/ricemath/ricemath-energy-basic-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
