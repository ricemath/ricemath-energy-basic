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
pairs. Kind is 0 for heating or 1 for cooling. Results are scalars, except fits:
power_law_fit returns {c, n, r_squared}; degree_day_regression returns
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

=head1 ERRORS

Nonzero C status throws a L<Math::RiceMath::EnergyBasic::Error> subclass:
InvalidInput, NoValue, NullPointer, Panic or UnknownError. Accessors retain the
full status, kind, kind_name, original field, reason and zero-based C argument
position. Only numeric fields marked by the C detail are populated.
LibraryNotFound names the override and repository fallback library paths.

=head1 LICENSE

MIT OR Apache-2.0

=cut
