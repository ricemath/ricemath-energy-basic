package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use File::Temp ();
use Math::RiceMath::EnergyBasic ();

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "Cannot read $path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "Cannot close $path: $!";
    return $text;
}

my $root   = File::Spec->rel2abs("$Bin/../..");
my $doc    = read_text("$root/docs/perl.md");
my $script = "$root/perl/examples/example.pl";
my $source = read_text($script);

# Given the documented example, when read, then its Perl block equals the runnable script.
my ($code) = $doc =~ m{^[#][#][ ]Quick[ ]start\n.*?^```perl\n(.*?)^```$}xms;
ok( defined $code, 'document has a Perl example block' );
is( $code, $source, 'document Perl block equals example.pl' );

# Given every public export, when the API table is read, then it names each function.
for my $name (@Math::RiceMath::EnergyBasic::EXPORT_OK) {
    like( $doc, qr/`\Q$name\E`/xms, "$name documented" );
}

# Given the example, when executed, then every output line equals its documented line.
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ( $prefix, $expected ) = $doc =~ m{\A(.*?^\Q$marker\E\n```text\n)(.*?)^```$}xms;
ok( defined $expected, 'expected output block follows the marker' );
BAIL_OUT('missing expected output block') if !defined $expected;
open my $pipe, '-|', $^X, "-I$root/perl/lib", $script or croak "Cannot run example: $!";
my $actual = do { local $/ = undef; <$pipe> };
close $pipe;
is( $?, 0, 'example exits successfully' );
my @want = split /\n/xms, $expected, -1;
my @got  = split /\n/xms, $actual,   -1;
is( scalar @got, scalar @want, 'example output line count' );
my $first = 1 + ( $prefix =~ tr/\n/\n/ );

for my $i ( 0 .. $#want ) {
    is( $got[$i], $want[$i],
        'example output line ' . ( $i + 1 ) . ' (docs/perl.md line ' . ( $first + $i ) . ')' );
}
# Given each example block of the page, when its program runs, then its output equals the block after it.
my $count = 0;
while ( $doc =~ m{<!--[ ]example:[ ](\w+)[ ]-->\s*```perl\n(.*?)```\s*```text\n(.*?)```}xmsg ) {
    my ( $label, $program, $want_text ) = ( $1, $2, $3 );
    $program   =~ s{^[ ]{2}}{}xmsg;
    $want_text =~ s{^[ ]{2}}{}xmsg;
    my ( $fh, $file ) = File::Temp::tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$fh} $program or croak "Cannot write $file: $!";
    close $fh or croak "Cannot close $file: $!";
    open my $run, '-|', $^X, "-I$root/perl/lib", $file or croak "Cannot run $label: $!";
    my $out = do { local $/ = undef; <$run> };
    close $run;
    is( $?, 0, "page example $label exits successfully" );
    is( $out, $want_text, "page example $label output equals the page" );
    $count++;
}
cmp_ok( $count, '>=', 33, 'page has an example for each documented function and one error example' );
done_testing;
1;
