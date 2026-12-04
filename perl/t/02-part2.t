use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::EnergyBasic qw(balance_point hdd_single_triangle);
is( balance_point( 20, 200, 100 ),    18,  'balance result' );
is( hdd_single_triangle( 0, 20, 10 ), 2.5, 'triangle result' );
done_testing;
