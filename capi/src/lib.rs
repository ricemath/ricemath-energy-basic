//! Stateless C interface tests.
#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! call {
        ($call:expr) => {{
            // SAFETY: test outputs are valid aligned locals or null; no other pointers are passed.
            unsafe { $call }
        }};
    }

    macro_rules! check {
        ($mode:ident, $f64:ident, $f32:ident, $expected:expr, ($($arg:expr),+)) => {
            check!(@one f64, $mode, $f64, $expected, ($($arg),+));
            check!(@one f32, $mode, $f32, $expected, ($($arg),+));
        };
        (@one $t:ty, bits, $f:ident, $core:path, ($($arg:expr),+)) => {{
            type Real = $t;
            let mut out: Real = 123.0;
            let expected: Real = $core($($arg),+).unwrap();
            assert_eq!(call!($f($($arg),+, &raw mut out)), 0);
            assert_eq!(out.to_bits(), expected.to_bits());
        }};
        (@one $t:ty, value, $f:ident, $expected:expr, ($($arg:expr),+)) => {{
            type Real = $t;
            let mut out: Real = 123.0;
            let expected: Real = $expected;
            assert_eq!(call!($f($($arg),+, &raw mut out)), 0);
            assert_eq!(out.to_bits(), expected.to_bits());
        }};
        (@one $t:ty, code, $f:ident, $expected:expr, ($($arg:expr),+)) => {{
            type Real = $t;
            let mut out: Real = 123.0;
            assert_eq!(call!($f($($arg),+, &raw mut out)), $expected);
            assert_eq!(out.to_bits(), (123.0 as Real).to_bits());
        }};
        (@one $t:ty, null, $f:ident, $expected:expr, ($($arg:expr),+)) => {{
            type Real = $t;
            assert_eq!(call!($f($($arg),+, core::ptr::null_mut::<Real>())), $expected);
        }};
    }
