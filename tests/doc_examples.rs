//! Runnable README examples and documentation acceptance checks.

#[test]
fn readme_has_ordered_sections_and_complete_root_function_index() {
    // Given the crate root, when reading the README, then every exported function has a row.
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "## What you can compute",
        "## Install and compute heating degree days",
        "## Find a function",
        "## Handle errors and choose units",
        "## Check accuracy and validation",
        "## Citations and licence",
    ] {
        remaining = remaining.split_once(heading).expect("ordered section").1;
    }
    let root = include_str!("../src/lib.rs");
    for export in root.lines().filter(|line| line.starts_with("pub use ")) {
        let Some((module, names)) = export.split_once("::{") else {
            continue;
        };
        if module == "pub use kinds" {
            continue;
        }
        for name in names.trim_end_matches("};").split(", ") {
            assert!(readme.contains(&format!("| `{name}` |")), "{name}");
        }
    }
}

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_energy_basic::Error> {
    // README_BLOCK_1_START
    use ricemath_energy_basic::{Error, degree_day_energy, hdd_met_office};
    let minimum = 5.0_f64;
    let maximum = 20.0;
    let base = 15.5;
    let hdd = hdd_met_office(minimum, maximum, base)?;
    let heat_loss_coefficient = 100.0; // W/K
    let energy = degree_day_energy(heat_loss_coefficient, hdd, 1.0)?;
    assert_eq!(hdd.to_bits(), 4.125_f64.to_bits());
    assert!(energy > 0.0);
    Ok::<(), Error>(())
    // README_BLOCK_1_END
}

#[test]
fn readme_rust_blocks_match_runnable_examples() {
    // Given README Rust blocks, when compared with their tests, then their bodies match.
    let blocks: Vec<_> = include_str!("../README.md")
        .split("```rust\n")
        .skip(1)
        .collect();
    assert_eq!(blocks.len(), 1);
    let block = blocks
        .first()
        .expect("quick start")
        .split_once("```")
        .expect("closed fence")
        .0;
    assert_eq!(block.lines().count(), 10);
    let source = include_str!("doc_examples.rs");
    let body = source
        .split_once("// README_BLOCK_1_START\n")
        .expect("start")
        .1
        .split_once("// README_BLOCK_1_END")
        .expect("end")
        .0;
    let normalized = |text: &str| {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(normalized(block), normalized(body));
}

fn field<'a>(text: &'a str, name: &str) -> &'a str {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .find_map(|(key, value)| (key.trim() == name).then_some(value.trim()))
        .expect("metadata field")
}

fn quoted_values(text: &str) -> Vec<&str> {
    text.split('"')
        .enumerate()
        .filter_map(|(index, value)| (index % 2 == 1).then_some(value))
        .collect()
}

#[test]
fn package_and_repository_metadata_meet_search_limits() {
    // Given package and repository metadata, when inspected, then limits and slugs hold.
    let package = include_str!("../Cargo.toml");
    assert!(field(package, "description").trim_matches('"').len() <= 200);
    let keywords = quoted_values(field(package, "keywords"));
    assert!(!keywords.is_empty() && keywords.len() <= 5);
    assert!(keywords.iter().all(|word| *word == word.to_lowercase()));
    let categories = quoted_values(field(package, "categories"));
    assert_ne!(categories.len(), 0);
    for category in categories {
        assert!(["science", "mathematics", "no-std"].contains(&category));
    }
    let metadata = include_str!("../docs/metadata.toml");
    assert!(field(metadata, "description").trim_matches('"').len() <= 350);
    let topics = metadata
        .split_once("topics = [")
        .expect("topics")
        .1
        .split_once(']')
        .expect("topics end")
        .0;
    let topics = quoted_values(topics);
    assert!(!topics.is_empty() && topics.len() <= 20);
    for topic in topics {
        assert!(
            topic
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        );
    }
    let phrases = metadata
        .split_once("search_phrases = [")
        .expect("phrases")
        .1
        .split_once(']')
        .expect("phrases end")
        .0;
    assert!((10..=20).contains(&quoted_values(phrases).len()));
}

#[test]
fn guide_pages_have_sections_and_matching_runnable_blocks() {
    // Given the first four tasks, when reading each guide, then its sections and tested block exist.
    let pages = [
        (
            "daily_heating_and_cooling_degree_days",
            include_str!("../docs/guide/daily-heating-and-cooling-degree-days.md"),
        ),
        (
            "degree_days_from_hourly_and_daily_temperatures",
            include_str!("../docs/guide/degree-days-from-hourly-and-daily-temperatures.md"),
        ),
        (
            "monthly_degree_days_erbs",
            include_str!("../docs/guide/monthly-degree-days-erbs.md"),
        ),
        (
            "balance_temperature_and_degree_day_energy",
            include_str!("../docs/guide/balance-temperature-and-degree-day-energy.md"),
        ),
    ];
    let source = include_str!("doc_examples.rs");
    for (name, page) in pages {
        assert!(page.lines().count() <= 70, "{name}");
        for section in [
            "## Compute",
            "## Inputs",
            "## Errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(section), "{name}: {section}");
        }
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "{name}");
        let block = blocks[0].split_once("```").expect("closed fence").0;
        let start = format!("// {name}_block_1_start\n");
        let end = format!("// {name}_block_1_end");
        let body = source
            .split_once(&start)
            .expect("test start")
            .1
            .split_once(&end)
            .expect("test end")
            .0;
        let normalized = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(normalized(block), normalized(body), "{name}");
    }
}

#[test]
fn daily_heating_and_cooling_degree_days_block_1() -> Result<(), ricemath_energy_basic::Error> {
    // Given daily extrema, when each daily method runs, then both degree-day quantities are finite.
    // daily_heating_and_cooling_degree_days_block_1_start
    use ricemath_energy_basic::{Error, cdd_mean, cdd_met_office, hdd_mean, hdd_met_office};
    use ricemath_energy_basic::{
        cdd_double_sine, cdd_single_sine, hdd_double_sine, hdd_single_sine,
    };
    let (minimum, maximum, next_minimum, base) = (5.0_f64, 20.0, 6.0, 15.5); // °C
    let heating = [
        hdd_mean(minimum, maximum, base)?,
        hdd_met_office(minimum, maximum, base)?,
        hdd_single_sine(minimum, maximum, base)?,
        hdd_double_sine(minimum, maximum, next_minimum, base)?,
    ];
    let cooling = [
        cdd_mean(minimum, maximum, base)?,
        cdd_met_office(minimum, maximum, base)?,
        cdd_single_sine(minimum, maximum, base)?,
        cdd_double_sine(minimum, maximum, next_minimum, base)?,
    ];
    println!("Mean, Met Office, single sine, double sine: HDD {heating:?}, CDD {cooling:?} °C·day");
    assert!(
        heating
            .iter()
            .chain(&cooling)
            .all(|dd| dd.is_finite() && *dd >= 0.0)
    );
    Ok::<(), Error>(())
    // daily_heating_and_cooling_degree_days_block_1_end
}

#[test]
fn degree_days_from_hourly_and_daily_temperatures_block_1()
-> Result<(), ricemath_energy_basic::Error> {
    // Given hourly samples and daily extrema, when summed, then a constant day gives equal heating DD.
    // degree_days_from_hourly_and_daily_temperatures_block_1_start
    use ricemath_energy_basic::{DailyMethod, DegreeDayKind, Error};
    use ricemath_energy_basic::{cdd_hourly, degree_day_sum, hdd_hourly};
    let hours = [10.0_f64; 24]; // °C, one sample per hour
    let days = [[10.0, 10.0]]; // °C, [minimum, maximum] per day
    let base = 18.0; // °C
    let heating = hdd_hourly(&hours, base)?;
    let cooling = cdd_hourly(&hours, base)?;
    let daily = degree_day_sum(&days, base, DegreeDayKind::Heating, DailyMethod::Mean)?;
    println!("Hourly HDD {heating}, CDD {cooling}; daily mean HDD {daily} °C·day");
    assert_eq!(heating.to_bits(), daily.to_bits());
    Ok::<(), Error>(())
    // degree_days_from_hourly_and_daily_temperatures_block_1_end
}

#[test]
fn monthly_degree_days_erbs_block_1() -> Result<(), ricemath_energy_basic::Error> {
    // Given monthly statistics, when Erbs runs, then heating minus cooling matches the monthly deficit.
    // monthly_degree_days_erbs_block_1_start
    use ricemath_energy_basic::{Error, cdd_monthly_erbs, hdd_monthly_erbs};
    let (mean, sigma, base, days) = (-12.0_f64, 1.0, 18.0, 30.0); // °C, K, °C, days
    let heating = hdd_monthly_erbs(mean, sigma, base, days)?;
    let cooling = cdd_monthly_erbs(mean, sigma, base, days)?;
    println!("Erbs HDD {heating}, CDD {cooling} °C·day for the month");
    assert!((heating - cooling - days * (base - mean)).abs() <= f64::EPSILON * heating);
    Ok::<(), Error>(())
    // monthly_degree_days_erbs_block_1_end
}

#[test]
fn balance_temperature_and_degree_day_energy_block_1() -> Result<(), ricemath_energy_basic::Error> {
    // Given gains and a heat loss coefficient, when computing energy and its inverse, then UA is recovered.
    // balance_temperature_and_degree_day_energy_block_1_start
    use ricemath_energy_basic::{
        Error, balance_point, degree_day_energy, hdd_mean, ua_from_energy,
    };
    let (setpoint, gains, ua) = (21.0_f64, 600.0, 200.0); // °C, W, W/K
    let base = balance_point(setpoint, gains, ua)?;
    let dd = hdd_mean(5.0, 15.0, base)?; // °C extrema; result °C·day
    let efficiency = 1.0; // ratio, not percent
    let energy = degree_day_energy(ua, dd, efficiency)?; // Wh
    let recovered = ua_from_energy(energy, dd, efficiency)?; // W/K
    println!("Base {base} °C, HDD {dd} °C·day, energy {energy} Wh, UA {recovered} W/K");
    assert_eq!(ua.to_bits(), recovered.to_bits());
    Ok::<(), Error>(())
    // balance_temperature_and_degree_day_energy_block_1_end
}

#[test]
fn readme_and_guide_links_resolve_and_index_covers_tasks() {
    // Given the README and guides, when following local links, then targets exist and the index covers each task.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).expect("README");
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).expect("guide index");
    assert!(index.contains("## Which function do I need?"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).expect("guides") {
        let path = entry.expect("guide entry").path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).expect("page");
        for link in text.split("](").skip(1) {
            let target = link.split_once(')').expect("link end").0;
            assert!(!target.contains("://"), "external link: {target}");
            let file = target.split('#').next().expect("link path");
            let resolved = page.parent().expect("page folder").join(file);
            assert!(resolved.exists(), "{}: {target}", page.display());
            assert!(resolved.canonicalize().expect("target").starts_with(root));
            if page.ends_with("README.md") && file.starts_with("docs/guide/") {
                let name = file.strip_prefix("docs/guide/").expect("guide prefix");
                assert!(index.contains(&format!("]({name})")), "index missing {name}");
            }
        }
    }
    assert!(readme.contains("docs/guide/index.md"));
}
