<?php
declare(strict_types=1);

namespace RiceMath\EnergyBasic;

/** Load the C library and move values between PHP and C memory. */
final class Native
{
    private static ?\FFI $ffi = null;

    private function __construct()
    {
    }

    /** Return the FFI object. The first call loads the library. */
    public static function ffi(): \FFI
    {
        if (self::$ffi === null) {
            $env = getenv('RICEMATH_ENERGY_BASIC_LIB');
            self::$ffi = self::load($env === false ? null : $env, dirname(__DIR__) . '/lib');
        }
        return self::$ffi;
    }

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_energy_basic_capi.dylib',
            'Windows' => 'ricemath_energy_basic_capi.dll',
            default => 'libricemath_energy_basic_capi.so',
        };
    }

    /**
     * Load the C library: the file of RICEMATH_ENERGY_BASIC_LIB, then the folder php/lib,
     * then the system search. The exception names what was tried.
     */
    public static function load(?string $env, string $libDir): \FFI
    {
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        if ($env !== null && $env !== '') {
            $tried[] = 'RICEMATH_ENERGY_BASIC_LIB=' . $env;
            return self::open($declarations, $env, $tried);
        }
        $tried[] = 'RICEMATH_ENERGY_BASIC_LIB (not set)';
        $local = $libDir . DIRECTORY_SEPARATOR . self::fileName();
        if (is_file($local)) {
            try {
                return self::open($declarations, $local, $tried);
            } catch (EnergyBasicException) {
                // The next place is tried; the failure stays in $tried.
            }
        } else {
            $tried[] = $local . ' (no such file)';
        }
        return self::open($declarations, self::fileName(), $tried);
    }

    /** @param list<string> $tried */
    private static function open(string $declarations, string $file, array $tried): \FFI
    {
        try {
            return \FFI::cdef($declarations, $file);
        } catch (\Throwable $error) {
            $tried[] = $file . ' (' . $error->getMessage() . ')';
            throw new EnergyBasicException(
                ErrorKind::LibraryNotFound,
                'cannot load the C library of ricemath-energy-basic; tried: ' . implode('; ', $tried),
            );
        }
    }

    /** Make a zeroed detail record. */
    public static function detail(\FFI $ffi): \FFI\CData
    {
        return $ffi->new('rm_energybasic_error_detail');
    }

    /** Throw the exception of a status code that is not 0. */
    public static function check(int $status, \FFI\CData $detail): void
    {
        if ($status !== 0) {
            throw EnergyBasicException::fromDetail($status, $detail);
        }
    }

    /** Read a C text as a PHP string. */
    public static function text(mixed $value): string
    {
        return is_string($value) ? $value : \FFI::string($value);
    }

    /**
     * Copy an input array to C memory. Nested lists are flattened in row order.
     * A null array gives a null pointer.
     *
     * @param array<mixed>|null $values
     */
    public static function input(\FFI $ffi, string $type, ?array $values, int $min): ?\FFI\CData
    {
        if ($values === null) {
            return null;
        }
        $flat = [];
        array_walk_recursive($values, static function (mixed $item) use (&$flat): void {
            $flat[] = $item;
        });
        if (count($flat) < $min) {
            throw EnergyBasicException::badArgument(
                'the array has ' . count($flat) . ' values; the call needs at least ' . $min,
            );
        }
        return self::buffer($ffi, $type, $flat, count($flat));
    }

    /**
     * Make a C array of a size, filled from the start with the values.
     *
     * @param array<mixed> $values
     */
    public static function buffer(\FFI $ffi, string $type, array $values, int $size): \FFI\CData
    {
        $buffer = $ffi->new($type . '[' . max(1, $size) . ']');
        $index = 0;
        foreach ($values as $item) {
            if ($index >= $size) {
                break;
            }
            if (!is_int($item) && !is_float($item)) {
                throw EnergyBasicException::badArgument('an array item is not a number');
            }
            $buffer[$index++] = $item;
        }
        return $buffer;
    }

    /**
     * Read the first values of a C array.
     *
     * @return list<float|int>
     */
    public static function list(\FFI\CData $buffer, int $count): array
    {
        $result = [];
        for ($index = 0; $index < $count; $index++) {
            $result[] = $buffer[$index];
        }
        return $result;
    }

    /**
     * Write values into a C array field.
     *
     * @param array<mixed> $values
     */
    public static function store(\FFI\CData $field, array $values): void
    {
        $index = 0;
        foreach ($values as $item) {
            $field[$index++] = $item;
        }
    }
}
