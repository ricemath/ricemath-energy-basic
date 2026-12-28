<?php
declare(strict_types=1);

// Each C function of the headers needs a call in the wrapper, or a line with a reason.
require_once __DIR__ . '/support.php';

$names = headerFunctions();
check($names !== [], 'the headers have no function: the reader of the headers is broken');
$source = (string) file_get_contents(dirname(__DIR__) . '/src/EnergyBasic.php');
$excluded = excludedFunctions();

foreach (missingWrappers($names, $source, $excluded) as $name) {
    check(false, "function $name has no PHP call and no line in php/not-in-this-package.tsv");
}
foreach (array_keys($excluded) as $name) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names $name, which is not in the headers");
}
foreach ($names as $name) {
    $method = camel($name);
    check(
        isset($excluded[$name]) || method_exists(RiceMath\EnergyBasic\EnergyBasic::class, $method),
        "function $name has no method $method",
    );
}
// The check must find a function that has no call: take one call away from the source.
$probe = $names[0] ?? '';
$broken = str_replace('->rm_energybasic_' . $probe . '(', '->removed(', $source);
check(
    missingWrappers($names, $broken, $excluded) === [$probe] || isset($excluded[$probe]),
    'the coverage check does not find a function with no call',
);
echo 'coverage: ' . count($names) . " header functions, " . count($excluded) . " excluded\n";
finish('coverage');
