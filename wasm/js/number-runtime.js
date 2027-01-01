/** Shared exact arithmetic; every public form is installed from generated metadata. */
/** @typedef {{num: bigint, den: bigint}} Ratio */
/** @typedef {[string, boolean, boolean, boolean[], null | ((q: Ratio[]) => Ratio)]} Form */

/** @param {bigint} a @param {bigint} b @returns {Ratio} */
export function ratio(a, b) {
  if (b === 0n) throw new RangeError('zero denominator');
  if (b < 0n) { a = -a; b = -b; }
  let x = a < 0n ? -a : a;
  let y = b;
  while (y) [x, y] = [y, x % y];
  return { num: a / x, den: b / x };
}
/** @param {Ratio} a @param {Ratio} b @returns {Ratio} */
export function add(a, b) { return ratio(a.num * b.den + b.num * a.den, a.den * b.den); }
/** @param {Ratio} a @param {Ratio} b @returns {Ratio} */
export function sub(a, b) { return ratio(a.num * b.den - b.num * a.den, a.den * b.den); }
/** @param {Ratio} a @param {Ratio} b @returns {Ratio} */
export function mul(a, b) { return ratio(a.num * b.num, a.den * b.den); }
/** @param {Ratio} a @param {Ratio} b @returns {Ratio} */
export function div(a, b) { return ratio(a.num * b.den, a.den * b.num); }

/** @param {any} value @param {boolean} exact @param {any} ErrorType @returns {Ratio} */
function input(value, exact, ErrorType) {
  const integer = typeof value === 'bigint';
  const num = integer ? value : value?.num;
  const den = integer ? 1n : value?.den;
  const inRange = (/** @type {any} */ x) => typeof x === 'bigint' && x >= -(1n << 63n) && x < (1n << 63n);
  if (!inRange(num) || !inRange(den) || den === 0n || (!exact && integer && BigInt(Number(num)) !== num)) {
    throw new ErrorType(1, 'invalid_input', '', 'expected signed 64-bit integer held exactly by number, or nonzero ratio');
  }
  return ratio(num, den);
}

/** Round an exact fraction to nearest binary64, with ties to even.
 * @param {Ratio} q @returns {number} */
function nearest(q) {
  if (q.num === 0n) return 0;
  const sign = q.num < 0n ? -1 : 1;
  const n = q.num < 0n ? -q.num : q.num;
  let e = n.toString(2).length - q.den.toString(2).length;
  if (e >= 0 ? n < (q.den << BigInt(e)) : (n << BigInt(-e)) < q.den) e -= 1;
  const shift = 52 - e;
  const a = shift >= 0 ? n << BigInt(shift) : n;
  const b = shift >= 0 ? q.den : q.den << BigInt(-shift);
  let mantissa = a / b;
  const remainder = a % b;
  if (2n * remainder > b || (2n * remainder === b && mantissa % 2n !== 0n)) mantissa += 1n;
  return sign * Number(mantissa) * 2 ** (e - 52);
}

/** @param {any} value @param {any} ErrorType @returns {any} */
function real(value, ErrorType) {
  if (typeof value === 'string' || typeof value === 'boolean') return value;
  if (Array.isArray(value)) return value.map(x => real(x, ErrorType));
  if (typeof value === 'bigint' || (value && 'num' in Object(value))) {
    const q = input(value, false, ErrorType);
    return nearest(q);
  }
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, real(v, ErrorType)]));
  throw new ErrorType(1, 'invalid_input', '', 'real inputs must be bigint or ratio');
}

/** @param {any} value @returns {any} */
function single(value) {
  if (typeof value === 'number') return Math.fround(value);
  if (Array.isArray(value)) return value.map(single);
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, single(v)]));
  return value;
}

/** @param {Record<string, (...args: any[]) => any>} wide @param {Record<string, (...args: any[]) => any>} narrow @param {Form[]} forms @param {any} ErrorType */
export function install(wide, narrow, forms, ErrorType) {
  for (const [name, f32, exact, mask, formula] of forms) {
    const plain = wide[name];
    const native = narrow[name];
    if (f32) {
      const call = (/** @type {any[]} */ ...args) => single(native(...args.map((v, i) => mask[i] ? v : single(v))));
      wide[`${name}F32`] = call;
      narrow[`${name}F32`] = call;
    }
    if (exact) {
      const call = (/** @type {any[]} */ ...args) => {
        if (!formula) return plain(...args.map((v, i) => mask[i] ? v : real(v, ErrorType)));
        const q = args.map(v => input(v, true, ErrorType));
        plain(...q.map(nearest));
        try { return formula(q); }
        catch (error) { throw new ErrorType(2, 'no_value', '', String(error)); }
      };
      wide[`${name}Ratio`] = call;
      narrow[`${name}Ratio`] = call;
    }
  }
}
