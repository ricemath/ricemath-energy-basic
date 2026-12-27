<?php
declare(strict_types=1);

// The page php/README.md: its frame, its table, and its example, which runs and gives the output.
require_once __DIR__ . '/support.php';

$page = (string) file_get_contents(root() . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
check(str_contains($page, '## Release notes'), 'the page has no ## Release notes');
check(
    str_contains($page, 'ffi.enable') && str_contains($page, 'preload'),
    'the page must explain ffi.enable and preload',
);
check(!str_contains($page, 'composer require ricemath/'), 'the page must not give a composer require command');
check(preg_match('~is on (Maven Central|Packagist|NuGet)~i', $page) === 0, 'the page says a package is published');

// Every function of the headers has its method on the page, or its reason in the tsv.
$start = strpos($page, '<!-- BEGIN function table -->');
$end = strpos($page, '<!-- END function table -->');
check($start !== false && $end !== false && $end > $start, 'the page has no function table markers');
$table = substr($page, (int) $start, (int) $end - (int) $start);
$excluded = excludedFunctions();
foreach (headerFunctions() as $name) {
    $method = camel($name);
    if (isset($excluded[$name])) {
        check(str_contains($page, $name), "the page does not name the excluded function $name");
    } else {
        check(str_contains($table, "`$method`"), "the table has no line for $method");
    }
}

// The example and its output come from the page. Run the example with a stand-in vendor/autoload.php.
check(
    preg_match('~## Complete example.*?```php\n(.*?)```.*?```text\n(.*?)```~s', $page, $found) === 1,
    'the page has no example with its output',
);
if ($GLOBALS['failures'] === 0) {
    $folder = root() . '/target/php/example';
    if (!is_dir($folder . '/vendor')) {
        mkdir($folder . '/vendor', 0777, true);
    }
    $autoload = var_export(root() . '/php/src/autoload.php', true);
    file_put_contents($folder . '/vendor/autoload.php', "<?php\nrequire $autoload;\n");
    file_put_contents($folder . '/example.php', $found[1]);
    $command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 '
        . escapeshellarg($folder . '/example.php') . ' 2>&1';
    $output = (string) shell_exec('cd ' . escapeshellarg($folder) . ' && ' . $command);
    check(trim($output) === trim($found[2]), "the example gives\n$output\nbut the page says\n{$found[2]}");
}
finish('page');
