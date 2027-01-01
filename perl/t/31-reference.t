package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use lib "$Bin/lib";
use Native;

# Given a dist unpacked outside the repository, when this test starts, then it skips: tests/data is absent.
BEGIN {
    Native::skip_all_without_library();
    Native::skip_all_without_results( -d "$Bin/../../tests/data" );
}
use Math::RiceMath::EnergyBasic qw(
    iso13790_5r1c_step_cn iso13790_5r1c_step_cn_f32 iso13790_5r1c_step_exact
    iso13790_5r1c_step_exact_f32 iso13790_5r1c_demand_cn iso13790_5r1c_demand_cn_f32
    iso13790_gain_split iso13790_gain_split_f32 rc_network_steady rc_network_steady_f32
    rc_network_time_constants rc_network_time_constants_f32 rc_network_step_exact
    rc_network_step_exact_f32 rc_network_step_cn rc_network_step_cn_f32
);

# Given the mpmath rows of tests/data, when each 5R1C and network function is called,
# then the values agree at the tolerance of the Rust tests, and a bad input dies with its field.
sub rows {
    my ($file) = @_;
    my $path
        = File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir, 'tests', 'data', $file );
    open my $in, '<', $path or croak "cannot open $path: $!";
    my @lines = <$in>;
    close $in or croak "cannot close $path: $!";
    shift @lines;
    chomp @lines;
    return map { [ split /\t/xms ] } @lines;
}

sub numbers {
    my ($text) = @_;
    return [ map { $_ + 0 } split /;/xms, $text ];
}

sub close_to {
    my ( $got, $want, $tol, $label ) = @_;
    my @bad = grep {
        my $limit = abs( $want->[$_] ) > 1 ? abs( $want->[$_] ) : 1;
        abs( $got->[$_] - $want->[$_] ) > $tol * $limit
    } 0 .. $#{$want};
    ok( @{$got} == @{$want} && !@bad, $label ) or diag("got @{$got} want @{$want}");
    return;
}

my $fn = sub {
    my ($name) = @_;
    return Math::RiceMath::EnergyBasic->can($name);
};

my @iso = rows('iso13790.tsv');
is( scalar @iso, 62, 'iso13790.tsv has 62 rows' );
for my $single ( 0, 1 ) {
    my $tol = $single ? 1e-4   : 1e-12;
    my $sfx = $single ? '_f32' : q{};
    my $n   = 0;
    for my $row (@iso) {
        my $want  = numbers( $row->[3] );
        my $label = "iso13790 $row->[0] $sfx row " . $n++;
        if ( $row->[0] eq 'split' ) {
            close_to( $fn->("iso13790_gain_split$sfx")->( @{ numbers( $row->[2] ) } ),
                $want, $tol, $label );
            next;
        }
        my $b = numbers( $row->[1] );
        my $s = numbers( $row->[2] );
        my %building;
        @building{qw(h_ve h_is h_w h_ms h_em c_m)} = @{$b};
        my %input;
        @input{qw(t_sup t_ext phi_air phi_surface phi_mass)} = @{$s}[ 2 .. 6 ];
        if ( $row->[0] eq 'demand' ) {
            my $got = $fn->("iso13790_5r1c_demand_cn$sfx")
                ->( \%building, $s->[0], $s->[1], \%input, $s->[7] );
            my $limit = $tol * ( $b->[0] + $b->[1] ) * 20;
            ok( abs( $got - $want->[0] ) <= $limit, $label );
            next;
        }
        my $name = $row->[0] eq 'cn' ? 'step_cn' : 'step_exact';
        my $got  = $fn->("iso13790_5r1c_$name$sfx")->( \%building, $s->[0], $s->[1], \%input );
        close_to( [ @{$got}{qw(mass_end mass_mean surface air)} ], $want, $tol, $label );
    }
}

my @net = rows('rc_network.tsv');
is( scalar @net, 14, 'rc_network.tsv has 14 rows' );
for my $single ( 0, 1 ) {
    my $tol = $single ? 2e-3   : 1e-11;
    my $sfx = $single ? '_f32' : q{};
    my $n   = 0;
    for my $row (@net) {
        my @f    = split /[|]/xms, $row->[2];
        my $cap  = numbers( $f[0] );
        my $k    = @{$cap};
        my $flat = numbers( $f[2] );
        my @g    = map { [ @{$flat}[ $_ * $k .. $_ * $k + $k - 1 ] ] } 0 .. $k - 1;
        my ( $g_out, $heat, $t_out, $state, $dt ) = (
            numbers( $f[1] ),
            numbers( $f[3] ),
            numbers( $f[4] )->[0],
            numbers( $f[5] ),
            numbers( $f[6] )->[0]
        );
        my $label = "network $row->[0] $sfx row " . $n++;
        my $got
            = $row->[0] eq 'exact'
            ? $fn->("rc_network_step_exact$sfx")->( $cap, $g_out, \@g, $dt, $state, $t_out, $heat )
            : $row->[0] eq 'cn'
            ? $fn->("rc_network_step_cn$sfx")->( $cap, $g_out, \@g, $dt, $state, $t_out, $heat )
            : $row->[0] eq 'steady'
            ? $fn->("rc_network_steady$sfx")->( $cap, $g_out, \@g, $t_out, $heat )
            : $fn->("rc_network_time_constants$sfx")->( $cap, $g_out, \@g );
        close_to( $got, numbers( $row->[3] ), $tol, $label );
    }
}

my %building = ( h_ve  => 60, h_is  => 1500, h_w => 25, h_ms => 1100, h_em => 90, c_m => 16.5e6 );
my %input    = ( t_sup => -5, t_ext => -5,   phi_air => 200, phi_surface => 0, phi_mass => 0 );
my $bad      = dies { iso13790_5r1c_step_cn( \%building, -1, 18, \%input ) };
isa_ok( $bad, ['Math::RiceMath::EnergyBasic::Error::InvalidInput'], 'negative dt is invalid' );
is( $bad->{field}, 'dt', 'the error names dt' );
$bad = dies { iso13790_gain_split( 1, 1, 1.5, 1, 2, 0, 9 ) };
is( $bad->{field}, 'air_fraction', 'gain split names air_fraction' );
like( dies { iso13790_5r1c_step_cn( {}, 1, 18, \%input ) }->{field}, qr/h_ve/xms, 'missing field' );
like(
    dies { rc_network_steady( [ 1, 1 ], [ 1, 1, 1 ], [ [ 0, 5 ], [ 5, 0 ] ], 0, [ 0, 0 ] ) }
    ->{reason},
    qr/wrong\ length/xms,
    'wrong length is invalid input'
);
$bad = dies { rc_network_time_constants( [ 1, -1 ], [ 1, 1 ], [ [ 0, 5 ], [ 5, 0 ] ] ) };
isa_ok( $bad, ['Math::RiceMath::EnergyBasic::Error::InvalidInput'], 'negative capacitance' );

check_whole_task();
done_testing;

sub check_whole_task {

    # Given whole-task oracle rows, when the heating functions run, then every record field agrees.
    my %whole;
    my $whole_path = "$Bin/../../tests/data/whole_task.tsv";
    open my $whole_in, '<', $whole_path or croak "cannot open $whole_path: $!";
    while ( my $line = <$whole_in> ) {
        next if $line =~ m{\A[#]}xms;
        chomp $line;
        my ( $name, $case, $field, $value ) = split /\t/xms, $line;
        $whole{$name}{$case}{$field} = $value + 0;
    }
    close $whole_in or croak 'cannot close whole-task data';
    {
        my $suffix = q{};
        my $tol    = 1e-12;
        for my $case (qw(house_boiler heat_pump_leap)) {
            my $pump = $case eq 'heat_pump_leap';
            my @means
                = $pump ? ( (5) x 12 ) : ( 0.5, 1.5, 5, 9, 14, 17, 19, 18.5, 14.5, 9.5, 4.5, 1.5 );
            my @sigmas = ( ( $pump ? 2 : 3 ) x 12 );
            my $got    = $fn->("heating_energy_year$suffix")->(
                \@means, \@sigmas, $pump ? 1 : 0,
                20,
                $pump ? 0   : 500,
                $pump ? 150 : 200,
                $pump ? 3   : 0.9
            );
            my %flat = %{$got};
            for my $field (qw(degree_days energy_kwh_months)) {
                is( scalar @{ $got->{$field} }, 12, "$field has twelve months" );
                $flat{ $field . '_' . ( $_ + 1 ) } = $got->{$field}[$_] for 0 .. 11;
                delete $flat{$field};
            }
            my $want = $whole{heating_energy_year}{$case};
            is( [ sort keys %flat ], [ sort keys %{$want} ], 'year record fields' );
            for my $field ( sort keys %{$want} ) {
                close_to( [ $flat{$field} ], [ $want->{$field} ], $tol, "$case$suffix $field" );
            }
        }
        my $got  = $fn->("heating_energy_from_degree_days$suffix")->( 2000, 200, 0.8 );
        my $want = $whole{heating_energy_from_degree_days}{example};
        is( [ sort keys %{$got} ], [ sort keys %{$want} ], 'degree-day record fields' );
        close_to( [ $got->{$_} ], [ $want->{$_} ], $tol, "degree days$suffix $_" )
            for sort keys %{$want};
        my $error = dies { $fn->("heating_energy_from_degree_days$suffix")->( -1, 200, 0.8 ); };
        isa_ok( $error, ['Math::RiceMath::EnergyBasic::Error::InvalidInput'] );
        is( $error->field, 'degree_days_year', 'negative degree days name the input' );
        $error
            = dies { $fn->("heating_energy_year$suffix")->( [], [ (2) x 12 ], 0, 20, 0, 150, 3 ); };
        isa_ok( $error, ['Math::RiceMath::EnergyBasic::Error::InvalidInput'] );
        is( $error->field, 'mean_temperatures_len', 'wrong year length names the input' );
    }
    return;
}
1;
