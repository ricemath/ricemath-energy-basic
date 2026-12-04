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
    my $fit_series   = qr{power_law_fit|degree_day_regression}xms;
    my $other_series = qr{variable_base_fit|ach_from_decay_series}xms;
    my $series       = qr{$fit_series|$other_series}xms;
    my $array_arg    = qr{dp|q|t_mean|energy|times|conc}xms;
    return $name =~ m{\A(?:$series)}xms && $arg =~ m{\A(?:$array_arg)\z}xms
        || $arg eq 'months';
}

sub argument_types {
    my ( $name, $arg, $real ) = @_;
    return ( "$real\[\]", 'size_t' ) if is_list( $name, $arg );
    return 'sint32'                  if $arg eq 'kind';
    return 'size_t'                  if $arg eq 'steps';
    return $real;
}

sub inputs {
    my ( $name, $args, $values ) = @_;
    my @input;
    for my $i ( 0 .. $#{$args} ) {
        my ( $arg, $value ) = ( $args->[$i], $values->[$i] );
        if ( is_list( $name, $arg ) ) {
            croak "$arg must be an array reference" if ref $value ne 'ARRAY';
            my @flat;
            for my $item ( @{$value} ) {
                if ( $arg eq 'months' ) {
                    croak 'Each month must be a pair' if ref $item ne 'ARRAY' || @{$item} != 2;
                    push @flat, @{$item};
                }
                else { push @flat, $item; }
            }
            croak 'Array elements must be scalars' if grep { !defined $_ || ref $_ } @flat;
            push @input, ( @flat ? \@flat : [0] ), scalar @{$value};
        }
        else {
            croak "$arg must be a scalar" if !defined $value || ref $value;
            push @input, $value;
        }
    }
    return @input;
}

sub make_function {
    my ( $name, $args, $single ) = @_;
    my $real  = $single ? 'float' : 'double';
    my @types = map { argument_types( $name, $_, $real ) } @{$args};
    my $count
        = $name =~ m{\Avariable_base_fit}xms ? 4 : $name =~ m{\Adegree_day_regression}xms ? 3 : 1;
    my $fit          = $name =~ m{\Apower_law_fit}xms;
    my $layout_class = 'Math::RiceMath::EnergyBasic::FFI::' . ( $single ? 'Fit32' : 'Fit' );
    my $function     = instance()->function(
        "rm_energybasic_$name",
        [   @types,
            $fit ? "record($layout_class)*" : ( ("$real*") x $count ),
            'record(Math::RiceMath::EnergyBasic::FFI::Detail)*'
        ],
        'sint32'
    );
    return sub {
        croak 'Wrong argument count' if @_ != @{$args};
        my @input  = inputs( $name, $args, [@_] );
        my $detail = Math::RiceMath::EnergyBasic::FFI::Detail->new;
        my @out    = (0) x $count;
        my $out    = $fit ? $layout_class->new : undef;
        my @output = $fit ? ($out)             : map { \$_ } @out;
        my $code   = $function->call( @input, @output, $detail );
        Math::RiceMath::EnergyBasic::Error->throw($detail) if $code;
        return $out[0]                                     if !$fit && $count == 1;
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
