package Math::RiceMath::EnergyBasic::FFI;
use strict;
use warnings;
use Carp qw(croak);
use FFI::Platypus;
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::EnergyBasic::Error;
{
    ## no critic (Modules::ProhibitMultiplePackages) -- Keep the three C layouts in the internal FFI module.
    package Math::RiceMath::EnergyBasic::FFI::Detail;
    use FFI::Platypus::Record;
    record_layout_1(
        qw(sint32 code uint32 set uint64 expected uint64 found uint64 index
            double expected_value double found_value),
        'string(32)'  => 'field',
        'string(128)' => 'reason'
    );
}
{
    ## no critic (Modules::ProhibitMultiplePackages) -- Keep the three C layouts in the internal FFI module.
    package Math::RiceMath::EnergyBasic::FFI::Fit;
    use FFI::Platypus::Record;
    record_layout_1(qw(double c double n double r_squared));
}
{
    ## no critic (Modules::ProhibitMultiplePackages) -- Keep the three C layouts in the internal FFI module.
    package Math::RiceMath::EnergyBasic::FFI::Fit32;
    use FFI::Platypus::Record;
    record_layout_1(qw(float c float n float r_squared));
}
{
    ## no critic (Modules::ProhibitMultiplePackages) -- C network layout belongs with the internal FFI records.
    package Math::RiceMath::EnergyBasic::FFI::Net;
    use FFI::Platypus::Record;
    record_layout_1(
        qw(double c_air double c_mass double g_air_out double g_air_mass double g_mass_out));
}
{
    ## no critic (Modules::ProhibitMultiplePackages) -- Single precision C network layout.
    package Math::RiceMath::EnergyBasic::FFI::Net32;
    use FFI::Platypus::Record;
    record_layout_1(qw(float c_air float c_mass float g_air_out float g_air_mass float g_mass_out));
}
my $ffi;
my $root = File::Spec->rel2abs(__FILE__);
$root = dirname($root) for 1 .. 6;

sub instance {
    return $ffi if $ffi;
    my $suffix   = $^O eq 'darwin' ? 'dylib' : 'so';
    my $fallback = File::Spec->catfile( $root, 'target', 'release',
        "libricemath_energy_basic_capi.$suffix" );
    my $override = $ENV{RICEMATH_ENERGY_BASIC_LIB};
    my $path     = defined $override ? $override : $fallback;
    if ( !-f $path ) {
        croak
            bless { message => 'Library not found: RICEMATH_ENERGY_BASIC_LIB='
                . ( $override // '(unset)' )
                . "; repository library=$fallback" },
            'Math::RiceMath::EnergyBasic::Error::LibraryNotFound';
    }
    $ffi = FFI::Platypus->new( api => 2, lib => $path );
    return $ffi;
}

sub is_list {
    my ( $name, $arg ) = @_;
    return 1 if $arg                    =~ m{\A(?:leaks|temps|bin_temps|hours|out|state)\z}xms;
    return 1 if $arg eq 'days' && $name =~ m{\Adegree_day_sum}xms;
    return 1
        if $name =~ m{simulate|setpoints}xms && $arg =~ m{\A(?:t_out|q|q_air|q_mass|t_set)\z}xms;
    my $fit_series   = qr{power_law_fit|degree_day_regression}xms;
    my $other_series = qr{variable_base_fit|ach_from_decay_series}xms;
    my $series       = qr{$fit_series|$other_series}xms;
    my $array_arg    = qr{dp|q|t_mean|energy|times|conc}xms;
    return $name =~ m{\A(?:$series)}xms && $arg =~ m{\A(?:$array_arg)\z}xms
        || $arg eq 'months';
}

sub argument_types {
    my ( $name, $arg, $real ) = @_;
    my $network = $real eq 'float' ? 'Net32' : 'Net';
    return "record(Math::RiceMath::EnergyBasic::FFI::$network)*" if $arg eq 'net';
    return "$real\[2\]"                                          if $arg eq 'state';
    return ( "$real\[\]", 'size_t' )                             if is_list( $name, $arg );
    return 'sint32' if $arg eq 'kind' || $arg eq 'method';
    return 'size_t' if $arg eq 'steps';
    return $real;
}

sub flatten_input {
    my ( $name, $arg, $value ) = @_;
    croak "$arg must be an array reference" if ref $value ne 'ARRAY';
    my @flat;
    for my $item ( @{$value} ) {
        if ( $arg =~ m{\A(?:months|days|leaks)\z}xms
            || ( $arg eq 'out' && $name =~ m{two_node}xms ) )
        {
            my $size = $arg eq 'leaks' ? 3 : 2;
            croak 'Each item must be a pair or triple of the required size'
                if ref $item ne 'ARRAY' || @{$item} != $size;
            push @flat, @{$item};
        }
        else { push @flat, $item; }
    }
    croak 'Array elements must be scalars' if grep { !defined $_ || ref $_ } @flat;
    croak 'state must be a pair'           if $arg eq 'state' && @flat != 2;
    return \@flat;
}

sub inputs {
    my ( $name, $args, $values, $single ) = @_;
    my @input;
    for my $i ( 0 .. $#{$args} ) {
        my ( $arg, $value ) = ( $args->[$i], $values->[$i] );
        if ( $arg eq 'net' ) {
            croak 'net must be a hash reference' if ref $value ne 'HASH';
            my @fields = qw(c_air c_mass g_air_out g_air_mass g_mass_out);
            croak 'Network fields must be scalars'
                if grep { !defined $value->{$_} || ref $value->{$_} } @fields;
            my $class = 'Math::RiceMath::EnergyBasic::FFI::' . ( $single ? 'Net32' : 'Net' );
            push @input, $class->new( map { $_ => $value->{$_} } @fields );
        }
        elsif ( is_list( $name, $arg ) ) {
            my $flat = flatten_input( $name, $arg, $value );
            push @input, ( @{$flat} ? $flat : [0] );
            push @input, scalar @{$value} if $arg ne 'state';
        }
        else {
            croak "$arg must be a scalar" if !defined $value || ref $value;
            push @input, $value;
        }
    }
    return @input;
}

sub copy_outputs {
    my ( $name, $args, $input, $values ) = @_;
    my $offset = 0;

    for my $i ( 0 .. $#{$args} ) {
        my $arg = $args->[$i];
        if ( $arg eq 'out' || ( $arg eq 'hours' && $name =~ m{temperature_bins}xms ) ) {
            my @flat = @{ $input->[$offset] };
            if ( $name =~ m{two_node}xms ) {
                @flat = map { [ splice @flat, 0, 2 ] } 1 .. @{ $values->[$i] };
            }
            @{ $values->[$i] } = @flat;
        }
        $offset += is_list( $name, $arg ) && $arg ne 'state' ? 2 : 1;
    }
    return;
}

sub output_count {
    my ( $name, $pair ) = @_;
    return 4 if $name =~ m{\Avariable_base_fit}xms;
    return 3 if $name =~ m{\Adegree_day_regression}xms;
    return $pair ? 2 : 1;
}

sub make_function {
    my ( $name, $args, $single ) = @_;
    my $real         = $single ? 'float' : 'double';
    my @types        = map { argument_types( $name, $_, $real ) } @{$args};
    my $mutable      = $name =~ m{simulate|setpoints|temperature_bins}xms;
    my $pair         = $name =~ m{\Atwo_node_(?:steady|time_constants|step)}xms;
    my $count        = output_count( $name, $pair );
    my $fit          = $name =~ m{\Apower_law_fit}xms;
    my $layout_class = 'Math::RiceMath::EnergyBasic::FFI::' . ( $single ? 'Fit32' : 'Fit' );
    my $function     = instance()->function(
        "rm_energybasic_$name",
        [   @types,
<<<<<<< HEAD
            (   $mutable
                ? ()
                : ( $fit ? "record($layout_class)*" : $count > 1 ? "$real\[$count\]" : "$real*" )
            ),
=======
            $fit ? "record($layout_class)*" : ( ("$real*") x $count ),
>>>>>>> 074bb3ab9dcc75d5dcbef5b6f154e9bd6c263885
            'record(Math::RiceMath::EnergyBasic::FFI::Detail)*'
        ],
        'sint32'
    );
    return sub {
        croak 'Wrong argument count' if @_ != @{$args};
        my @input  = inputs( $name, $args, [@_], $single );
        my $detail = Math::RiceMath::EnergyBasic::FFI::Detail->new;
        my @out    = (0) x $count;
<<<<<<< HEAD
        my $out    = $fit ? $layout_class->new : $count > 1 ? \@out : \$out[0];
        my $code   = $function->call( @input, ( $mutable ? () : $out ), $detail );
=======
        my $out    = $fit ? $layout_class->new : undef;
        my @output = $fit ? ($out)             : map { \$_ } @out;
        my $code   = $function->call( @input, @output, $detail );
>>>>>>> 074bb3ab9dcc75d5dcbef5b6f154e9bd6c263885
        Math::RiceMath::EnergyBasic::Error->throw($detail) if $code;
        copy_outputs( $name, $args, \@input, [@_] );
        return $_[-1]  if $mutable;
        return \@out   if $pair;
        return $out[0] if !$fit && $count == 1;
        my @fields
            = $fit        ? qw(c n r_squared)
            : $count == 4 ? qw(base intercept slope r_squared)
            :               qw(intercept slope r_squared);
        return { map { $_ => $fit ? $out->$_ : shift @out } @fields };
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::EnergyBasic::FFI - Internal stateless C bindings

=head1 DESCRIPTION

C<instance> loads the override or repository library. C<make_function> creates wrappers. Each call owns its output and error storage. Records follow the C header.

Licence: MIT OR Apache-2.0.

=cut
