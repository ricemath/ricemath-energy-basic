package Math::RiceMath::EnergyBasic;
use strict;
use warnings;
use Symbol qw(qualify_to_ref);
use Exporter 'import';
use Math::RiceMath::EnergyBasic::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @table = (
    [ 'balance_point',               [qw(t_set gains ua)] ],
    [ 'degree_day_energy',           [qw(ua degree_days efficiency)] ],
    [ 'ua_from_energy',              [qw(energy degree_days efficiency)] ],
    [ 'hdd_single_triangle',         [qw(t_min t_max base)] ],
    [ 'hdd_double_triangle',         [qw(t_min t_max t_min_next base)] ],
    [ 'hdd_mean',                    [qw(t_min t_max base)] ],
    [ 'hdd_met_office',              [qw(t_min t_max base)] ],
    [ 'cdd_single_triangle',         [qw(t_min t_max base)] ],
    [ 'cdd_double_triangle',         [qw(t_min t_max t_min_next base)] ],
    [ 'cdd_mean',                    [qw(t_min t_max base)] ],
    [ 'cdd_met_office',              [qw(t_min t_max base)] ],
    [ 'power_law_fit',               [qw(dp q)] ],
    [ 'degree_day_regression',       [qw(t_mean energy base kind)] ],
    [ 'variable_base_fit',           [qw(t_mean energy kind base_lo base_hi steps)] ],
    [ 'sherman_grimsrud_flow',       [qw(ela dt wind c_stack c_wind)] ],
    [ 'enhanced_flow',               [qw(c n dt wind c_stack c_wind shelter)] ],
    [ 'air_changes_per_hour',        [qw(flow volume)] ],
    [ 'ach_from_decay',              [qw(c0 c1 c_out dt)] ],
    [ 'ach_from_decay_series',       [qw(times conc c_out)] ],
    [ 'ach_from_constant_injection', [qw(rate conc c_out volume)] ],
    [ 'hdd_monthly_erbs',            [qw(t_mean sigma base days)] ],
    [ 'hdd_monthly_hitchin',         [qw(t_mean base k days)] ],
    [ 'cdd_monthly_erbs',            [qw(t_mean sigma base days)] ],
    [ 'cdd_monthly_hitchin',         [qw(t_mean base k days)] ],
    [ 'degree_days_hitchin_months',  [qw(months base k kind)] ],
    [ 'stack_pressure',              [qw(rho_out g height t_in t_out)] ],
    [ 'wind_pressure',               [qw(rho cp speed)] ],
    [ 'wind_speed_power_law',        [qw(speed_ref z_ref z alpha)] ],
    [ 'wind_speed_log_law',          [qw(speed_ref z_ref z z0)] ],
    [ 'wind_speed_site',             [qw(speed_met z_met alpha_met delta_met z alpha delta)] ],
    [ 'wind_pressure_at_height',     [qw(rho cp speed_ref z_ref z alpha)] ],
    [ 'power_law_flow',              [qw(c n dp)] ],
    [ 'leakage_area',                [qw(c n dp_ref rho cd)] ],
    [ 'superpose_flows',             [qw(q_stack q_wind n b)] ],
    [ 'neutral_level',               [qw(leaks rho_out g t_in t_out)] ],
    [ 'stack_flows',                 [qw(leaks rho_out g t_in t_out out)] ],
    [ 'rc1_time_constant',           [qw(r c)] ],
    [ 'rc1_steady',                  [qw(r t_out q)] ],
    [ 'rc1_step',                    [qw(r c dt t0 t_out q)] ],
    [ 'rc1_heat_for_setpoint',       [qw(r c dt t0 t_out t_set)] ],
    [ 'rc1_simulate',                [qw(r c dt t0 t_out q out)] ],
    [ 'rc1_heat_for_setpoints',      [qw(r c dt t0 t_out t_set out)] ],
    [ 'two_node_steady',             [qw(net t_out q_air q_mass)] ],
    [ 'two_node_time_constants',     [qw(net)] ],
    [ 'two_node_step',               [qw(net dt state t_out q_air q_mass)] ],
    [ 'two_node_simulate',           [qw(net dt state t_out q_air q_mass out)] ],
    [ 'hdd_single_sine',             [qw(t_min t_max base)] ],
    [ 'cdd_single_sine',             [qw(t_min t_max base)] ],
    [ 'hdd_double_sine',             [qw(t_min t_max t_min_next base)] ],
    [ 'cdd_double_sine',             [qw(t_min t_max t_min_next base)] ],
    [ 'cdd_single_sine_horizontal',  [qw(t_min t_max base upper)] ],
    [ 'cdd_single_sine_vertical',    [qw(t_min t_max base upper)] ],
    [ 'cdd_double_sine_horizontal',  [qw(t_min t_max t_min_next base upper)] ],
    [ 'cdd_double_sine_vertical',    [qw(t_min t_max t_min_next base upper)] ],
    [ 'hdd_hourly',                  [qw(temps base)] ],
    [ 'cdd_hourly',                  [qw(temps base)] ],
    [ 'degree_day_sum',              [qw(days base kind method)] ],
    [ 'temperature_bins',            [qw(temps lowest width hours)] ],
    [ 'degree_days_from_bins',       [qw(bin_temps hours base kind)] ],
    [ 'bin_energy',                  [qw(bin_temps hours ua balance efficiency)] ],
);

for my $row (@table) {
    my ( $name, $args ) = @{$row};
    for my $single ( 0, 1 ) {
        my $public = $name . ( $single ? '_f32' : q{} );
        push @EXPORT_OK, $public;
        my $bound;
        *{ qualify_to_ref( $public, __PACKAGE__ ) } = sub {
            $bound //= Math::RiceMath::EnergyBasic::FFI::make_function( $public, $args, $single );
            return $bound->(@_);
        };
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::EnergyBasic - Perl binding of the ricemath-energy-basic C library

=head1 SYNOPSIS

    use Math::RiceMath::EnergyBasic qw(balance_point);
    my $base = balance_point(20, 200, 100);

=head1 DESCRIPTION

Functions use the Rust argument order and consistent caller-selected units.
Slice inputs are array references; months are array references of [mean, days]
pairs. Kind is 0 for heating or 1 for cooling. Results are scalars, except fits: power_law_fit returns {c, n, r_squared}; degree_day_regression returns
{intercept, slope, r_squared}; variable_base_fit also returns base.
The _f32 variants compute in single precision.

=head1 FUNCTIONS

C<balance_point(t_set, gains, ua)> / C<balance_point_f32>
C<degree_day_energy(ua, degree_days, efficiency)> / C<degree_day_energy_f32>
C<ua_from_energy(energy, degree_days, efficiency)> / C<ua_from_energy_f32>
C<hdd_single_triangle(t_min, t_max, base)> / C<hdd_single_triangle_f32>
C<hdd_double_triangle(t_min, t_max, t_min_next, base)> / C<hdd_double_triangle_f32>
C<hdd_mean(t_min, t_max, base)> / C<hdd_mean_f32>
C<hdd_met_office(t_min, t_max, base)> / C<hdd_met_office_f32>
C<cdd_single_triangle(t_min, t_max, base)> / C<cdd_single_triangle_f32>
C<cdd_double_triangle(t_min, t_max, t_min_next, base)> / C<cdd_double_triangle_f32>
C<cdd_mean(t_min, t_max, base)> / C<cdd_mean_f32>
C<cdd_met_office(t_min, t_max, base)> / C<cdd_met_office_f32>
C<power_law_fit(dp, q)> / C<power_law_fit_f32>
C<degree_day_regression(t_mean, energy, base, kind)> / C<degree_day_regression_f32>
C<variable_base_fit(t_mean, energy, kind, base_lo, base_hi, steps)> / C<variable_base_fit_f32>
C<sherman_grimsrud_flow(ela, dt, wind, c_stack, c_wind)> / C<sherman_grimsrud_flow_f32>
C<enhanced_flow(c, n, dt, wind, c_stack, c_wind, shelter)> / C<enhanced_flow_f32>
C<air_changes_per_hour(flow, volume)> / C<air_changes_per_hour_f32>
C<ach_from_decay(c0, c1, c_out, dt)> / C<ach_from_decay_f32>
C<ach_from_decay_series(times, conc, c_out)> / C<ach_from_decay_series_f32>
C<ach_from_constant_injection(rate, conc, c_out, volume)> / C<ach_from_constant_injection_f32>
C<hdd_monthly_erbs(t_mean, sigma, base, days)> / C<hdd_monthly_erbs_f32>
C<hdd_monthly_hitchin(t_mean, base, k, days)> / C<hdd_monthly_hitchin_f32>
C<cdd_monthly_erbs(t_mean, sigma, base, days)> / C<cdd_monthly_erbs_f32>
C<cdd_monthly_hitchin(t_mean, base, k, days)> / C<cdd_monthly_hitchin_f32>
C<degree_days_hitchin_months(months, base, k, kind)> / C<degree_days_hitchin_months_f32>

C<stack_pressure(rho_out, g, height, t_in, t_out)> / C<stack_pressure_f32>
C<wind_pressure(rho, cp, speed)> / C<wind_pressure_f32>
C<wind_speed_power_law(speed_ref, z_ref, z, alpha)> / C<wind_speed_power_law_f32>
C<wind_speed_log_law(speed_ref, z_ref, z, z0)> / C<wind_speed_log_law_f32>
C<wind_speed_site(speed_met, z_met, alpha_met, delta_met, z, alpha, delta)> / C<wind_speed_site_f32>
C<wind_pressure_at_height(rho, cp, speed_ref, z_ref, z, alpha)> / C<wind_pressure_at_height_f32>
C<power_law_flow(c, n, dp)> / C<power_law_flow_f32>
C<leakage_area(c, n, dp_ref, rho, cd)> / C<leakage_area_f32>
C<superpose_flows(q_stack, q_wind, n, b)> / C<superpose_flows_f32>
C<neutral_level(leaks, rho_out, g, t_in, t_out)> / C<neutral_level_f32>
C<stack_flows(leaks, rho_out, g, t_in, t_out, out)> / C<stack_flows_f32>
C<rc1_time_constant(r, c)> / C<rc1_time_constant_f32>
C<rc1_steady(r, t_out, q)> / C<rc1_steady_f32>
C<rc1_step(r, c, dt, t0, t_out, q)> / C<rc1_step_f32>
C<rc1_heat_for_setpoint(r, c, dt, t0, t_out, t_set)> / C<rc1_heat_for_setpoint_f32>
C<rc1_simulate(r, c, dt, t0, t_out, q, out)> / C<rc1_simulate_f32>
C<rc1_heat_for_setpoints(r, c, dt, t0, t_out, t_set, out)> / C<rc1_heat_for_setpoints_f32>
C<two_node_steady(net, t_out, q_air, q_mass)> / C<two_node_steady_f32>
C<two_node_time_constants(net)> / C<two_node_time_constants_f32>
C<two_node_step(net, dt, state, t_out, q_air, q_mass)> / C<two_node_step_f32>
C<two_node_simulate(net, dt, state, t_out, q_air, q_mass, out)> / C<two_node_simulate_f32>
C<hdd_single_sine(t_min, t_max, base)> / C<hdd_single_sine_f32>
C<cdd_single_sine(t_min, t_max, base)> / C<cdd_single_sine_f32>
C<hdd_double_sine(t_min, t_max, t_min_next, base)> / C<hdd_double_sine_f32>
C<cdd_double_sine(t_min, t_max, t_min_next, base)> / C<cdd_double_sine_f32>
C<cdd_single_sine_horizontal(t_min, t_max, base, upper)> / C<cdd_single_sine_horizontal_f32>
C<cdd_single_sine_vertical(t_min, t_max, base, upper)> / C<cdd_single_sine_vertical_f32>
C<cdd_double_sine_horizontal(t_min, t_max, t_min_next, base, upper)> / C<cdd_double_sine_horizontal_f32>
C<cdd_double_sine_vertical(t_min, t_max, t_min_next, base, upper)> / C<cdd_double_sine_vertical_f32>
C<hdd_hourly(temps, base)> / C<hdd_hourly_f32>
C<cdd_hourly(temps, base)> / C<cdd_hourly_f32>
C<degree_day_sum(days, base, kind, method)> / C<degree_day_sum_f32>
C<temperature_bins(temps, lowest, width, hours)> / C<temperature_bins_f32>
C<degree_days_from_bins(bin_temps, hours, base, kind)> / C<degree_days_from_bins_f32>
C<bin_energy(bin_temps, hours, ua, balance, efficiency)> / C<bin_energy_f32>

Networks are hash references with c_air, c_mass, g_air_out, g_air_mass and
 g_mass_out. Leaks are [height, coefficient, exponent] triples; days and states
are pairs. Two-node scalar calls return array references. Simulations fill the
caller output array and return it; stack_flows fills out and returns total inflow.
Temperature bins update hours and return it. Output arrays must be sized by the
caller. Mutable arrays are copied back on success. Kind is 0/1; method is
0 mean, 1 Met Office, 2 single sine. Malformed array shapes fail before FFI.

=head1 ERRORS

Nonzero C status throws a L<Math::RiceMath::EnergyBasic::Error> subclass:
InvalidInput, NoValue, NullPointer, Panic or UnknownError. Accessors retain the
full status, kind, kind_name, original field, reason and zero-based C argument
position. Only numeric fields marked by the C detail are populated.
LibraryNotFound names the override and repository fallback library paths.

=head1 LICENSE

MIT OR Apache-2.0

=cut
