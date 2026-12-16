//! Emit native results of the 5R1C and RC network calls for the Node replay `wasm/tests/x24.mjs`.
use ricemath_energy_basic::Float;
use ricemath_energy_basic_wasm::{Fault, call_network};
use std::io::{self, Write};

fn bits(values: &[f64]) -> String {
    let words: Vec<_> = values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect();
    words.join(",")
}

fn emit<T: Float>(precision: &str, function: u32, args: &[f64]) -> io::Result<()> {
    let mut values = Vec::new();
    let (code, results) = match call_network::<T>(function, args, &mut values) {
        Ok(()) => (0, bits(&values)),
        Err(Fault::Code(code, _)) => (code, "-".into()),
        Err(Fault::BadCall(_)) => (100, "-".into()),
    };
    writeln!(
        io::stdout(),
        "{precision}\t{function}\t{}\t{code}\t{results}",
        bits(args)
    )
}

#[rustfmt::skip]
fn main() -> io::Result<()> {
    let step = [60.0, 1500.0, 25.0, 1100.0, 90.0, 16.5e6, 3600.0, 19.0, 18.0, -3.5, 420.0, 610.0, 230.0];
    // Three nodes: n, capacitance, g_out, g by rows.
    let net = [3.0, 1.0e5, 2.0e6, 5.0e6, 40.0, 0.0, 12.0, 0.0, 300.0, 0.0, 300.0, 0.0, 150.0, 0.0, 150.0, 0.0];
    let demand = [&step[..], &[21.0]].concat();
    let steady = [&net[..], &[-5.0, 500.0, 0.0, 100.0]].concat();
    let advance = [&net[..], &[3600.0, 20.0, 18.0, 15.0, -5.0, 500.0, 0.0, 100.0]].concat();
    let mut bad = step;
    bad[1] = 0.0;
    let gains = [350.0, 800.0, 0.5, 2.5, 9.0, 4.0, 9.1];
    let cases: [(u32, &[f64]); 10] = [(0, &step), (1, &step), (2, &demand), (3, &gains), (4, &steady), (5, &net), (6, &advance), (7, &advance), (0, &bad), (8, &[])];
    for (function, args) in cases {
        emit::<f64>("f64", function, args)?;
        emit::<f32>("f32", function, args)?;
    }
    Ok(())
}
