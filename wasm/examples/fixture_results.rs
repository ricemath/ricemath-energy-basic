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
<<<<<<< HEAD
fn append_list(args: &mut Vec<f64>, values: Vec<f64>, width: usize) -> Result<()> {
    args.push((values.len() / width).to_string().parse()?);
    args.extend(values);
    Ok(())
}
fn extra_arguments(file: &str, fields: &[&str]) -> Result<(String, Vec<f64>, String)> {
    let name = column(fields, 0)?;
    let mut args;
    let expected;
    let kind = |text: &str| if text == "cooling" { 1.0 } else { 0.0 };
    if file.starts_with("bins") || file.starts_with("variable_base") {
        args = numbers(column(fields, 2)?)?;
        if name == "degree_days_from_bins" || name == "degree_day_regression" {
            args.push(kind(column(fields, 1)?));
        } else if name == "variable_base_fit" {
            args.insert(0, kind(column(fields, 1)?));
        }
        append_list(&mut args, numbers(column(fields, 3)?)?, 1)?;
        append_list(&mut args, numbers(column(fields, 4)?)?, 1)?;
        expected = column(fields, 5)?;
    } else if file.starts_with("rc1_series") || file.starts_with("rc2_series") {
        let two = file.starts_with("rc2");
        args = numbers(column(fields, if two { 2 } else { 1 })?)?;
        let lists = column(fields, if two { 3 } else { 2 })?
            .split('|')
            .map(numbers)
            .collect::<Result<Vec<_>>>()?;
        let len = lists.first().ok_or("missing list")?.len();
        for list in lists {
            append_list(&mut args, list, 1)?;
        }
        append_list(
            &mut args,
            vec![0.0; len * if two { 2 } else { 1 }],
            if two { 2 } else { 1 },
        )?;
        expected = if two { column(fields, 4)? } else { "ok" };
    } else {
        args = numbers(column(fields, 1)?)?;
        expected = column(fields, 2)?;
        if name == "degree_days_hitchin_months" {
            let [mean, base, k, days] = args.as_slice() else {
                return Err("wrong month shape".into());
            };
            args = vec![*base, *k, 0.0, 1.0, *mean, *days];
        } else if name == "ach_from_decay_series" {
            let parts = column(fields, 1)?
                .split(';')
                .map(numbers)
                .collect::<Result<Vec<_>>>()?;
            args = parts.get(2).ok_or("missing background")?.clone();
            for part in parts.iter().take(2) {
                append_list(&mut args, part.clone(), 1)?;
            }
        } else if name == "neutral_level" || name == "stack_flows" {
            let leaks = args.split_off(4);
            let len = leaks.len() / 3;
            append_list(&mut args, leaks, 3)?;
            if name == "stack_flows" {
                append_list(&mut args, vec![0.0; len], 1)?;
            }
        }
    }
    Ok((name.into(), args, expected.into()))
=======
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
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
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
<<<<<<< HEAD
fn emit<T: Float>(file: &str, text: &str, out: &mut impl Write) -> Result<(usize, bool)> {
=======
fn row_arguments<'a>(
    file: &str,
    fields: &[&'a str],
    columns: &[&str],
    cutoff: bool,
) -> Result<(&'a str, Vec<f64>, &'a str)> {
    let get = |name| -> Result<&str> {
        column(
            fields,
            columns
                .iter()
                .position(|c| *c == name)
                .ok_or("missing header")?,
        )
    };
    let result = if file.starts_with("neutral_level") {
        let function = column(fields, 0)?;
        let raw = numbers(column(fields, 1)?)?;
        let (scalars, leaks) = raw.split_at(4);
        let mut args = scalars.to_vec();
        args.push(leaks.len().to_string().parse()?);
        args.extend(leaks);
        (function, args, column(fields, 2)?)
    } else if file.starts_with("bins") {
        let function = column(fields, 0)?;
        let lists = format!("{}|{}", column(fields, 3)?, column(fields, 4)?);
        (
            function,
            extended_arguments(function, column(fields, 2)?, &lists, column(fields, 1)?)?,
            column(fields, 5)?,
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
            column(fields, 0)?,
            numbers(column(fields, 1)?)?,
            column(fields, 2)?,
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
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
    let mut columns = Vec::new();
    let mut count = 0;
    let mut valid = true;
    for (line_number, line) in text.lines().enumerate() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        if fields.first() == Some(&"function") {
            columns = fields;
            continue;
        }
<<<<<<< HEAD
        let get = |name| -> Result<&str> {
            column(
                &fields,
                columns
                    .iter()
                    .position(|c| *c == name)
                    .ok_or("missing header")?,
            )
        };
        let (function, args, expected) = if file.starts_with("values") {
            let name = get("function")?;
            (
                name.to_owned(),
                arguments(name, get("variant")?, get("args")?, get("list")?)?,
                get("error")?.to_owned(),
            )
        } else {
            extra_arguments(file, &fields)?
        };
=======
        let (function, args, expected) = row_arguments(file, &fields, &columns, cutoff)?;
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
        let number = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == function.as_bytes())
            .ok_or("unknown function")?;
        let mut values = Vec::new();
        let (code, field) = outcome::<T>(u32::try_from(number)?, &args, &mut values)?;
        let matches = match expected.as_str() {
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
<<<<<<< HEAD
const FILES: [(&str, &str); 22] = [
    (
        "values.tsv",
        include_str!("../../tests/fixtures/values.tsv"),
    ),
    (
        "sine_cutoff.tsv",
        include_str!("../../tests/data/sine_cutoff.tsv"),
    ),
    ("bins.tsv", include_str!("../../tests/data/bins.tsv")),
    ("hitchin.tsv", include_str!("../../tests/data/hitchin.tsv")),
    (
        "neutral_level.tsv",
        include_str!("../../tests/data/neutral_level.tsv"),
    ),
    (
        "rc1_series.tsv",
        include_str!("../../tests/data/rc1_series.tsv"),
    ),
    (
        "rc2_series.tsv",
        include_str!("../../tests/data/rc2_series.tsv"),
    ),
    (
        "tracer_gas.tsv",
        include_str!("../../tests/data/tracer_gas.tsv"),
    ),
    (
        "triangle.tsv",
        include_str!("../../tests/data/triangle.tsv"),
    ),
    (
        "variable_base.tsv",
        include_str!("../../tests/data/variable_base.tsv"),
    ),
    (
        "wind_profile.tsv",
        include_str!("../../tests/data/wind_profile.tsv"),
    ),
    (
        "values_f32.tsv",
        include_str!("../../tests/fixtures/values_f32.tsv"),
    ),
    (
        "sine_cutoff_f32.tsv",
        include_str!("../../tests/data/sine_cutoff_f32.tsv"),
    ),
    (
        "bins_f32.tsv",
        include_str!("../../tests/data/bins_f32.tsv"),
    ),
    (
        "hitchin_f32.tsv",
        include_str!("../../tests/data/hitchin_f32.tsv"),
    ),
    (
        "neutral_level_f32.tsv",
        include_str!("../../tests/data/neutral_level_f32.tsv"),
    ),
    (
        "rc1_series_f32.tsv",
        include_str!("../../tests/data/rc1_series_f32.tsv"),
    ),
    (
        "rc2_series_f32.tsv",
        include_str!("../../tests/data/rc2_series_f32.tsv"),
    ),
    (
        "tracer_gas_f32.tsv",
        include_str!("../../tests/data/tracer_gas_f32.tsv"),
    ),
    (
        "triangle_f32.tsv",
        include_str!("../../tests/data/triangle_f32.tsv"),
    ),
    (
        "variable_base_f32.tsv",
        include_str!("../../tests/data/variable_base_f32.tsv"),
    ),
    (
        "wind_profile_f32.tsv",
        include_str!("../../tests/data/wind_profile_f32.tsv"),
    ),
];
=======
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
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
fn main() -> Result<()> {
    let mut out = io::stdout().lock();
    let mut counts = [0; 2];
    let mut valid = true;
    for (file, text) in FILES {
        let single = file.contains("_f32");
        let (count, ok) = if single {
            emit::<f32>(file, text, &mut out)?
        } else {
            emit::<f64>(file, text, &mut out)?
        };
        *counts.get_mut(usize::from(single)).ok_or("missing count")? += count;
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
<<<<<<< HEAD
    if !valid || counts != [6766, 6758] {
=======
    let expected = if excel { 6469 } else { 2526 };
    if !valid || counts != [expected, expected] {
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
        return Err(format!("fixture validation failed: counts {counts:?}").into());
    }
    Ok(())
}
