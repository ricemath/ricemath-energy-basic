package Math::RiceMath::EnergyBasic::Error;
use strict;
use warnings;
use Carp   qw(croak);
use Symbol qw(qualify_to_ref);
use overload q{""} => 'message', fallback => 1;
my @names = qw(Ok InvalidInput NoValue NullPointer Panic UnknownError);

sub throw {
    my ( $class, $detail ) = @_;
    my $status = $detail->code;
    my $kind   = $status & 255;
    my %error  = (
        status    => $status,
        kind      => $kind,
        kind_name => (qw(ok invalid_input no_value null_pointer panic unknown_error))[$kind],
        field     => $detail->field,
        reason    => $detail->reason,
        position  => ( $status >> 8 ) ? ( $status >> 8 ) - 1 : undef
    );
    my @fields = qw(expected found index expected_value found_value);
    for my $i ( 0 .. $#fields ) {
        my $field = $fields[$i];
        $error{$field} = $detail->$field if $detail->set & ( 1 << $i );
    }
    my $type = $names[$kind] // 'UnknownError';
    croak bless \%error, "${class}::$type";
}

sub message {
    my ($self) = @_;
    return $self->{message} // "$self->{kind_name}: $self->{field}: $self->{reason}";
}
for my $field (
    qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    no strict 'refs'
        ; ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install named read-only accessors.
    *{ qualify_to_ref( $field, __PACKAGE__ ) } = sub { return $_[0]->{$field}; };
}
for my $type ( @names[ 1 .. $#names ], 'LibraryNotFound' ) {
    no strict 'refs'
        ; ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Declare the finite set of error subclasses.
    *{ qualify_to_ref( __PACKAGE__ . "::${type}::ISA" ) } = [__PACKAGE__];
}
1;
__END__
=head1 NAME

Math::RiceMath::EnergyBasic::Error - Typed C library failures

=head1 DESCRIPTION

Errors stringify to a message. Accessors expose status, kind, kind_name, field,
reason and position (undef when absent). Numeric accessors expected, found, index,
expected_value and found_value return undef unless the C detail marks them valid.
C<throw($detail)> raises InvalidInput, NoValue, NullPointer, Panic or UnknownError.
LibraryNotFound reports the environment override and repository library path.

=head1 LICENSE

MIT OR Apache-2.0

=cut
