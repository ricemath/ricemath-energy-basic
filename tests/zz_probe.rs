//! Probe.
#![allow(unused_imports)]
use ricemath_energy_basic::*;
#[test]
fn probe() {
    {  println!("OUT hdd_mean => {:?}", hdd_mean(5.0_f64, 20.0, 15.5)); }
    {  println!("OUT cdd_mean => {:?}", cdd_mean(15.0_f64, 30.0, 22.0)); }
    {  println!("OUT hdd_met_office => {:?}", hdd_met_office(5.0_f64, 20.0, 15.5)); }
    {  println!("OUT cdd_met_office => {:?}", cdd_met_office(15.0_f64, 30.0, 22.0)); }
    {  println!("OUT hdd_single_sine => {:?}", hdd_single_sine(5.0_f64, 20.0, 15.5)); }
    {  println!("OUT cdd_single_sine => {:?}", cdd_single_sine(15.0_f64, 30.0, 22.0)); }
    {  println!("OUT hdd_double_sine => {:?}", hdd_double_sine(5.0_f64, 20.0, 7.0, 15.5)); }
    {  println!("OUT cdd_double_sine => {:?}", cdd_double_sine(15.0_f64, 30.0, 17.0, 22.0)); }
    { let temps = [8.0_f64, 7.0, 6.5, 6.0, 6.5, 8.0, 10.0, 12.0]; println!("OUT hdd_hourly => {:?}", hdd_hourly(&temps, 15.5)); }
    { let temps = [20.0_f64, 22.5, 25.0, 27.0, 26.0, 23.0]; println!("OUT cdd_hourly => {:?}", cdd_hourly(&temps, 22.0)); }
    { let days = [[5.0_f64, 12.0], [3.0, 10.0], [6.0, 14.0]]; println!("OUT degree_day_sum => {:?}", degree_day_sum(&days, 15.5, DegreeDayKind::Heating, DailyMethod::MetOffice)); }
    {  println!("OUT hdd_monthly_erbs => {:?}", hdd_monthly_erbs(4.0_f64, 3.0, 15.5, 31.0)); }
    {  println!("OUT cdd_monthly_erbs => {:?}", cdd_monthly_erbs(24.0_f64, 2.5, 22.0, 31.0)); }
    {  println!("OUT balance_point => {:?}", balance_point(20.0_f64, 1500.0, 250.0)); }
    {  println!("OUT degree_day_energy => {:?}", degree_day_energy(250.0_f64, 2400.0, 0.9)); }
    {  println!("OUT ua_from_energy => {:?}", ua_from_energy(16_000_000.0_f64, 2400.0, 0.9)); }
    {  println!("OUT stack_pressure => {:?}", stack_pressure(1.29_f64, 9.81, 5.0, 293.15, 273.15)); }
    {  println!("OUT wind_pressure => {:?}", wind_pressure(1.2_f64, 0.6, 5.0)); }
    {  println!("OUT power_law_flow => {:?}", power_law_flow(0.05_f64, 0.65, 4.0)); }
    {  println!("OUT leakage_area => {:?}", leakage_area(0.05_f64, 0.65, 4.0, 1.2, 1.0)); }
    {  println!("OUT superpose_flows => {:?}", superpose_flows(0.03_f64, 0.04, 0.65, 0.0)); }
    {  println!("OUT sherman_grimsrud_flow => {:?}", sherman_grimsrud_flow(500.0_f64, 20.0, 5.0, 0.000145, 0.000104)); }
    {  println!("OUT enhanced_flow => {:?}", enhanced_flow(0.05_f64, 0.65, 20.0, 5.0, 0.0001, 0.0001, 0.8)); }
    {  println!("OUT air_changes_per_hour => {:?}", air_changes_per_hour(0.05_f64, 300.0)); }
    { let dp = [10.0_f64, 20.0, 30.0, 40.0, 50.0]; let q = [0.045, 0.07, 0.092, 0.11, 0.128]; println!("OUT power_law_fit => {:?}", power_law_fit(&dp, &q)); }
    {  println!("OUT rc1_time_constant => {:?}", rc1_time_constant(0.005_f64, 2.0e7)); }
    {  println!("OUT rc1_steady => {:?}", rc1_steady(0.005_f64, 0.0, 2000.0)); }
    {  println!("OUT rc1_step => {:?}", rc1_step(0.005_f64, 2.0e7, 3600.0, 5.0, 0.0, 2000.0)); }
    {  println!("OUT rc1_heat_for_setpoint => {:?}", rc1_heat_for_setpoint(0.005_f64, 2.0e7, 3600.0, 10.0, 0.0, 20.0)); }
    { let net = TwoNode { c_air: 5.0e5_f64, c_mass: 2.0e7, g_air_out: 100.0, g_air_mass: 300.0, g_mass_out: 20.0 }; println!("OUT two_node_steady => {:?}", two_node_steady(&net, 0.0, 1000.0, 500.0)); }
    { let net = TwoNode { c_air: 5.0e5_f64, c_mass: 2.0e7, g_air_out: 100.0, g_air_mass: 300.0, g_mass_out: 20.0 }; println!("OUT two_node_time_constants => {:?}", two_node_time_constants(&net)); }
    { let net = TwoNode { c_air: 5.0e5_f64, c_mass: 2.0e7, g_air_out: 100.0, g_air_mass: 300.0, g_mass_out: 20.0 }; println!("OUT two_node_step => {:?}", two_node_step(&net, 3600.0, [10.0, 10.0], 0.0, 1000.0, 500.0)); }
    {  println!("OUT quick_error => {:?}", hdd_met_office(20.0_f64, 5.0, 15.5)); }
}