<?php
declare(strict_types=1);

// WPX Phase 3 — external symbol existence check (PHP port of verify-symbols.ps1)
//
// Checks every PHP and WordPress symbol the language specification names
// against (a) the PHP binary's own function/class tables and (b) optionally
// a WordPress source tree's function declarations.
//
// Usage (from the repo root):
//   php tools/verify-symbols.php [--wp-root <path-to-wordpress-source>]
// Without --wp-root, only the PHP-side checks run (WordPress checks skipped).
// Exit code: 0 = every performed check passed; 1 = at least one failure.

$PhpFunctions = [
    'trim', 'strip_tags', 'strlen', 'mb_strlen', 'mb_substr',
    'mb_strtolower', 'mb_strtoupper', 'filter_var', 'intdiv',
    'max', 'min', 'count', 'floor', 'error_log',
    'is_scalar', 'is_array', 'is_string',
];

$PhpConstants = ['FILTER_VALIDATE_EMAIL'];

$PhpTypes = [
    'RuntimeException', 'TypeError', 'DivisionByZeroError', 'Error',
    'Exception', 'Throwable', 'DateTimeImmutable',
];

$WpFunctions = [
    'add_action', 'add_filter', 'add_menu_page',
    'current_user_can',
    'esc_attr', 'esc_html', 'esc_url',
    'get_post', 'get_post_meta', 'get_post_type',
    'is_multisite', 'is_wp_error',
    'register_activation_hook', 'register_block_type',
    'register_post_type', 'register_rest_route', 'register_uninstall_hook',
    'sanitize_text_field', 'update_post_meta',
    'wp_die', 'wp_insert_post', 'wp_kses_post', 'wp_verify_nonce',
    'check_admin_referer', 'check_ajax_referer',
];

$WpClasses = ['WP_Error', 'WP_REST_Request', 'wpdb'];

$WpMethods = [
    'WP_Error::get_error_code' => 'wp-includes/class-wp-error.php',
    'WP_Error::get_error_message' => 'wp-includes/class-wp-error.php',
    'WP_REST_Request::get_param' => 'wp-includes/rest-api/class-wp-rest-request.php',
    'WP_REST_Request::get_url_params' => 'wp-includes/rest-api/class-wp-rest-request.php',
    'WP_REST_Request::get_parameter_order' => 'wp-includes/rest-api/class-wp-rest-request.php',
    'wpdb::prepare' => 'wp-includes/class-wpdb.php',
    'wpdb::get_results' => 'wp-includes/class-wpdb.php',
    'wpdb::get_row' => 'wp-includes/class-wpdb.php',
    'wpdb::get_var' => 'wp-includes/class-wpdb.php',
    'wpdb::query' => 'wp-includes/class-wpdb.php',
    'wpdb::insert' => 'wp-includes/class-wpdb.php',
];

$WpProperties = [
    'wpdb::$insert_id' => 'wp-includes/class-wpdb.php',
];

$failures = 0;
$checks = 0;

function pass_line(string $msg): void
{
    echo "ok    {$msg}\n";
}

function fail_line(string $msg): void
{
    global $failures;
    $failures++;
    echo "FAIL  {$msg}\n";
}

$args = $argv ?? [];
$wpRoot = null;
for ($i = 1; $i < count($args); $i++) {
    if ($args[$i] === '--wp-root' && isset($args[$i + 1])) {
        $wpRoot = $args[++$i];
    }
}

$phpFuncSet = [];
foreach (get_defined_functions()['internal'] as $f) {
    $phpFuncSet[strtolower($f)] = true;
}
$phpTypeSet = [];
foreach (array_merge(get_declared_classes(), get_declared_interfaces()) as $c) {
    $phpTypeSet[strtolower($c)] = true;
}
$phpConstantSet = [];
foreach (get_defined_constants(true) as $group) {
    foreach (array_keys($group) as $name) {
        $phpConstantSet[strtolower($name)] = true;
    }
}

echo "\nPHP functions:\n";
foreach ($PhpFunctions as $n) {
    $checks++;
    if (isset($phpFuncSet[strtolower($n)])) { pass_line("php {$n}"); } else { fail_line("php {$n} (not in PHP's internal function table)"); }
}

echo "\nPHP constants:\n";
foreach ($PhpConstants as $n) {
    $checks++;
    if (isset($phpConstantSet[strtolower($n)])) { pass_line("php const {$n}"); } else { fail_line("php const {$n}"); }
}

echo "\nPHP classes/interfaces:\n";
foreach ($PhpTypes as $n) {
    $checks++;
    if (isset($phpTypeSet[strtolower($n)])) { pass_line("php type {$n}"); } else { fail_line("php type {$n} (not declared)"); }
}

if ($wpRoot !== null && is_dir($wpRoot)) {
    $wpFiles = [];
    $it = new RecursiveIteratorIterator(new RecursiveDirectoryIterator($wpRoot));
    foreach ($it as $file) {
        if (!$file->isFile()) {
            continue;
        }
        $path = $file->getPathname();
        if (preg_match('#[/\\\\]tests?[/\\\\]#', $path)) {
            continue;
        }
        if (substr($path, -4) === '.php') {
            $wpFiles[] = $path;
        }
    }
    $wpFuncSet = [];
    foreach ($wpFiles as $path) {
        $src = file_get_contents($path) ?: '';
        if (preg_match_all('/^\s*function\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(/m', $src, $m)) {
            foreach ($m[1] as $fn) {
                $wpFuncSet[strtolower($fn)] = true;
            }
        }
    }

    echo "\nWordPress functions:\n";
    foreach ($WpFunctions as $n) {
        $checks++;
        if (isset($wpFuncSet[strtolower($n)])) { pass_line("wp {$n}"); } else { fail_line("wp {$n} (no function declaration in WP source)"); }
    }

    echo "\nWordPress classes:\n";
    foreach ($WpClasses as $n) {
        $checks++;
        $found = null;
        foreach ($wpFiles as $path) {
            $src = file_get_contents($path) ?: '';
            if (preg_match('/^\s*(abstract\s+|final\s+)?class\s+' . preg_quote($n, '/') . '\b/m', $src)) {
                $found = basename($path);
                break;
            }
        }
        if ($found !== null) { pass_line("wp class {$n} ({$found})"); } else { fail_line("wp class {$n}"); }
    }

    echo "\nWordPress methods:\n";
    ksort($WpMethods);
    foreach ($WpMethods as $method => $rel) {
        $checks++;
        $parts = explode('::', $method);
        $name = $parts[1];
        $path = $wpRoot . '/' . $rel;
        if (!is_file($path)) {
            fail_line("{$method} (source file missing: {$rel})");
            continue;
        }
        $src = file_get_contents($path) ?: '';
        if (preg_match('/function\s+' . preg_quote($name, '/') . '\s*\(/', $src)) { pass_line($method); } else { fail_line("{$method} (no declaration in {$rel})"); }
    }

    echo "\nWordPress properties:\n";
    ksort($WpProperties);
    foreach ($WpProperties as $prop => $rel) {
        $checks++;
        $parts = explode('::', $prop);
        $name = ltrim($parts[1], '$');
        $path = $wpRoot . '/' . $rel;
        if (!is_file($path)) {
            fail_line("{$prop} (source file missing: {$rel})");
            continue;
        }
        $src = file_get_contents($path) ?: '';
        if (preg_match('/\$' . preg_quote($name, '/') . '\s*[;=]/', $src)) { pass_line($prop); } else { fail_line("{$prop} (no declaration in {$rel})"); }
    }
} else {
    echo "\nWordPress checks skipped (pass --wp-root <path> to check against a WordPress source tree).\n";
}

echo "\n{$checks} checks, {$failures} failure(s).\n";
exit($failures > 0 ? 1 : 0);
