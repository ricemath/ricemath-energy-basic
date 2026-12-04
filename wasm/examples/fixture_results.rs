//! Emit native ABI results and validate fixture outcomes for the Node replay.
use ricemath_energy_basic::Float;
use ricemath_energy_basic_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;
fn numbers(text: &str) -> Result<Vec<f64>> {
    if matches!(text, "" | "-" | "()") {
        return Ok(Vec::new());
    }
    text.split([';', ','])
        .map(|s| Ok(s.parse::<f64>()?))
        .collect()
}
fn column<'a>(fields: &[&'a str], index: usize) -> Result<&'a str> {
    fields
        .get(index)
        .copied()
        .ok_or_else(|| "missing column".into())
}
fn arguments(function: &str, variant: &str, args: &str, list: &str) -> Result<Vec<f64>> {
    let mut args = numbers(args)?;
    let lists = list.split('|').map(numbers).collect::<Result<Vec<_>>>()?;
    if function == "power_law_fit" {
        let [dp, q] = lists.as_slice() else {
            return Err("expected two lists".into());
        };
        args = vec![dp.len().to_string().parse()?, q.len().to_string().parse()?];
    } else if function == "degree_day_sum" {
        let (kind, method) = variant.split_once('/').ok_or("missing selectors")?;
        args.push(match kind {
            "heating" => 0.0,
            "cooling" => 1.0,
            _ => return Err("unknown kind".into()),
        });
        args.push(match method {
            "mean" => 0.0,
            "met_office" => 1.0,
            "single_sine" => 2.0,
            _ => return Err("unknown method".into()),
        });
    }
    args.extend(lists.into_iter().flatten());
    Ok(args)
}
fn extended_arguments(function: &str, args: &str, list: &str, variant: &str) -> Result<Vec<f64>> {
    let mut a = numbers(args)?;
    let lists = list.split('|').map(numbers).collect::<Result<Vec<_>>>()?;
    if function == "degree_days_from_bins" {
        a.push(if variant == "cooling" { 1.0 } else { 0.0 });
    }
    a.extend(
        lists
            .iter()
            .map(|v| v.len().to_string().parse::<f64>())
            .collect::<core::result::Result<Vec<_>, _>>()?,
    );
    a.extend(lists.into_iter().flatten());
    Ok(a)
}
fn bits(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn outcome<T: Float>(number: u32, args: &[f64], values: &mut Vec<f64>) -> Result<(i32, String)> {
    match call::<T>(number, args, values) {
        Ok(()) => Ok((0, String::new())),
        Err(Fault::Code(code, detail)) => {
            let bytes = detail
                .field
                .iter()
                .take_while(|b| **b != 0)
                .map(|b| b.to_ne_bytes()[0])
                .collect();
            Ok((code, String::from_utf8(bytes)?))
        }
        Err(Fault::BadCall(_)) => Ok((100, String::new())),
    }
}
fn row_arguments<'a>(
    file: &str,
    fields: &[&'a str],
    columns: &[&str],
    cutoff: bool,
) -> Result<(&'a str, Vec<f64>, &'a str)> {
    let get = |name| -> Result<&str> {
        column(
            &fields,
            columns
                .iter()
                .position(|c| *c == name)
                .ok_or("missing header")?,
        )
    };
    let result = if file.starts_with("neutral_level") {
        let function = column(&fields, 0)?;
        let raw = numbers(column(&fields, 1)?)?;
        let (scalars, leaks) = raw.split_at(4);
        let mut args = scalars.to_vec();
        args.push(leaks.len().to_string().parse()?);
        args.extend(leaks);
        (function, args, column(&fields, 2)?)
    } else if file.starts_with("bins") {
        let function = column(&fields, 0)?;
        let lists = format!("{}|{}", column(&fields, 3)?, column(&fields, 4)?);
        (
            function,
            extended_arguments(function, column(&fields, 2)?, &lists, column(&fields, 1)?)?,
            column(&fields, 5)?,
        )
    } else if file.starts_with("rc1_series") {
        let function = get("function")?;
        (
            function,
            extended_arguments(function, get("args")?, get("lists")?, "")?,
            "-",
        )
    } else if file.starts_with("rc2_series") {
        let function = get("function")?;
        (
            function,
            extended_arguments(function, get("args")?, get("list")?, "")?,
            get("error")?,
        )
    } else if cutoff {
        (
            column(&fields, 0)?,
            numbers(column(&fields, 1)?)?,
            column(&fields, 2)?,
        )
    } else {
        let name = get("function")?;
        (
            name,
            arguments(name, get("variant")?, get("args")?, get("list")?)?,
            get("error")?,
        )
    };
    Ok(result)
}
fn emit<T: Float>(
    file: &str,
    text: &str,
    cutoff: bool,
    out: &mut impl Write,
) -> Result<(usize, bool)> {
    let mut columns = Vec::new();
    let mut count = 0;
    let mut valid = true;
    for (line_number, line) in text.lines().enumerate() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        if !cutoff && fields.first() == Some(&"function") {
            columns = fields;
            continue;
        }
        let (function, args, expected) = row_arguments(file, &fields, &columns, cutoff)?;
        let number = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == function.as_bytes())
            .ok_or("unknown function")?;
        let mut values = Vec::new();
        let (code, field) = outcome::<T>(u32::try_from(number)?, &args, &mut values)?;
        let matches = match expected {
            "-" | "ok" => code == 0,
            "NoValue" => code & 255 == 2,
            name => code & 255 == 1 && field == name.strip_prefix("InvalidInput:").unwrap_or(name),
        };
        if !matches {
            writeln!(
                io::stderr().lock(),
                "{file}:{}: {line}: code={code}, field={field}",
                line_number + 1
            )?;
            valid = false;
        }
        let precision = if T::MANTISSA_DIGITS == 24 {
            "f32"
        } else {
            "f64"
        };
        let results = if code == 0 { bits(&values) } else { "-".into() };
        let field = if field.is_empty() { "-" } else { &field };
        writeln!(
            out,
            "R\t{precision}\t{function}\t{file}:{}\t{}\t{code}\t{results}\t{field}",
            line_number + 1,
            bits(&args)
        )?;
        count += 1;
    }
    Ok((count, valid))
}
fn emit_extra(out: &mut impl Write, counts: &mut [usize; 2], valid: &mut bool) -> Result<()> {
    let extra = [
        (
            "neutral_level.tsv",
            include_str!("../../tests/data/neutral_level.tsv"),
            "neutral_level_f32.tsv",
            include_str!("../../tests/data/neutral_level_f32.tsv"),
            true,
        ),
        (
            "rc1_series.tsv",
            include_str!("../../tests/data/rc1_series.tsv"),
            "rc1_series_f32.tsv",
            include_str!("../../tests/data/rc1_series_f32.tsv"),
            false,
        ),
        (
            "rc2_series.tsv",
            include_str!("../../tests/data/rc2_series.tsv"),
            "rc2_series_f32.tsv",
            include_str!("../../tests/data/rc2_series_f32.tsv"),
            false,
        ),
        (
            "bins.tsv",
            include_str!("../../tests/data/bins.tsv"),
            "bins_f32.tsv",
            include_str!("../../tests/data/bins_f32.tsv"),
            true,
        ),
    ];
    for (file, text, twin, twin_text, cutoff) in extra {
        let (count, ok) = emit::<f64>(file, text, cutoff, out)?;
        counts[0] += count;
        *valid &= ok;
        let (count, ok) = emit::<f32>(twin, twin_text, cutoff, out)?;
        counts[1] += count;
        *valid &= ok;
    }
    Ok(())
}
fn main() -> Result<()> {
    let mut out = io::stdout().lock();
    let files = [
        (
            "values.tsv",
            include_str!("../../tests/fixtures/values.tsv"),
            false,
        ),
        (
            "sine_cutoff.tsv",
            include_str!("../../tests/data/sine_cutoff.tsv"),
            true,
        ),
        (
            "values_f32.tsv",
            include_str!("../../tests/fixtures/values_f32.tsv"),
            false,
        ),
        (
            "sine_cutoff_f32.tsv",
            include_str!("../../tests/data/sine_cutoff_f32.tsv"),
            true,
        ),
    ];
    let mut counts = [0; 2];
    let mut valid = true;
    for (index, (file, text, cutoff)) in files.into_iter().enumerate() {
        let (count, ok) = if index < 2 {
            emit::<f64>(file, text, cutoff, &mut out)?
        } else {
            emit::<f32>(file, text, cutoff, &mut out)?
        };
        let total = counts
            .get_mut(usize::from(index >= 2))
            .ok_or("missing count")?;
        *total += count;
        valid &= ok;
    }
    // Opt-in extension keeps the fixture contract of the other language bindings stable.
    let excel = std::env::args().any(|arg| arg == "--excel");
    if excel {
        let triangle = include_str!("../../tests/data/triangle.tsv");
        let twin = include_str!("../../tests/data/triangle_f32.tsv");
        let (count, ok) = emit::<f64>("triangle.tsv", triangle, true, &mut out)?;
        counts[0] += count;
        valid &= ok;
        let (count, ok) = emit::<f32>("triangle_f32.tsv", twin, true, &mut out)?;
        counts[1] += count;
        valid &= ok;
    }
    if excel {
        emit_extra(&mut out, &mut counts, &mut valid)?;
    }
    writeln!(out, "END {}", counts.iter().sum::<usize>())?;
    let expected = if excel { 6469 } else { 2526 };
    if !valid || counts != [expected, expected] {
        return Err(format!("fixture validation failed: counts {counts:?}").into());
    }
    Ok(())
}
