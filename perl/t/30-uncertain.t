package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use lib "$Bin/lib";
use Native;
BEGIN { Native::skip_all_without_library() }
use Math::RiceMath::EnergyBasic ();

# Given the reference table, when each in-scope function gets records, then value, std_dev and gradient agree.
my $root  = File::Spec->rel2abs("$Bin/../..");
my $table = "$root/tests/data/uncertain_reference.tsv";
plan( skip_all => 'repository checkout required' ) if !-f $table;

sub close_to {
    my ( $got, $want ) = @_;
    return abs( $got - $want ) <= 1e-12 + 1e-9 * abs($want);
}

sub invoke {
    my ( $name, @args ) = @_;
    my $code = Math::RiceMath::EnergyBasic->can($name) or croak "no function $name";
    return $code->(@args);
}

sub warnings_of {
    my ($code) = @_;
    my @seen;
    local $SIG{__WARN__} = sub { push @seen, @_ };
    my $result = $code->();
    return ( $result, @seen );
}

open my $fh, '<', $table or croak "Cannot read $table: $!";
my @lines = <$fh>;
close $fh or croak 'Cannot close table';
my $rows = 0;
for my $line (@lines) {
    chomp $line;
    next if $line =~ m{\A\#}xms;
    my ( $name, $values, $spread, $gradient, $sd ) = split /\t/xms, $line;
    next if !Math::RiceMath::EnergyBasic->can($name);
    my @v     = split /,/xms, $values;
    my @u     = split /,/xms, $spread;
    my @g     = split /,/xms, $gradient;
    my $plain = invoke( $name, @v );
    my ( $got, @warn ) = warnings_of(
        sub {
            invoke( $name, map { { value => $v[$_], std_dev => $u[$_] } } 0 .. $#v );
        }
    );
    $rows++;
    is( $got->{value}, $plain, "$name value bits equal the plain result" );
    ok( close_to( $got->{std_dev}, $sd ), "$name std_dev matches the reference" )
        or diag("got $got->{std_dev} want $sd");
    my $bad = grep { !close_to( $got->{gradient}[$_], $g[$_] ) } 0 .. $#g;
    is( $bad, 0, "$name gradient matches the reference" );

    # Given one exact plain number among records, then it behaves as a zero deviation.
    my @mixed = map { { value => $v[$_], std_dev => $u[$_] } } 0 .. $#v;
    my @same  = @mixed;
    $same[0] = $v[0];
    $mixed[0]{std_dev} = 0;
    my ($with_zero)  = warnings_of( sub { invoke( $name, @mixed ) } );
    my ($with_plain) = warnings_of( sub { invoke( $name, @same ) } );
    is( $with_zero, $with_plain, "$name plain number equals zero deviation" );
}
ok( $rows > 30, "the table was replayed ($rows rows)" );

# Given all-exact records, then std_dev is zero.
{
    my $r = Math::RiceMath::EnergyBasic::hdd_met_office( { value => 5, std_dev => 0 }, 20, 12 );
    is( $r->{std_dev}, 0, 'all-exact inputs have zero deviation' );
    is( $r->{value},   Math::RiceMath::EnergyBasic::hdd_met_office( 5, 20, 12 ), 'exact value' );
}

# Given invalid deviations, an Uncertain object or an out-of-range input, then the reason is reported.
{
    my $f = \&Math::RiceMath::EnergyBasic::hdd_met_office;
    for my $bad ( -1, 9**9**9, -( 9**9**9 ), 9**9**9 / 9**9**9 ) {
        my $e = dies { $f->( { value => 5, std_dev => $bad }, 20, 12 ) };
        like( "$e", qr{std_dev}xms, "std_dev $bad is rejected by name" );
    }
    my $object = bless { value => 5 }, 'Math::RiceMath::Uncertain';
    like( dies { $f->( $object, 20, 12 ) },
        qr{correlation}xms, 'Uncertain object explains correlation loss' );
    like(
        dies {
            Math::RiceMath::EnergyBasic::rc1_time_constant( { value => -1, std_dev => 0.1 }, 2 )
        },
        qr{\br\b}xms,
        'out-of-range nominal input names the input'
    );
}

# Given a valid nominal value with two deviations beyond its range, then carp reports near_limit and the input.
{
    my ( $r, @warn ) = warnings_of(
        sub {
            Math::RiceMath::EnergyBasic::rc1_time_constant( { value => 1, std_dev => 0.6 }, 2 );
        }
    );
    is( $r->{value}, 2, 'full result returned' );
    like( $warn[0], qr{\Anear_limit:\ r\b}xms, 'near_limit names the input' );
}

# Given a corner of the formula within two deviations, then the result is returned with near_limit.
{
    my ( $r, @warn ) = warnings_of(
        sub {
            Math::RiceMath::EnergyBasic::hdd_single_triangle( 2, 12,
                { value => 2.05, std_dev => 0.1 } );
        }
    );
    ok( $r->{std_dev} > 0, 'corner keeps a positive deviation' );
    like( $warn[0], qr{near_limit}xms, 'corner warns' );
}

# Given a cusp, then the only output is lost and the call raises an error.
{
    my $e = dies {
        Math::RiceMath::EnergyBasic::power_law_flow( 1, 0.6, { value => 0, std_dev => 0.1 } );
    };
    isa_ok( $e, ['Math::RiceMath::EnergyBasic::Error::NoValue'], 'losing every output raises' );
}

# Given plain numbers, then the plain path is unchanged and bad records are not read there.
is( Math::RiceMath::EnergyBasic::hdd_met_office( 5, 20, 15.5 ), 4.125, 'plain call unchanged' );
like(
    dies { Math::RiceMath::EnergyBasic::hdd_met_office( 5, 20 ) },
    qr{argument\ count}xms,
    'plain arity error'
);
done_testing;
1;
