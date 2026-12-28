<?php
declare(strict_types=1);

// Shared helpers of the plain test programs. A test ends with exit code 1 on a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    fwrite(STDERR, "PHP message: $message in $file:$line\n");
    exit(1);
});
require_once dirname(__DIR__) . '/src/autoload.php';

$GLOBALS['failures'] = 0;

function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, "FAIL: $message\n");
        $GLOBALS['failures']++;
    }
}

function finish(string $name): never
{
    if ($GLOBALS['failures'] > 0) {
        fwrite(STDERR, "$name: {$GLOBALS['failures']} failure(s)\n");
        exit(1);
    }
    echo "$name: ok\n";
    exit(0);
}

function camel(string $text): string
{
    return lcfirst(str_replace('_', '', ucwords($text, '_')));
}

function root(): string
{
    return dirname(__DIR__, 2);
}

/** @return list<string> the names of the C functions in the headers, without the prefix */
function headerFunctions(): array
{
    $names = [];
    foreach (glob(root() . '/capi/include/*.h') ?: [] as $header) {
        $text = (string) preg_replace('~/\*.*?\*/~s', '', (string) file_get_contents($header));
        preg_match_all('~^[A-Za-z_][^;{}()]*?\brm_energybasic_(\w+)\(~m', $text, $found);
        array_push($names, ...$found[1]);
    }
    return array_values(array_unique($names));
}

/**
 * @param list<string> $names
 * @param array<string, string> $excluded
 * @return list<string> the names with no call in the source and no reason line
 */
function missingWrappers(array $names, string $source, array $excluded): array
{
    $missing = [];
    foreach ($names as $name) {
        if (!str_contains($source, '->rm_energybasic_' . $name . '(') && !isset($excluded[$name])) {
            $missing[] = $name;
        }
    }
    return $missing;
}

/** @return array<string, string> function => reason */
function excludedFunctions(): array
{
    $result = [];
    foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $parts = explode("\t", $line, 2);
        check(count($parts) === 2 && trim($parts[1]) !== '', "not-in-this-package.tsv line has no reason: $line");
        $result[$parts[0]] = $parts[1] ?? '';
    }
    return $result;
}

function libraryPath(): string
{
    $path = getenv('RICEMATH_ENERGY_BASIC_LIB');
    return $path === false ? '' : $path;
}
