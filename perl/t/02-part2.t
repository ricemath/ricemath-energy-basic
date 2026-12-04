package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use JSON::PP                    qw(decode_json);
use Math::RiceMath::EnergyBasic ();

# Expected bits below come from one direct Rust core run, separately for f64 and f32.
my %seen;
my $data = do { local $/ = undef; <DATA> };
for my $row ( @{ decode_json($data) } ) {
    my ( $name, $args, @expected ) = @{$row};
    for my $single ( 0, 1 ) {
        my $public = $name . ( $single ? '_f32' : q{} );
        my $result = Math::RiceMath::EnergyBasic->can($public)->( @{$args} );
        my @fields
            = $name eq 'power_law_fit'     ? qw(c n r_squared)
            : $name eq 'variable_base_fit' ? qw(base intercept slope r_squared)
            :                                qw(intercept slope r_squared);
        my @values = ref $result ? @{$result}{@fields} : ($result);
        my @bits   = map { unpack 'H*', pack( $single ? 'f>' : 'd>', $_ ) } @values;
        my @want   = map { sprintf '%0*s', $single ? 8 : 16, $_ } split /,/xms, $expected[$single];
        is( \@bits, \@want, "$public Rust bits" );
        $seen{$public}++;
    }
}
is( scalar keys %seen, 50, 'all exports tested twice in both precisions' );
for my $name (@Math::RiceMath::EnergyBasic::EXPORT_OK) {
    is( $seen{$name}, 2, "$name has two cases" );
}
for my $case (
    [ 'balance_point',        [ 20, 0, 0 ],      'ua',     2 ],
    [ 'hdd_mean',             [ 10, 5, 18 ],     't_max',  1 ],
    [ 'power_law_fit',        [ [], [] ],        'dp',     0 ],
    [ 'air_changes_per_hour', [ 1, 0 ],          'volume', 1 ],
    [ 'hdd_monthly_erbs',     [ 10, 0, 18, 30 ], 'sigma',  1 ]
    )
{
    my ( $name, $args, $field, $position ) = @{$case};
    for my $suffix ( q{}, '_f32' ) {
        my $error = dies { Math::RiceMath::EnergyBasic->can( $name . $suffix )->( @{$args} ); };
        isa_ok( $error, ['Math::RiceMath::EnergyBasic::Error::InvalidInput'] );
        is( [ $error->status, $error->kind,   $error->kind_name, $error->field, $error->position ],
            [ 1 + 256 * ( $position + 1 ), 1, 'invalid_input',   $field,        $position ],
            "$name detail"
        );
        ok( length( $error->reason ) > 0, 'reason retained' );
        ok( !defined $error->expected,    'unmarked number absent' );
        like( "$error", qr/invalid_input/xms, 'error stringifies' );
    }
}
my $no_value = dies { Math::RiceMath::EnergyBasic::power_law_fit( [ 1, 1 ], [ 2, 3 ] ); };
isa_ok( $no_value, ['Math::RiceMath::EnergyBasic::Error::NoValue'] );
my $detail = Math::RiceMath::EnergyBasic::FFI::Detail->new(
    code           => 2,
    set            => 31,
    expected       => 4,
    found          => 3,
    index          => 2,
    expected_value => 1.5,
    found_value    => 2.5,
    field          => 'x',
    reason         => 'detail'
);
my $marked = dies { Math::RiceMath::EnergyBasic::Error->throw($detail); };
is( [   $marked->expected,       $marked->found,       $marked->index,
        $marked->expected_value, $marked->found_value, $marked->position
    ],
    [ 4, 3, 2, 1.5, 2.5, undef ],
    'valid numeric fields'
);
for my $case (
    [ 3,   'NullPointer',  'null_pointer' ],
    [ 4,   'Panic',        'panic' ],
    [ 5,   'UnknownError', 'unknown_error' ],
    [ 255, 'UnknownError', 'unknown' ]
    )
{
    my ( $code, $type, $kind_name ) = @{$case};
    $detail->code($code);
    $detail->set(0);
    my $error = dies { Math::RiceMath::EnergyBasic::Error->throw($detail); };
    isa_ok( $error, ["Math::RiceMath::EnergyBasic::Error::$type"] );
    is( $error->kind_name, $kind_name, 'C kind name retained' );
    ok( !defined $error->found, 'unmarked numeric detail omitted' );
}
my $bad_shape
    = dies { Math::RiceMath::EnergyBasic::degree_days_hitchin_months( [ [18] ], 18, 0.5, 0 ); };
like( $bad_shape, qr/pair/xms, 'malformed pairs rejected before FFI' );
my $bad_length = dies { Math::RiceMath::EnergyBasic::power_law_fit( [ 1, 2 ], [1] ); };
is( $bad_length->field, 'q', 'independent slice lengths preserved' );
{
    local $ENV{RICEMATH_ENERGY_BASIC_LIB} = '/missing/ricemath-energy-basic-library';
    local $ENV{PERL5LIB}                  = join ':', @INC;
    my $program
        = 'eval { Math::RiceMath::EnergyBasic::balance_point(20, 0, 1) }; print ref($@), q{:}, $@;';
    open my $child, '-|', $^X, '-MMath::RiceMath::EnergyBasic', '-e', $program
        or croak 'Cannot start Perl';
    my $message = do { local $/ = undef; <$child> };
    close $child;
    like(
        $message,
        qr/LibraryNotFound.*repository/xms,
        'missing library names both search locations'
    );
}
my $source = 'perl/lib/Math/RiceMath/EnergyBasic.pm';
$source = 'lib/Math/RiceMath/EnergyBasic.pm' if !-f $source;
open my $fh, '<', $source or croak "Cannot read $source: $!";
my $pod = do { local $/ = undef; <$fh> };
close $fh;
$pod =~ s{\A.*?^__END__\s*}{}xms;

for my $name (@Math::RiceMath::EnergyBasic::EXPORT_OK) {
    like( $pod, qr/\b\Q$name\E\b/xms, "$name documented" );
}
done_testing;
1;
__DATA__
[["balance_point",[20.0,200.0,100.0],"4032000000000000","41900000"],["balance_point",[22.0,150.0,75.0],"4034000000000000","41a00000"],["degree_day_energy",[100.0,2000.0,0.8],"4156e36000000000","4ab71b00"],["degree_day_energy",[75.0,1000.0,1 <<cut 3920 chars by kit>>

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 3894 bytes)
