//! The guide page `numbers-with-an-uncertainty.md`: its example runs and prints what the page shows.
use ricemath_energy_basic::uncertain::Measured;
use ricemath_energy_basic::{hdd_mean, hdd_mean_u};

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

/// The example of the page, with the same calls. Returns what the page prints.
fn example() -> Result<String, Box<dyn core::error::Error>> {
    let mut out = Vec::new();
    let plain = hdd_mean(5.0, 15.0, 18.0)?;
    out.push(format!("plain: {plain}"));
    let measured = hdd_mean_u(
        Measured::new(5.0, 0.5)?,
        Measured::new(15.0, 0.5)?,
        Measured::new(18.0, 0.5)?,
    )?;
    out.push(format!("uncertain: {measured}"));
    let near = hdd_mean_u(
        Measured::new(5.0, 0.5)?,
        Measured::new(15.0, 0.5)?,
        Measured::new(10.5, 0.5)?,
    )?;
    out.push(format!("near a corner: {near}"));
    let bad = Measured::new(5.0, -1.0).expect_err("negative std_dev");
    out.push(format!("error: {bad}"));
    Ok(out.join("\n") + "\n")
}

fn block_after<'a>(text: &'a str, marker: &str) -> &'a str {
    let rest = text.split_once(marker).expect("marker on the page").1;
    let rest = rest.split_once("```text\n").expect("text block").1;
    rest.split_once("```").expect("closed block").0
}

#[test]
fn page_example_output_equals_the_run() {
    // Given the example on the page, when it runs, then its output is the output on the page.
    assert_eq!(
        example().expect("example runs"),
        block_after(PAGE, "<!-- output of the example -->\n")
    );
}

#[test]
fn page_has_the_sections_in_order() {
    // Given the page, when reading it, then the second section says nothing changes without uncertainty.
    let heads: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(heads[1], "## Without uncertainty nothing changes");
    for word in [
        "near_limit",
        "unavailable",
        "correlat",
        "first order",
        "independent",
    ] {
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
