package Replay;
use strict;
use warnings;
use Carp                        qw(croak);
use Math::RiceMath::EnergyBasic ();

my %functions;
for my $name (
    qw(hdd_mean cdd_mean hdd_met_office cdd_met_office
    hdd_single_sine cdd_single_sine hdd_double_sine cdd_double_sine
    cdd_single_sine_horizontal cdd_single_sine_vertical
    cdd_double_sine_horizontal cdd_double_sine_vertical
    hdd_monthly_erbs cdd_monthly_erbs balance_point degree_day_energy ua_from_energy
    rc1_time_constant rc1_steady rc1_step rc1_heat_for_setpoint
    sherman_grimsrud_flow enhanced_flow air_changes_per_hour stack_pressure wind_pressure
    power_law_flow leakage_area superpose_flows two_node_steady two_node_time_constants
    two_node_step power_law_fit hdd_hourly cdd_hourly degree_day_sum)
    )
{
    $functions{$name} = [ Math::RiceMath::EnergyBasic->can($name), [] ];
}
$functions{degree_day_sum}[1] = [ 1, 2 ];

sub function_names {
    my @names = sort keys %functions;
    return @names;
}

sub fixture_lines {
    my $path = $ENV{RICEMATH_ENERGY_BASIC_RESULTS};
    croak 'RICEMATH_ENERGY_BASIC_RESULTS must name the native fixture results'
        if !defined $path || $path eq q{};
    open my $fh, '<', $path or croak "Cannot read RICEMATH_ENERGY_BASIC_RESULTS=$path: $!";
    my @lines = <$fh>;
    close $fh or croak "Cannot close RICEMATH_ENERGY_BASIC_RESULTS=$path: $!";
    chomp @lines;
    return \@lines;
}

sub decode {
    my ($text) = @_;
    return [] if $text eq q{};
    croak 'Malformed argument bits'
        if $text !~ m{\A[0-9a-f]{16}(?:,[0-9a-f]{16})*\z}xms;
    return [ map { unpack 'd<', pack 'Q<', unpack 'Q>', pack 'H*', $_ } split /,/xms, $text ];
}

sub bits {
    my ($values) = @_;
    return join q{,}, map { sprintf '%016x', unpack 'Q<', pack 'd<', $_ } @{$values};
}

sub single_bits {
    my ($values) = @_;
    return join q{,}, map { sprintf '%08x', unpack 'L<', pack 'f<', $_ } @{$values};
}

sub arguments {
    my ( $name, $values ) = @_;
    my @args = @{$values};
    $args[$_] = int $args[$_] for @{ $functions{$name}[1] };
    if ( $name =~ m{\Atwo_node_}xms ) {
        my %net;
        @net{qw(c_air c_mass g_air_out g_air_mass g_mass_out)} = splice @args, 0, 5;
        if ( $name eq 'two_node_step' ) {
            my @state = splice @args, 1, 2;
            splice @args, 1, 0, \@state;
        }
        return ( \%net, @args );
    }
    if ( $name eq 'power_law_fit' ) {
        my ( $dp_len, $q_len ) = splice @args, 0, 2;
        croak 'Malformed fit lengths' if @args != $dp_len + $q_len;
        my @dp = splice @args, 0, $dp_len;
        return ( \@dp, \@args );
    }
    if ( $name eq 'hdd_hourly' || $name eq 'cdd_hourly' ) {
        my $base = shift @args;
        return ( \@args, $base );
    }
    if ( $name eq 'degree_day_sum' ) {
        my @scalars = splice @args, 0, 3;
        croak 'Malformed day pairs' if @args % 2;
        my @days;
        while (@args) { push @days, [ splice @args, 0, 2 ]; }
        return ( \@days, @scalars );
    }
    return @args;
}

sub replay_row {
    my ($line) = @_;
    my @fields = split /\t/xms, $line, -1;
    croak 'Malformed R line' if @fields != 8;
    my ( $marker, $precision, $name, $id, $args, $status, $expected_bits, $field ) = @fields;
    croak 'Malformed R marker or precision'
        if $marker ne 'R' || $precision !~ m{\Af(?:32|64)\z}xms;
    croak "Unknown fixture function $name" if !exists $functions{$name};
    croak 'Malformed status'               if $status !~ m{\A[0-9]+\z}xms;
    my $function
        = $precision eq 'f32'
        ? Math::RiceMath::EnergyBasic->can( $name . '_f32' )
        : $functions{$name}[0];
    my ( $result, $error );
    my $ok = eval {
        $result = $function->( arguments( $name, decode($args) ) );
        1;
    };
    $error = $@ if !$ok;
    my @actual;
    if ($ok) {
        my @values
            = ref $result eq 'HASH'  ? @{$result}{qw(c n r_squared)}
            : ref $result eq 'ARRAY' ? @{$result}
            :                          ($result);
        @actual = ( 0, bits( \@values ), q{-} );
    }
    else {
        croak "Unexpected exception for $precision $name $id: $error"
            if !ref $error || !$error->isa('Math::RiceMath::EnergyBasic::Error');
        @actual = ( $error->status, q{-}, $error->field || q{-} );
    }
    my @expected = ( 0 + $status, $expected_bits, $field );
    return if join( "\t", @actual ) eq join "\t", @expected;
    return "$precision $name $id: expected @expected; got @actual";
}
1;
__END__
=head1 NAME

Replay - Compare native fixture results with the public Perl binding

=head1 DESCRIPTION

C<fixture_lines> requires RICEMATH_ENERGY_BASIC_RESULTS. C<replay_row> returns
an explanation on a bit, status or detail-field difference. C<function_names>
lists the fixture functions. C<decode>, C<bits> and C<single_bits> convert
little-endian IEEE values; C<arguments> restores public argument shapes.

=cut
