package Math::RiceMath::EnergyBasic::FFI;
use strict;
use warnings;
use Carp         qw(croak carp);
use Scalar::Util ();
our @CARP_NOT = ('Math::RiceMath::EnergyBasic');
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
my $releases = 'https://github.com/ricemath/ricemath-energy-basic/releases';

sub library_names {
    my ($os) = @_;
    $os //= $^O;
    return qw(ricemath_energy_basic_capi.dll libricemath_energy_basic_capi.dll)
        if $os eq 'MSWin32';
    return ('libricemath_energy_basic_capi.dylib') if $os eq 'darwin';
    return ('libricemath_energy_basic_capi.so');
}

sub first_in_dirs {
    my ( $dirs, $names ) = @_;
    for my $dir ( @{$dirs} ) {
        next if !defined $dir || $dir eq q{};
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub env_dirs {
    my ($os) = @_;
    my $sep  = $os eq 'MSWin32' ? q{;} : q{:};
    my @dirs = map { split /\Q$sep\E/xms, $ENV{$_} // q{} } qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    push @dirs, split /\Q$sep\E/xms, $ENV{PATH} // q{} if $os eq 'MSWin32';
    return @dirs;
}

sub optional_path {
    my ( $module, $code ) = @_;
    my $path = eval {
        ( my $file = "$module.pm" ) =~ s{::}{/}xmsg;
        require $file;
        $code->();
    };
    return defined $path && !ref $path && -f $path ? $path : undef;
}

sub find_library {
    my (%option) = @_;
    my $os       = $option{os} // $^O;
    my @names    = library_names($os);
    my $env      = $ENV{RICEMATH_ENERGYBASIC_LIB};
    $env = $ENV{RICEMATH_ENERGY_BASIC_LIB} if !defined $env || $env eq q{};
    if ( defined $env && $env ne q{} ) {
        return $env if -f $env;
        croak
            bless { message => "Library not found: RICEMATH_ENERGYBASIC_LIB=$env; "
                . "platform file=$names[0]; prebuilt archives: $releases" },
            'Math::RiceMath::EnergyBasic::Error::LibraryNotFound';
    }
    my $found = optional_path(
        'Alien::RiceMath',
        sub {
            my $dir = Alien::RiceMath->dist_dir;
            return first_in_dirs( [ File::Spec->catdir( $dir, 'lib' ), $dir ], \@names );
        }
    );
    return $found if $found;
    my @share = map { File::Spec->catdir( $_, qw(auto share dist Math-RiceMath-EnergyBasic) ) }
        grep { defined && !ref } @INC;
    $found = first_in_dirs( \@share, \@names );
    return $found if $found;
    $found = optional_path( 'FFI::CheckLib',
        sub { return FFI::CheckLib::find_lib( lib => 'ricemath_energy_basic_capi' ); } );
    return $found if $found;
    my @system = ( env_dirs($os), qw(/usr/local/lib /usr/lib /opt/homebrew/lib) );
    $found = first_in_dirs( \@system, \@names );
    return $found if $found;
    $found = first_in_dirs( [ File::Spec->catdir( $root, 'target', 'release' ) ], \@names );
    return $found if $found;
    croak
        bless { message => "Library not found: set RICEMATH_ENERGYBASIC_LIB to the "
            . "full path of $names[0]; prebuilt archives: $releases" },
        'Math::RiceMath::EnergyBasic::Error::LibraryNotFound';
}

sub instance {
    return $ffi if $ffi;
    $ffi = FFI::Platypus->new( api => 2, lib => find_library() );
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
            (     $mutable   ? ()
                : $fit       ? "record($layout_class)*"
                : $count > 2 ? ( ("$real*") x $count )
                : $pair      ? "$real\[$count\]"
                :              "$real*"
            ),
            'record(Math::RiceMath::EnergyBasic::FFI::Detail)*'
        ],
        'sint32'
    );
    return sub {
        croak 'Wrong argument count' if @_ != @{$args};
        my @input  = inputs( $name, $args, [@_], $single );
        my $detail = Math::RiceMath::EnergyBasic::FFI::Detail->new;
        my @out    = (0) x $count;
        my $out    = $fit     ? $layout_class->new : $pair      ? \@out            : \$out[0];
        my @output = $mutable ? ()                 : $count > 2 ? map { \$_ } @out : ($out);
        my $code   = $function->call( @input, @output, $detail );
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

sub invalid_input {
    my ( $field, $reason ) = @_;
    croak bless {
        status    => 1,
        kind      => 1,
        kind_name => 'invalid_input',
        field     => $field,
        reason    => $reason,
        position  => undef
        },
        'Math::RiceMath::EnergyBasic::Error::InvalidInput';
}

sub measured_pair {
    my ( $arg, $item ) = @_;
    return ( $item, 0 ) if !ref $item;
    my $kind = Scalar::Util::blessed($item);
    invalid_input( $arg,
        'an Uncertain object would lose its correlations; pass { value => ..., std_dev => ... } '
            . 'records and use the gradient' )
        if defined $kind && ( $kind =~ m{Uncertain}xms || $item->can('std_dev') );
    invalid_input( $arg, 'must be a number or a { value => ..., std_dev => ... } record' )
        if defined $kind || ref $item ne 'HASH';
    my ( $value, $spread ) = @{$item}{qw(value std_dev)};
    invalid_input( $arg,      'record needs a scalar value' ) if !defined $value || ref $value;
    invalid_input( 'std_dev', "record of $arg needs a scalar std_dev" )
        if !defined $spread || ref $spread;
    return ( $value, $spread );
}

# Measured call: records are read here only, after the numeric path met a non-number.
sub make_measured {
    my ( $name, $args, $single, $plain ) = @_;
    my $real     = $single ? 'float' : 'double';
    my $count    = @{$args};
    my $function = instance()->function(
        "rm_energybasic_${name}_propagate" . ( $single ? '_f32' : q{} ),
        [   "$real\[$count\]", "$real\[$count\]", 'opaque', "$real*", "$real*", 'sint32*',
            "$real\[$count\]", 'record(Math::RiceMath::EnergyBasic::FFI::Detail)*'
        ],
        'sint32'
    );
    return sub {
        croak 'Wrong argument count' if @_ != $count;
        my ( @value, @spread );
        for my $i ( 0 .. $count - 1 ) {
            my ( $v, $u ) = measured_pair( $args->[$i], $_[$i] );
            push @value,  $v;
            push @spread, $u;
        }
        my $nominal = $plain->(@value);
        my $detail  = Math::RiceMath::EnergyBasic::FFI::Detail->new;
        my ( $out, $std, $note, @grad ) = ( 0, 0, 0, (0) x $count );
        my @value_copy  = @value;
        my @spread_copy = @spread;
        my $code
            = $function->call( \@value_copy, \@spread_copy, undef, \$out, \$std, \$note, \@grad,
            $detail );
        Math::RiceMath::EnergyBasic::Error->throw($detail) if $code;
        croak bless {
            status    => 2,
            kind      => 2,
            kind_name => 'no_value',
            field     => $name,
            reason    => 'no finite uncertainty',
            position  => undef
            },
            'Math::RiceMath::EnergyBasic::Error::NoValue'
            if ( $note & 255 ) == 2;
        carp 'near_limit' . ( $note >> 8 ? ": $args->[ ( $note >> 8 ) - 1 ]" : q{} )
            if ( $note & 255 ) == 1;
        return { value => $nominal, std_dev => $std, gradient => [@grad] };
    };
}
my @building_fields = qw(h_ve h_is h_w h_ms h_em c_m);
my @input_fields    = qw(t_sup t_ext phi_air phi_surface phi_mass);
my @state_fields    = qw(mass_end mass_mean surface air);

sub field_values {
    my ( $arg, $value, $fields ) = @_;
    invalid_input( $arg, 'must be a hash reference' ) if ref $value ne 'HASH';
    my @list;
    for my $field ( @{$fields} ) {
        my $item = $value->{$field};
        invalid_input( $field, "$arg needs a scalar $field" ) if !defined $item || ref $item;
        push @list, $item;
    }
    return \@list;
}

sub scalar_value {
    my ( $arg, $value ) = @_;
    invalid_input( $arg, 'must be a scalar' ) if !defined $value || ref $value;
    return $value;
}

sub detail_error {
    my ( $code, $detail ) = @_;
    Math::RiceMath::EnergyBasic::Error->throw($detail) if $code;
    return;
}

# The 5R1C step and demand functions: records are hash references, the state is a hash reference.
sub make_five_r_one_c {
    my ( $name, $single ) = @_;
    my $real     = $single ? 'float' : 'double';
    my $demand   = $name =~ m{demand}xms;
    my $count    = $demand ? 1 : 4;
    my $function = instance()->function(
        "rm_energybasic_$name" . ( $single ? '_f32' : q{} ),
        [   "$real\[6]", $real, $real, "$real\[5]",
            ( $demand ? $real    : () ),
            ( $demand ? "$real*" : "$real\[4]" ),
            'record(Math::RiceMath::EnergyBasic::FFI::Detail)*'
        ],
        'sint32'
    );
    return sub {
        croak 'Wrong argument count' if @_ != ( $demand ? 5 : 4 );
        my ( $building, $dt, $mass, $input, $set_air ) = @_;
        my $b      = field_values( 'building', $building, \@building_fields );
        my $in     = field_values( 'input',    $input,    \@input_fields );
        my @scalar = ( scalar_value( 'dt', $dt ), scalar_value( 'mass', $mass ) );
        push @scalar, scalar_value( 'set_air', $set_air ) if $demand;
        my $detail = Math::RiceMath::EnergyBasic::FFI::Detail->new;
        my @out    = (0) x $count;
        my $result = $demand ? \$out[0] : \@out;
        my $code   = $function->call( $b, @scalar[ 0, 1 ], $in, @scalar[ 2 .. $#scalar ],
            $result, $detail );
        detail_error( $code, $detail );
        return $out[0] if $demand;
        return { map { $state_fields[$_] => $out[$_] } 0 .. 3 };
    };
}

# Heating records contain only consecutive doubles, including the two twelve-month arrays.
sub make_heating {
    my ($name) = @_;
    my $year = $name eq 'heating_energy_year';
    my @args
        = $year
        ? qw(mean_temperatures daily_sigmas leap_year t_set gains ua efficiency)
        : qw(degree_days_year ua efficiency);
    my @types
        = $year
        ? ( 'double[]', 'size_t', 'double[]', 'size_t', 'sint32', ('double') x 4 )
        : ('double') x 3;
    my $count = $year ? 29 : 2;
    my $function
        = instance()
        ->function( "rm_energybasic_$name",
        [ @types, "double[$count]", 'record(Math::RiceMath::EnergyBasic::FFI::Detail)*' ],
        'sint32' );
    return sub {
        croak 'Wrong argument count' if @_ != @args;
        my @input;
        for my $i ( 0 .. $#args ) {
            my $arg = $args[$i];
            if ( $year && $i < 2 ) {
                my $flat = flatten_input( $name, $arg, $_[$i] );
                push @input, ( @{$flat} ? $flat : [0] ), scalar @{$flat};
            }
            else { push @input, scalar_value( $arg, $_[$i] ); }
        }
        my @out    = (0) x $count;
        my $detail = Math::RiceMath::EnergyBasic::FFI::Detail->new;
        detail_error( $function->call( @input, \@out, $detail ), $detail );
        return { heat_kwh => $out[0], energy_kwh => $out[1] } if !$year;
        return {
            base_temperature  => $out[0],
            degree_days       => [ @out[ 1 .. 12 ] ],
            degree_days_year  => $out[13],
            energy_kwh_months => [ @out[ 14 .. 25 ] ],
            energy_kwh_year   => $out[26],
            heat_kwh_year     => $out[27],
            mean_power_w      => $out[28]
        };
    };
}

sub make_gain_split {
    my ($single) = @_;
    my $real = $single ? 'float' : 'double';
    my $function
        = instance()->function( 'rm_energybasic_iso13790_gain_split' . ( $single ? '_f32' : q{} ),
        [ ($real) x 7, "$real\[3]", 'record(Math::RiceMath::EnergyBasic::FFI::Detail)*' ],
        'sint32' );
    my @names = qw(phi_int phi_sol air_fraction a_m a_t h_w h_surface);
    return sub {
        croak 'Wrong argument count' if @_ != @names;
        my @value  = map { scalar_value( $names[$_], $_[$_] ) } 0 .. $#names;
        my $detail = Math::RiceMath::EnergyBasic::FFI::Detail->new;
        my @out    = ( 0, 0, 0 );
        detail_error( $function->call( @value, \@out, $detail ), $detail );
        return \@out;
    };
}

sub node_list {
    my ( $arg, $value, $size ) = @_;
    invalid_input( $arg, 'must be an array reference' )       if ref $value ne 'ARRAY';
    invalid_input( $arg, "wrong length: needs $size values" ) if @{$value} != $size;
    invalid_input( $arg, 'values must be scalars' ) if grep { !defined $_ || ref $_ } @{$value};
    return [ @{$value} ];
}

sub node_matrix {
    my ( $value, $n ) = @_;
    invalid_input( 'g', 'must be an array reference' )  if ref $value ne 'ARRAY';
    invalid_input( 'g', "wrong length: needs $n rows" ) if @{$value} != $n;
    return [ map { @{ node_list( 'g', $_, $n ) } } @{$value} ];
}

# The N-node network functions: lists are array references, g is an array of rows.
sub make_network {
    my ( $name, $single ) = @_;
    my $real = $single ? 'float' : 'double';
    my @args
        = $name =~ m{steady}xms         ? qw(capacitance g_out g t_out heat)
        : $name =~ m{time_constants}xms ? qw(capacitance g_out g)
        :                                 qw(capacitance g_out g dt state t_out heat);
    my %is_list  = map { $_ => 1 } qw(capacitance g_out g state heat);
    my @types    = map { $is_list{$_} ? "$real\[]" : $real } @args;
    my $function = instance()->function( "rm_energybasic_$name" . ( $single ? '_f32' : q{} ),
        [ 'size_t', @types, "$real\[]", 'record(Math::RiceMath::EnergyBasic::FFI::Detail)*' ],
        'sint32' );
    return sub {
        croak 'Wrong argument count'                                 if @_ != @args;
        invalid_input( 'capacitance', 'must be an array reference' ) if ref $_[0] ne 'ARRAY';
        my $n = @{ $_[0] };
        invalid_input( 'capacitance', 'wrong length: needs 1 to 8 nodes' ) if $n < 1 || $n > 8;
        my @input;
        for my $i ( 0 .. $#args ) {
            my $arg = $args[$i];
            push @input,
                  $arg eq 'g'    ? node_matrix( $_[$i], $n )
                : $is_list{$arg} ? node_list( $arg, $_[$i], $n )
                :                  scalar_value( $arg, $_[$i] );
        }
        my $detail = Math::RiceMath::EnergyBasic::FFI::Detail->new;
        my @out    = (0) x $n;
        detail_error( $function->call( $n, @input, \@out, $detail ), $detail );
        return \@out;
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::EnergyBasic::FFI - Internal stateless C bindings

=head1 DESCRIPTION

C<instance> loads the library. C<find_library> searches in this order: C<RICEMATH_ENERGYBASIC_LIB>, Alien::RiceMath, the share directory, FFI::CheckLib and system paths, then the repository build. C<make_function> creates wrappers. Each call owns its output and error storage. Records follow the C header.

Licence: MIT OR Apache-2.0.

=cut
