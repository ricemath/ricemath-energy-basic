<?php
declare(strict_types=1);

// Loader order: RICEMATH_ENERGY_BASIC_LIB, then php/lib, then the system search.
require_once __DIR__ . '/support.php';

use RiceMath\EnergyBasic\EnergyBasicException;
use RiceMath\EnergyBasic\ErrorKind;
use RiceMath\EnergyBasic\Native;

$library = libraryPath();
check($library !== '' && is_file($library), 'set RICEMATH_ENERGY_BASIC_LIB to the built library');
$empty = sys_get_temp_dir() . '/ricemath-energy-basic-no-lib-' . getmypid();

// 1. An explicit file loads. A bad explicit file fails and names the file; it does not fall back.
check(Native::load($library, $empty) instanceof FFI, 'the explicit file loads');
try {
    Native::load('/no/such/library.so', dirname($library));
    check(false, 'a bad explicit file must throw');
} catch (EnergyBasicException $error) {
    check($error->kind === ErrorKind::LibraryNotFound, 'a bad file gives LibraryNotFound');
    check(str_contains($error->getMessage(), '/no/such/library.so'), 'the message names the file');
}
// 2. With no variable, a library in the folder is used.
$folder = $empty;
mkdir($folder);
copy($library, $folder . '/' . Native::fileName());
check(Native::load(null, $folder) instanceof FFI, 'the folder library loads');
unlink($folder . '/' . Native::fileName());
// 3. With nothing, the system search fails and the exception names what was tried.
try {
    Native::load(null, $folder);
    check(false, 'no library must throw');
} catch (EnergyBasicException $error) {
    $text = $error->getMessage();
    check($error->kind === ErrorKind::LibraryNotFound, 'no library gives LibraryNotFound');
    check(str_contains($text, 'RICEMATH_ENERGY_BASIC_LIB'), 'the message names the variable');
    check(str_contains($text, $folder), 'the message names the folder');
    check(str_contains($text, Native::fileName()), 'the message names the system search');
}
rmdir($folder);
finish('loader');
