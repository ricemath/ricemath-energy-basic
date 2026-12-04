package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::EnergyBasic ();
# Given the part 3 API, when loaded, then every requested name exists.
for my $name (qw(stack_pressure wind_speed_site neutral_level stack_flows rc1_simulate
    two_node_simulate temperature_bins bin_energy)) {
    ok( Math::RiceMath::EnergyBasic->can($name), "$name exists" );
}
done_testing;
1;
