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
fn append_list(args: &mut Vec<f64>, values: Vec<f64>, width: usize) -> Result<()> {
    args.push((values.len() / width).to_string().parse()?);
    args.extend(values);
    Ok(())
}
/// Calls 60 to 67 from the rows of `tests/data/iso13790.tsv` and `tests/data/rc_network.tsv`.
fn x24_arguments(file: &str, kind: &str, fields: &[&str]) -> Result<(String, Vec<f64>, String)> {
    if file.starts_with("iso13790") {
        let function = match kind {
            "cn" => "iso13790_5r1c_step_cn",
            "exact" => "iso13790_5r1c_step_exact",
            "demand" => "iso13790_5r1c_demand_cn",
            _ => "iso13790_gain_split",
        };
        let mut args = if kind == "split" {
            Vec::new()
        } else {
            numbers(column(fields, 1)?)?
        };
        let mut rest = numbers(column(fields, 2)?)?;
        if kind == "cn" || kind == "exact" {
            rest.truncate(7);
        }
        args.extend(rest);
        return Ok((function.into(), args, "ok".into()));
    }
    let parts: Vec<_> = column(fields, 2)?.split('|').collect();
    let part = |i: usize| -> Result<Vec<f64>> { numbers(column(&parts, i)?) };
    let (cap, g_out, g) = (part(0)?, part(1)?, part(2)?);
    let mut args = vec![cap.len().to_string().parse()?];
    args.extend(cap);
    args.extend(g_out);
    args.extend(g);
    let (t_out, heat) = (part(4)?, part(3)?);
    match kind {
        "steady" => {
            args.extend(t_out);
            args.extend(heat);
        }
        "tau" => {}
        _ => {
            args.extend(part(6)?);
            args.extend(part(5)?);
            args.extend(t_out);
            args.extend(heat);
        }
    }
    Ok((
        format!(
            "rc_network_{}",
            match kind {
                "steady" => "steady",
                "tau" => "time_constants",
                "exact" => "step_exact",
                _ => "step_cn",
            }
        ),
        args,
        "ok".into(),
    ))
}
fn extra_arguments(file: &str, fields: &[&str]) -> Result<(String, Vec<f64>, String)> {
    let name = column(fields, 0)?;
    if file.starts_with("iso13790") || file.starts_with("rc_network") {
        return x24_arguments(file, name, fields);
    }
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
fn emit<T: Float>(file: &str, text: &str, out: &mut impl Write) -> Result<(usize, bool)> {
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
macro_rules! fixtures {
    ($($name:literal => $folder:literal),+ $(,)?) => {
        const FILES: [(&str, &str); 22] = [
            $( (concat!($name, ".tsv"), include_str!(concat!("../../tests/", $folder, "/", $name, ".tsv"))),
               (concat!($name, "_f32.tsv"), include_str!(concat!("../../tests/", $folder, "/", $name, "_f32.tsv"))), )+
        ];
    };
}
fixtures! {
    "values" => "fixtures",
    "sine_cutoff" => "data",
    "bins" => "data",
    "hitchin" => "data",
    "neutral_level" => "data",
    "rc1_series" => "data",
    "rc2_series" => "data",
    "tracer_gas" => "data",
    "triangle" => "data",
    "variable_base" => "data",
    "wind_profile" => "data",
}
const X24_FILES: [(&str, &str); 2] = [
    (
        "iso13790.tsv",
        include_str!("../../tests/data/iso13790.tsv"),
    ),
    (
        "rc_network.tsv",
        include_str!("../../tests/data/rc_network.tsv"),
    ),
];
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
    // The 5R1C and N-node rows are opt-in: the ports that replay the default stream
    // (Python, Perl, MATLAB, Excel) do not bind these functions yet.
    let x24 = std::env::args().any(|arg| arg == "--x24");
    for (file, text) in X24_FILES.into_iter().filter(|_| x24) {
        let (count, ok) = emit::<f64>(file, text, &mut out)?;
        let (count32, ok32) = emit::<f32>(file, text, &mut out)?;
        counts[0] += count;
        counts[1] += count32;
        valid &= ok && ok32;
    }
    writeln!(out, "END {}", counts.iter().sum::<usize>())?;
    let extra = if x24 { 76 } else { 0 };
    if !valid || counts != [6766 + extra, 6758 + extra] {
        return Err(format!("fixture validation failed: counts {counts:?}").into());
    }
    Ok(())
}
