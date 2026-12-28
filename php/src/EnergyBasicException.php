<?php
declare(strict_types=1);

namespace RiceMath\EnergyBasic;

/** The only exception of the package. It has the fields of the C error detail. */
final class EnergyBasicException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $cCode = 0,
        public readonly int $position = -1,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($message, $cCode);
    }

    /** Make the exception of a C status code and its detail record. */
    public static function fromDetail(int $status, \FFI\CData $detail): self
    {
        $kind = ErrorKind::tryFrom($status & 255) ?? ErrorKind::UnknownError;
        $field = Native::text($detail->field);
        $reason = Native::text($detail->reason);
        $message = $kind->name . ($field === '' ? '' : ': ' . $field)
            . ($reason === '' ? '' : ': ' . $reason);
        return new self(
            $kind,
            $message,
            $status,
            ($status >> 8) - 1,
            $field,
            $reason,
            $detail->set,
            $detail->expected,
            $detail->found,
            $detail->index,
            $detail->expected_value,
            $detail->found_value,
        );
    }

    /** Make the exception of a PHP argument that the C library cannot take. */
    public static function badArgument(string $message): self
    {
        return new self(ErrorKind::BadArgument, $message);
    }
}
