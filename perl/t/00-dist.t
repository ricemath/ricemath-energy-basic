package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;
use File::Spec;

my $perl_dir = 'perl';
$perl_dir = '.' if !-d $perl_dir && -f 'MANIFEST';

my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $perl_dir );
            $on_disk{$rel} = 1;
        },
    },
    $perl_dir
);

my %listed;
open my $fh, '<', "$perl_dir/MANIFEST" or croak "cannot open MANIFEST: $!";
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line eq q{};
    $listed{$line} = 1;
}
close $fh;

is( [ grep { !$listed{$_} } sort keys %on_disk ],      [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !-e "$perl_dir/$_" } sort keys %listed ], [], 'every MANIFEST line exists' );

my $cargo = -f 'Cargo.toml' ? 'Cargo.toml' : '../Cargo.toml';
open my $cfh, '<', $cargo or croak "cannot open Cargo.toml: $!";
my $cargo_version;
while ( my $line = <$cfh> ) {
    if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) {
        $cargo_version = $1;
        last;
    }
}
close $cfh;

unshift @INC, "$perl_dir/lib";
require Math::RiceMath::EnergyBasic;
is( $Math::RiceMath::EnergyBasic::VERSION, $cargo_version, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::EnergyBasic->can('import'), 'the module loads' );

done_testing;
1;
