<?php
declare(strict_types=1);

// Replay the native reference stream that the Java replay test uses, with the same rule:
// the code, the field and the bits of each result must be equal. Then replay the
// uncertain reference with its relative tolerance 1e-9 and absolute tolerance 1e-12.
require_once __DIR__ . '/support.php';

use RiceMath\EnergyBasic\EnergyBasic;
use RiceMath\EnergyBasic\EnergyBasicException;

/**
 * @param list<float> $v
 * @return list<list<float>|float>
 */
function shaped(array $v, int $lead, array $widths, int ...$order): array
{
    $args = array_slice($v, 0, $lead);
    $at = $lead;
    foreach ($widths as $width) {
        $size = (int) $v[$at++] * $width;
        $args[] = array_slice($v, $at, $size);
        $at += $size;
    }
    check($at === count($v), 'stream shape');
    return array_map(static fn(int $index) => $args[$index - 1], $order);
}

/**
 * @param list<float> $v
 * @return list<list<float>|float>
 */
function decode(string $name, array $v): array
{
    $args = match ($name) {
        'degree_days_hitchin_months' => shaped($v, 3, [2], 4, 1, 2, 3),
        'ach_from_decay_series' => shaped($v, 1, [1, 1], 2, 3, 1),
        'degree_day_regression' => shaped($v, 2, [1, 1], 3, 4, 1, 2),
        'variable_base_fit' => shaped($v, 4, [1, 1], 5, 6, 1, 2, 3, 4),
        'neutral_level' => shaped($v, 4, [3], 5, 1, 2, 3, 4),
        'stack_flows' => shaped($v, 4, [3, 1], 5, 1, 2, 3, 4, 6),
        'rc1_simulate', 'rc1_heat_for_setpoints' => shaped($v, 4, [1, 1, 1], 1, 2, 3, 4, 5, 6, 7),
        'two_node_simulate' => shaped($v, 8, [1, 1, 1, 2], 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12),
        'temperature_bins' => shaped($v, 2, [1, 1], 3, 1, 2, 4),
        'degree_days_from_bins' => shaped($v, 2, [1, 1], 3, 4, 1, 2),
        'bin_energy' => shaped($v, 3, [1, 1], 4, 5, 1, 2, 3),
        default => $v,
    };
    if (str_starts_with($name, 'two_node_')) {
        return decodeTwoNode($name, $v, $args);
    }
    if ($name === 'power_law_fit') {
        $dp = (int) $v[0];
        check(count($v) === 2 + $dp + (int) $v[1], 'fit shape');
        return [array_slice($v, 2, $dp), array_slice($v, 2 + $dp)];
    }
    if ($name === 'hdd_hourly' || $name === 'cdd_hourly') {
        return [array_slice($v, 1), $v[0]];
    }
    if ($name === 'degree_day_sum') {
        return [array_slice($v, 3), $v[0], $v[1], $v[2]];
    }
    if (str_starts_with($name, 'iso13790_5r1c_')) {
        $args = [array_slice($v, 0, 6), $v[6], $v[7], array_slice($v, 8, 5)];
        return str_ends_with($name, 'demand_cn') ? [...$args, $v[13]] : $args;
    }
    if ($name === 'iso13790_gain_split') {
        return [...$args, [0.0, 0.0, 0.0]];
    }
    return str_starts_with($name, 'rc_network_') ? decodeNetwork($name, $v) : $args;
}

/**
 * @param list<float> $v
 * @param list<mixed> $args
 * @return list<mixed>
 */
function decodeTwoNode(string $name, array $v, array $args): array
{
    array_splice($args, 0, 5);
    array_unshift($args, array_slice($v, 0, 5));
    if ($name === 'two_node_step' || $name === 'two_node_simulate') {
        array_splice($args, 2, 2);
        array_splice($args, 2, 0, [array_slice($v, 6, 2)]);
    }
    if ($name !== 'two_node_simulate') {
        $args[] = [0.0, 0.0];
    }
    return $args;
}

/**
 * @param list<float> $v
 * @return list<mixed>
 */
function decodeNetwork(string $name, array $v): array
{
    $n = (int) $v[0];
    $at = 1;
    $args = [];
    foreach ([$n, $n, $n * $n] as $width) {
        $args[] = array_slice($v, $at, $width);
        $at += $width;
    }
    if (str_contains($name, 'step')) {
        $args[] = $v[$at++];
        $args[] = array_slice($v, $at, $n);
        $at += $n;
    }
    if (!str_ends_with($name, 'time_constants')) {
        $args[] = $v[$at++];
        $args[] = array_slice($v, $at, $n);
        $at += $n;
    }
    check($at === count($v), 'network shape');
    $args[] = array_fill(0, $n, 0.0);
    return $args;
}

function convert(mixed $value, \ReflectionParameter $parameter): mixed
{
    $type = (string) $parameter->getType();
    return match (true) {
        $type === 'float' => (float) $value,
        $type === 'int' => (int) $value,
        $type === 'array' => $value,
        default => new $type(...$value),
    };
}

/** @param list<float> $out */
function flatten(mixed $value, array &$out): void
{
    if ($value === null) {
        return;
    }
    if (is_int($value) || is_float($value)) {
        $out[] = (float) $value;
    } elseif (is_array($value)) {
        foreach ($value as $item) {
            flatten($item, $out);
        }
    } else {
        foreach (get_object_vars($value) as $item) {
            flatten($item, $out);
        }
    }
}

function bits(array $values): string
{
    return implode(',', array_map(static fn(float $x): string => bin2hex(pack('E', $x)), $values));
}

/** Replay one row. Return null when it agrees, or a text that says the difference. */
function replay(string $line): ?string
{
    $row = explode("\t", $line);
    check(count($row) === 8 && $row[0] === 'R', 'row format');
    $single = $row[1] === 'f32';
    $name = camel($row[2]) . ($single ? 'F32' : '');
    $method = new \ReflectionMethod(EnergyBasic::class, $name);
    $values = $row[4] === '' ? [] : array_map(
        static fn(string $hex): float => unpack('E', (string) hex2bin(str_pad($hex, 16, '0', STR_PAD_LEFT)))[1],
        explode(',', $row[4]),
    );
    $decoded = decode($row[2], $values);
    $parameters = $method->getParameters();
    check(count($parameters) === count($decoded), "$name argument count " . count($decoded));
    $args = [];
    foreach ($decoded as $index => $value) {
        $args[$index] = convert($value, $parameters[$index]);
    }
    $refs = [];
    foreach ($args as $index => $value) {
        $refs[$index] = &$args[$index];
    }
    $code = '0';
    $resultBits = '-';
    $field = '-';
    try {
        $result = $method->invokeArgs(null, $refs);
        $flat = [];
        flatten($result, $flat);
        if ((string) $method->getReturnType() !== 'array') {
            foreach ($parameters as $index => $parameter) {
                if ($parameter->getName() === 'out' && $parameter->isPassedByReference()) {
                    flatten($args[$index], $flat);
                }
            }
        }
        $resultBits = bits($flat);
    } catch (EnergyBasicException $error) {
        $code = (string) $error->cCode;
        $field = $error->field === '' ? '-' : $error->field;
    }
    if ($code !== $row[5] || $resultBits !== $row[6] || $field !== $row[7]) {
        return "{$row[1]} {$row[2]} {$row[3]}: expected " . implode('/', [$row[5], $row[6], $row[7]])
            . "; got $code/$resultBits/$field";
    }
    return null;
}

function replayStream(string $path): void
{
    $lines = file($path, FILE_IGNORE_NEW_LINES) ?: [];
    check($lines !== [], "the reference stream $path is empty");
    $covered = [];
    $rows = 0;
    foreach ($lines as $line) {
        if (!str_starts_with($line, "R\t")) {
            continue;
        }
        $difference = replay($line);
        check($difference === null, (string) $difference);
        $fields = explode("\t", $line);
        $covered[$fields[2]] = true;
        $rows++;
    }
    check(end($lines) === "END $rows", 'END row count');
    foreach (['f64', 'f32'] as $precision) {
        foreach ([5, 6, 7] as $column) {
            $row = null;
            foreach ($lines as $line) {
                $fields = explode("\t", $line);
                if ($fields[0] === 'R' && $fields[1] === $precision && ($fields[5] === '0') === ($column === 6)) {
                    $row = $fields;
                    break;
                }
            }
            check($row !== null, "no row to alter for $precision");
            $row[$column] = $column === 5 ? (string) ((int) $row[$column] + 256) : $row[$column] . '0';
            check(replay(implode("\t", $row)) !== null, 'replay must reject altered expectations');
        }
    }
    reportUncovered($covered);
    echo "replay: $rows rows, " . count($covered) . " functions, equal bits\n";
}

/** @param array<string, bool> $covered */
function reportUncovered(array $covered): void
{
    $have = array_map('camel', array_keys($covered));
    foreach (get_class_methods(EnergyBasic::class) as $method) {
        $plain = !preg_match('~(F32|U|Propagate)$~', $method);
        if ($plain && !in_array($method, $have, true) && !in_array(substr($method, 0, -3), $have, true)) {
            echo "no replay data: $method (the reference stream has no row for this function)\n";
        }
    }
}

function replayUncertain(string $path): void
{
    $count = 0;
    foreach (file($path, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        [$name, $values, $deviations, $gradient, $expected] = explode("\t", $line);
        $split = static fn(string $text): array => array_map('floatval', explode(',', $text));
        $method = camel($name) . 'Propagate';
        if (!method_exists(EnergyBasic::class, $method)) {
            echo "no uncertain replay: $name (the header has no propagate call of this name)\n";
            continue;
        }
        $result = EnergyBasic::$method($split($values), $split($deviations), null);
        $near = static fn(float $got, float $want): bool => abs($got - $want) <= max(1e-12, 1e-9 * abs($want));
        check($near($result->stdDev, (float) $expected), "$name standard deviation");
        foreach ($split($gradient) as $index => $want) {
            check($near($result->gradient[$index], $want), "$name gradient $index");
        }
        $count++;
    }
    check($count > 0, 'the uncertain reference has no row');
    echo "replay: $count uncertain rows\n";
}

$stream = $argv[1] ?? '';
check($stream !== '' && is_file($stream), 'usage: php replay.php reference.tsv uncertain_reference.tsv');
if ($GLOBALS['failures'] === 0) {
    replayStream($stream);
    replayUncertain($argv[2] ?? root() . '/tests/data/uncertain_reference.tsv');
}
finish('replay');
