//! Checks that the worked examples of docs/pages/examples.md run and print the stated results.

use std::path::Path;

fn normalized(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn examples_page_blocks_match_runnable_examples() {
    // Given the worked examples page, when its Rust blocks are compared with the tests, then each matches.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page_path = root.join("docs/pages/examples.md");
    if !page_path.exists() {
        println!("docs/pages/examples.md is not in this copy; skipped");
        return;
    }
    let page = std::fs::read_to_string(&page_path).expect("read examples page");
    assert!(page.starts_with("# Worked examples\n"), "title");
    let blocks: Vec<&str> = page
        .split("```rust\n")
        .skip(1)
        .map(|rest| rest.split_once("```").expect("closed fence").0)
        .collect();
    assert_eq!(blocks.len(), 4, "four Rust examples");
    let source = std::fs::read_to_string(root.join("tests/examples_page.rs")).expect("read test");
    for (index, block) in blocks.iter().enumerate() {
        let number = index + 1;
        let start = format!("// EXAMPLE_{number}_START\n");
        let end = format!("// EXAMPLE_{number}_END");
        let body = source
            .split_once(&start)
            .expect("example start")
            .1
            .split_once(&end)
            .expect("example end")
            .0;
        assert_eq!(normalized(block), normalized(body), "example {number}");
    }
}

#[test]
fn examples_page_results_match_the_text_blocks() {
    // Given the worked examples page, when its printed results are read, then each example shows its result.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page_path = root.join("docs/pages/examples.md");
    if !page_path.exists() {
        println!("docs/pages/examples.md is not in this copy; skipped");
        return;
    }
    let page = std::fs::read_to_string(&page_path).expect("read examples page");
    for (heading, result) in [
        ("## Find the heating degree days", "`4.125`"),
        ("## Find the daily heat loss", "`9900.0` Wh"),
        ("## Find the air change rate", "`1.5` 1/h"),
        ("## Find the balance point", "`15.0` °C"),
    ] {
        let section = page
            .split_once(heading)
            .unwrap_or_else(|| panic!("heading {heading}"))
            .1;
        assert!(section.contains(&format!("Result: {result}")), "{heading}");
    }
}

#[test]
fn example_1() -> Result<(), ricemath_energy_basic::Error> {
    // EXAMPLE_1_START
    use ricemath_energy_basic::hdd_met_office;
    let hdd = hdd_met_office(5.0_f64, 20.0, 15.5)?;
    assert_eq!(format!("{hdd:?}"), "4.125");
    println!("{hdd:?}");
    Ok(())
    // EXAMPLE_1_END
}

#[test]
fn example_2() -> Result<(), ricemath_energy_basic::Error> {
    // EXAMPLE_2_START
    use ricemath_energy_basic::{degree_day_energy, hdd_met_office};
    let hdd = hdd_met_office(5.0_f64, 20.0, 15.5)?;
    let energy = degree_day_energy(100.0_f64, hdd, 1.0)?;
    assert_eq!(format!("{energy:?}"), "9900.0");
    println!("{energy:?}");
    Ok(())
    // EXAMPLE_2_END
}

#[test]
fn example_3() -> Result<(), ricemath_energy_basic::Error> {
    // EXAMPLE_3_START
    use ricemath_energy_basic::air_changes_per_hour;
    let rate = air_changes_per_hour(0.05_f64, 120.0)?;
    assert_eq!(format!("{rate:?}"), "1.5");
    println!("{rate:?}");
    Ok(())
    // EXAMPLE_3_END
}

#[test]
fn example_4() -> Result<(), ricemath_energy_basic::Error> {
    // EXAMPLE_4_START
    use ricemath_energy_basic::balance_point;
    let point = balance_point(20.0_f64, 500.0, 100.0)?;
    assert_eq!(format!("{point:?}"), "15.0");
    println!("{point:?}");
    Ok(())
    // EXAMPLE_4_END
}
