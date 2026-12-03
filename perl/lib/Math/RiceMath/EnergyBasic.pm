package Math::RiceMath::EnergyBasic;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::EnergyBasic - Perl binding of the ricemath-energy-basic C library

=head1 SYNOPSIS

    use Math::RiceMath::EnergyBasic ();
    print $Math::RiceMath::EnergyBasic::VERSION, "\n";

=head1 DESCRIPTION

This dist binds the C library built by the C<capi/> package with
L<FFI::Platypus>. Later releases add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
