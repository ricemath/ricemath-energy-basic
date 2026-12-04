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
        no strict 'refs'
            ; ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public function table.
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

=head2 balance_point / balance_point_f32

    balance_point(t_set, gains, ua);

=head2 degree_day_energy / degree_day_energy_f32

    degree_day_energy(ua, degree_days, efficiency);

=head2 ua_from_energy / ua_from_energy_f32

    ua_from_energy(energy, degree_days, efficiency);

=head2 hdd_single_triangle / hdd_single_triangle_f32

    hdd_single_triangle(t_min, t_max, base);

=head2 hdd_double_triangle / hdd_double_triangle_f32

    hdd_double_triangle(t_min, t_max, t_min_next, base);

=head2 hdd_mean / hdd_mean_f32

    hdd_mean(t_min, t_max, base);

=head2 hdd_met_office / hdd_met_office_f32

    hdd_met_office(t_min, t_max, base);

=head2 cdd_single_triangle / cdd_single_triangle_f32

    cdd_single_triangle(t_min, t_max, base);

=head2 cdd_double_triangle / cdd_double_triangle_f32

    cdd_double_triangle(t_min, t_max, t_min_next, base);

=head2 cdd_mean / cdd_mean_f32

    cdd_mean(t_min, t_max, base);

=head2 cdd_met_office / cdd_met_office_f32

    cdd_met_office(t_min, t_max, base);

=head2 power_law_fit / power_law_fit_f32

    power_law_fit(dp, q);

=head2 degree_day_regression / degree_day_regression_f32

    degree_day_regression(t_mean, energy, base, kind);

=head2 variable_base_fit / variable_base_fit_f32

    variable_base_fit(t_mean, energy, kind, base_lo, base_hi, steps);

=head2 sherman_grimsrud_flow / sherman_grimsrud_flow_f32

    sherman_grimsrud_flow(ela, dt, wind, c_stack, c_wind);

=head2 enhanced_flow / enhanced_flow_f32

    enhanced_flow(c, n, dt, wind, c_stack, c_wind, shelter);

=head2 air_changes_per_hour / air_changes_per_hour_f32

    air_changes_per_hour(flow, volume);

=head2 ach_from_decay / ach_from_decay_f32

    ach_from_decay(c0, c1, c_out, dt);

=head2 ach_from_decay_series / ach_from_decay_series_f32

    ach_from_decay_series(times, conc, c_out);

=head2 ach_from_constant_injection / ach_from_constant_injection_f32

    ach_from_constant_injection(rate, conc, c_out, volume);

=head2 hdd_monthly_erbs / hdd_monthly_erbs_f32

    hdd_monthly_erbs(t_mean, sigma, base, days);

=head2 hdd_monthly_hitchin / hdd_monthly_hitchin_f32

    hdd_monthly_hitchin(t_mean, base, k, days);

=head2 cdd_monthly_erbs / cdd_monthly_erbs_f32

    cdd_monthly_erbs(t_mean, sigma, base, days);

=head2 cdd_monthly_hitchin / cdd_monthly_hitchin_f32

    cdd_monthly_hitchin(t_mean, base, k, days);

=head2 degree_days_hitchin_months / degree_days_hitchin_months_f32

    degree_days_hitchin_months(months, base, k, kind);

=head1 ERRORS

Nonzero C status throws a L<Math::RiceMath::EnergyBasic::Error> subclass:
InvalidInput, NoValue, NullPointer, Panic or UnknownError. Accessors retain the
full status, kind, kind_name, original field, reason and zero-based C argument
position. Only numeric fields marked by the C detail are populated.
LibraryNotFound names the override and repository fallback library paths.

=head1 LICENSE

MIT OR Apache-2.0

=cut
