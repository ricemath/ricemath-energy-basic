//! The guide page `numbers-with-an-uncertainty.md`: its example runs and prints what the page shows.
use ricemath_energy_basic::uncertain::Measured;
use ricemath_energy_basic::{Error, hdd_met_office, hdd_met_office_u};

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

/// The body of the first example block of the page.
fn example() -> Result<String, Box<dyn std::error::Error>> {
    let mut out = String::new();
    let plain = hdd_met_office(5.0, 15.0, 12.0)?;
    out += &format!("plain: {plain}\n");
    let t_min = Measured::new(5.0, 0.5)?;
    let t_max = Measured::new(15.0, 0.5)?;
    let base = Measured::exact(12.0);
    let measured = hdd_met_office_u(t_min, t_max, base)?;
    out += &format!("uncertain: {measured}\n");
    let near = hdd_met_office_u(Measured::new(12.0, 0.5)?, t_max, base)?;
    out += &format!("near a limit: {near}\n");
    let bad = Measured::new(5.0, -1.0).expect_err("negative std_dev");
    out += &format!("error: {bad}\n");
    let _: Option<Error> = None;
    Ok(out)
}

fn block_after<'a>(text: &'a str, marker: &str) -> &'a str {
    let rest = text.split_once(marker).expect("marker on the page").1;
    let rest = rest.split_once("```text\n").expect("text block").1;
    rest.split_once("```").expect("closed block").0
}

#[test]
fn page_example_output_equals_the_run() {
    // Given the example on the page, when it runs, then its output is the output on the page.
    println!("{}", example().unwrap()); assert_eq!(example().expect("example runs"), block_after(PAGE, "<!-- output of the example -->\n"));
}

#[test]
fn page_has_the_sections_in_order() {
    // Given the page, when reading it, then the second section says nothing changes without uncertainty.
    let heads: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(heads[1], "## Without uncertainty nothing changes");
    for word in ["near_limit", "unavailable", "correlat", "first order", "independent"] {
        assert!(PAGE.contains(word), "{word}");
    }
}

#[test]
fn readme_and_index_link_the_page_after_the_plain_call() {
    // Given README and the guide index, when reading, then each links the page, and README gives the plain call first.
    let readme = include_str!("../README.md");
    let quick = readme.find("## Quick start").expect("quick start");
    let later = readme.find("numbers-with-an-uncertainty.md").expect("link");
    assert!(quick < later);
    assert!(include_str!("../docs/guide/index.md").contains("numbers-with-an-uncertainty.md"));
}
