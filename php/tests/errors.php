<?php
declare(strict_types=1);

// Read an error: the kind, the field, the reason and the argument position.
require_once __DIR__ . '/support.php';

use RiceMath\EnergyBasic\EnergyBasic;
use RiceMath\EnergyBasic\EnergyBasicException;
use RiceMath\EnergyBasic\ErrorKind;
use RiceMath\EnergyBasic\Measured;

try {
    EnergyBasic::hddMean(NAN, 20.0, 18.0);
    check(false, 'hddMean with NaN must throw');
} catch (EnergyBasicException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'kind is InvalidInput');
    check($error->field === 't_min', 'field is t_min, got ' . $error->field);
    check($error->reason === 'must be finite', 'reason is "must be finite", got ' . $error->reason);
    check($error->position === 0, 'position is 0');
    check($error->cCode === 1 + 256, 'C code is kind + 256 * (position + 1)');
}
try {
    EnergyBasic::hddHourly([], 18.0);
    check(false, 'an empty list must throw');
} catch (EnergyBasicException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'empty list gives InvalidInput');
}
// A PHP array that is too short for the C call is refused before the call.
try {
    $out = [];
    EnergyBasic::rcNetworkSteady([1.0, 1.0], [1.0, 1.0], [1.0], 0.0, [0.0, 0.0], $out);
    check(false, 'a short matrix must throw');
} catch (EnergyBasicException $error) {
    check($error->kind === ErrorKind::BadArgument, 'a short matrix gives BadArgument');
}
// A result with a standard deviation and its note.
$result = EnergyBasic::hddMeanU(new Measured(5.0, 0.1), new Measured(15.0, 0.1), new Measured(18.0, 0.2));
check(abs($result->value - 8.0) < 1e-12, 'value of hddMeanU');
check($result->stdDev > 0.0 && $result->note === 0, 'standard deviation and note of hddMeanU');
check($result->noteText() === EnergyBasic::noteText(0), 'noteText gives the text of the note');
check(EnergyBasic::errorKindName(1) === 'invalid_input', 'error kind name');
check(EnergyBasic::version() !== '', 'version text');
// The package gives no PHP message with E_ALL (support.php stops on any message).
finish('errors');
