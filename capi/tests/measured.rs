//! Measured `_u` and `_f32_u` exports: every in-scope function is declared in the uncertain header.
#![cfg(test)]

#[test]
fn header_declares_every_in_scope_function_in_both_precisions() {
    let scope = include_str!("../../docs/uncertainty-scope.md");
    let header = include_str!("../include/ricemath_energybasic_uncertain.h");
    let mut seen = 0;
    for line in scope.lines().filter(|l| l.contains("| yes |")) {
        let name = line.split('`').nth(1).unwrap_or("");
        assert!(!name.is_empty(), "no name in {line}");
        for tail in ["_u(", "_f32_u(", "_propagate(", "_propagate_f32("] {
            let sym = format!("rm_energybasic_{name}{tail}");
            assert!(header.contains(&sym), "missing {sym}");
        }
        seen += 1;
    }
    assert_eq!(seen, 42);
}

#[test]
fn plain_header_has_no_measured_symbol() {
    let plain = include_str!("../include/ricemath_energybasic.h");
    assert!(!plain.contains("rm_measured"));
    assert!(!plain.contains("_u("));
}
