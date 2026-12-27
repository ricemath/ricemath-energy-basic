//! WebAssembly calls 68 and 69: the heating energy of a year, over the C functions.
//! Call 68 takes 12 means, 12 sigmas, leap year (0 or 1), `t_set`, gains, ua, efficiency and gives
//! base temperature, 12 degree days, degree days of the year, 12 energies, energy of the year,
//! heat and mean power (29 numbers). Call 69 takes degree days, ua, efficiency and gives heat
//! and energy.
use super::{EMPTY_DETAIL, Fault};
use ricemath_energy_basic::Float;
use ricemath_energy_basic_capi::{
    self as capi, RmEnergybasicHeatingDegreeDays, RmEnergybasicHeatingYear,
};

/// First call number of this part.
pub(crate) const FIRST: u32 = 68;

fn status(code: i32, detail: Box<capi::RmEnergybasicErrorDetail>) -> Result<(), Fault> {
    if code == 0 {
        Ok(())
    } else {
        Err(Fault::Code(code, detail))
    }
}

macro_rules! part {
    ($name:ident, $t:ty; $year:ident, $dd:ident) => {
        mod $name {
            use super::*;

            pub(super) fn call(
                function: u32,
                args: &[f64],
                out: &mut Vec<f64>,
            ) -> Result<(), Fault> {
                let mut detail = Box::new(EMPTY_DETAIL);
                let v: Vec<$t> = args.iter().map(|a| <$t>::from_f64(*a)).collect();
                match (function, v.as_slice()) {
                    (68, [head @ .., leap, t_set, gains, ua, efficiency]) if head.len() == 24 => {
                        let (means, sigmas) = head.split_at(12);
                        let z = <$t>::from_f64(0.0);
                        let mut r = RmEnergybasicHeatingYear {
                            base_temperature: z,
                            degree_days: [z; 12],
                            degree_days_year: z,
                            energy_kwh_months: [z; 12],
                            energy_kwh_year: z,
                            heat_kwh_year: z,
                            mean_power_w: z,
                        };
                        let leap_year = i32::from(leap.to_f64() != 0.0);
                        // SAFETY: the lists hold 12 values each and all pointers are live locals.
                        let code = unsafe {
                            capi::$year(
                                means.as_ptr(),
                                12,
                                sigmas.as_ptr(),
                                12,
                                leap_year,
                                *t_set,
                                *gains,
                                *ua,
                                *efficiency,
                                &raw mut r,
                                &raw mut *detail,
                            )
                        };
                        status(code, detail)?;
                        out.push(r.base_temperature.to_f64());
                        out.extend(r.degree_days.iter().map(|x| x.to_f64()));
                        out.push(r.degree_days_year.to_f64());
                        out.extend(r.energy_kwh_months.iter().map(|x| x.to_f64()));
                        out.extend(
                            [r.energy_kwh_year, r.heat_kwh_year, r.mean_power_w]
                                .map(|x| x.to_f64()),
                        );
                        Ok(())
                    }
                    (69, [degree_days_year, ua, efficiency]) => {
                        let z = <$t>::from_f64(0.0);
                        let mut r = RmEnergybasicHeatingDegreeDays {
                            heat_kwh: z,
                            energy_kwh: z,
                        };
                        // SAFETY: all pointers are live locals.
                        let code = unsafe {
                            capi::$dd(
                                *degree_days_year,
                                *ua,
                                *efficiency,
                                &raw mut r,
                                &raw mut *detail,
                            )
                        };
                        status(code, detail)?;
                        out.extend([r.heat_kwh, r.energy_kwh].map(|x| x.to_f64()));
                        Ok(())
                    }
                    (68 | 69, _) => Err(Fault::BadCall("wrong argument count")),
                    _ => Err(Fault::BadCall("unknown function number")),
                }
            }
        }
    };
}
part!(f64_part, f64; rm_energybasic_heating_energy_year, rm_energybasic_heating_energy_from_degree_days);
part!(f32_part, f32; rm_energybasic_heating_energy_year_f32, rm_energybasic_heating_energy_from_degree_days_f32);

/// Calls function 68 or 69 in the precision selected by `T`; clears `out` first.
pub(crate) fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if T::MANTISSA_DIGITS == 24 {
        f32_part::call(function, args, out)
    } else {
        f64_part::call(function, args, out)
    }
}

#[cfg(test)]
mod tests {
    use super::call;
    use ricemath_energy_basic::whole_task;

    fn year_args(leap: f64, ua: f64) -> Vec<f64> {
        let mut a = vec![5.0; 12];
        a.extend([2.0; 12]);
        a.extend([leap, 20.0, 0.0, ua, 3.0]);
        a
    }

    #[test]
    fn year_matches_rust_bits_and_names_bad_input() {
        let mut out = Vec::new();
        call::<f64>(68, &year_args(1.0, 150.0), &mut out).unwrap();
        let r = whole_task::heating_energy_year(
            &[5.0_f64; 12],
            &[2.0; 12],
            true,
            20.0,
            0.0,
            150.0,
            3.0,
        )
        .unwrap();
        assert_eq!(out.len(), 29);
        assert_eq!(out[0].to_bits(), r.base_temperature.to_bits());
        assert_eq!(out[13].to_bits(), r.degree_days_year.to_bits());
        assert_eq!(out[27].to_bits(), r.heat_kwh_year.to_bits());
        assert_eq!(out[26].to_bits(), r.energy_kwh_year.to_bits());
        let e = call::<f64>(68, &year_args(1.0, f64::NAN), &mut out).unwrap_err();
        let super::Fault::Code(code, detail) = e else {
            panic!("expected a C status");
        };
        assert_eq!(code, 1 + 256 * 8);
        assert_eq!(detail.field.first().map(|c| c.to_ne_bytes()), Some(*b"u"));
        assert_eq!(out, Vec::<f64>::new());
        assert!(call::<f64>(68, &[1.0], &mut out).is_err());
    }

    #[test]
    fn degree_days_matches_rust_bits_f32_and_f64() {
        let mut out = Vec::new();
        call::<f64>(69, &[2000.0, 200.0, 0.8], &mut out).unwrap();
        let (h, e) = whole_task::heating_energy_from_degree_days(2000.0_f64, 200.0, 0.8).unwrap();
        assert_eq!(
            (out[0].to_bits(), out[1].to_bits()),
            (h.to_bits(), e.to_bits())
        );
        call::<f32>(69, &[2000.0, 200.0, 0.8], &mut out).unwrap();
        let (h, e) = whole_task::heating_energy_from_degree_days(2000.0_f32, 200.0, 0.8).unwrap();
        assert_eq!(
            (out[0].to_bits(), out[1].to_bits()),
            (f64::from(h).to_bits(), f64::from(e).to_bits())
        );
        assert!(call::<f64>(69, &[-1.0, 200.0, 0.8], &mut out).is_err());
    }
}
