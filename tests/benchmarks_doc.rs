//! Keeps the table format of `docs/benchmarks.md` and the README lines on the feature `simd`.

const DOC: &str = include_str!("../docs/benchmarks.md");
const README: &str = include_str!("../README.md");
const FUNCTIONS: [&str; 4] = [
    "balance_point",
    "degree_day_energy",
    "ua_from_energy",
    "air_changes_per_hour",
];
const SIZES: [&str; 3] = ["64", "1000", "100000"];

#[test]
fn table_has_three_measurements_for_each_function() {
    let rows: Vec<Vec<&str>> = DOC
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| function"))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), FUNCTIONS.len() * SIZES.len());
    for f in FUNCTIONS {
        for s in SIZES {
            let row = rows
                .iter()
                .find(|r| r[0] == f && r[1] == s)
                .unwrap_or_else(|| panic!("no row for {f} {s}"));
            assert_eq!(row.len(), 5);
            for v in &row[2..] {
                assert!(v.parse::<f64>().is_ok_and(|x| x > 0.0), "bad value {v}");
            }
        }
    }
}

#[test]
fn doc_has_header_and_command() {
    assert!(DOC.contains("| function | elements | loop | batch scalar | batch avx2 |"));
    assert!(DOC.contains("|---|---|---|---|---|"));
    assert!(DOC.contains("cargo bench --offline --locked --features simd --bench batch"));
    assert!(DOC.contains("Processor family"));
    assert!(DOC.contains("Compiler: rustc"));
}

#[test]
fn readme_shows_feature_and_same_bits() {
    assert!(README.contains("features = [\"simd\"]"));
    assert!(README.contains("same bits"));
}
