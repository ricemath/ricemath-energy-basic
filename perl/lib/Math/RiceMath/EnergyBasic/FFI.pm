package Math::RiceMath::EnergyBasic::FFI;
use strict;
use warnings;
use FFI::Platypus;
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::EnergyBasic::Error;
{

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

    package Math::RiceMath::EnergyBasic::FFI::Fit;
    use FFI::Platypus::Record;
    record_layout_1(qw(double c double n double r_squared));
}
{

    package Math::RiceMath::EnergyBasic::FFI::Fit32;
    use FFI::Platypus::Record;
    record_layout_1(qw(float c float n float r_squared));
}
my $ffi;

sub instance {
    return $ffi if $ffi;
    my $root = File::Spec->rel2abs(__FILE__);
    $root = dirname($root) for 1 .. 6;
    my $suffix   = $^O eq 'darwin' ? 'dylib' : 'so';
    my $fallback = File::Spec->catfile( $root, 'target', 'release',
        "libricemath_energy_basic_capi.$suffix" );
    my $override = $ENV{RICEMATH_ENERGY_BASIC_LIB};
    my $path     = defined $override ? $override : $fallback;
    if ( !-f $path ) {
        die bless { message => 'Library not found: RICEMATH_ENERGY_BASIC_LIB='
                . ( $override // '(unset)' )
                . "; repository library=$fallback" },
            'Math::RiceMath::EnergyBasic::Error::LibraryNotFound';
    }
    $ffi = FFI::Platypus->new( api => 2, lib => $path );
    return $ffi;
}

sub bind {
    my ( $name, $args, $single ) = @_;
    my $real = $single ? 'float' : 'double';
    my @types;
    for my $arg ( @{$args} ) {
        push @types, $arg =~ m{\A(?:kind|steps)\z}xms
            ? ( $arg eq 'kind' ? 'sint32' : 'size_t' )
            : $arg =~ m{\A(?:dp|q|t_mean_list|energy|times|conc_list|months)\z}xms
            ? ( "$real\[\]", 'size_t' )
            : $real;
    }
    my $count
        = $name =~ m{\Avariable_base_fit}xms ? 4 : $name =~ m{\Adegree_day_regression}xms ? 3 : 1;
    my $fit      = $name =~ m{\Apower_law_fit}xms;
    my $record   = 'Math::RiceMath::EnergyBasic::FFI::' . ( $single ? 'Fit32' : 'Fit' );
    my $function = instance()->function(
        "rm_energybasic_$name",
        [   @types,
            $fit ? "record($record)*" : $count > 1 ? "$real\[$count\]" : "$real*",
            'record(Math::RiceMath::EnergyBasic::FFI::Detail)*'
        ],
        'sint32'
    );
    return sub {
        die "Expected " . scalar( @{$args} ) . ' arguments' if @_ != @{$args};
        my @input;
        for my $i ( 0 .. $#{$args} ) {
            my $value = $_[$i];
            if ( ref $value eq 'ARRAY' ) {
                my @flat = map { ref $_ eq 'ARRAY' ? @{$_} : $_ } @{$value};
                push @input, ( @flat ? \@flat : [0] ), scalar @{$value};
            }
            else { push @input, $value; }
        }
        my $detail = Math::RiceMath::EnergyBasic::FFI::Detail->new;
        my @out    = (0) x $count;
        my $out    = $fit ? $record->new : $count > 1 ? \@out : \$out[0];
        my $code   = $function->call( @input, $out, $detail );
        Math::RiceMath::EnergyBasic::Error->throw($detail)  if $code;
        return { map { $_ => $out->$_ } qw(c n r_squared) } if $fit;
        return {
            map { $_ => shift @out } (
                $count == 4 ? qw(base intercept slope r_squared) : qw(intercept slope r_squared)
            )
            }
            if $count > 1;
        return $out[0];
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::EnergyBasic::FFI - Internal stateless C bindings

=head1 DESCRIPTION

C<instance> loads RICEMATH_ENERGY_BASIC_LIB, or the repository release library.
C<bind> creates a wrapper with caller-owned output and error storage per call.
Records follow the C header, including fixed-size inline error text arrays.

=head1 LICENSE

MIT OR Apache-2.0

=cut
