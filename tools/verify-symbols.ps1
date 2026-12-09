# WPX Phase 3 — external symbol existence check
#
# Checks every PHP and WordPress symbol the language specification names
# against (a) the PHP binary's own function/class tables and (b) the
# WordPress source tree's function declarations.
#
# What this proves: the names are spelled correctly and exist in the target
# versions. What it does NOT prove: that the generated code behaves correctly.
# Behaviour is untested until Phase 5 (compiler) / 10 (matrix).
#
# Usage (from the repo root):
#   powershell -ExecutionPolicy Bypass -File tools/verify-symbols.ps1
# Optional overrides:
#   -PhpExe <path to php.exe> -WpRoot <path to WordPress source>
#   -PhpFunctionsFile <txt> -WpFunctionsFile <txt>
#
# Exit code: 0 = every curated symbol exists; 1 = at least one missing.

param(
    [string]$PhpExe = "$env:LOCALAPPDATA\Temp\opencode\phpver\php\php.exe",
    [string]$WpRoot = "$env:LOCALAPPDATA\Temp\opencode\wpcore\wordpress",
    [string]$PhpFunctionsFile = "$env:LOCALAPPDATA\Temp\opencode\php-functions.txt",
    [string]$WpFunctionsFile = "$env:LOCALAPPDATA\Temp\opencode\wp-functions.txt"
)

$ErrorActionPreference = 'Stop'

# --- curated symbol inventory -------------------------------------------------
# Every entry below is a PHP/WordPress symbol named somewhere in
# docs/language-spec/01..06. WPX-defined names (Result, Decimal, Util, Query,
# model methods, diagnostic codes 2xx, …) are intentionally absent.

$PhpFunctions = @(
    'trim', 'strip_tags', 'strlen', 'mb_strlen', 'mb_substr',
    'mb_strtolower', 'mb_strtoupper', 'filter_var', 'intdiv',
    'max', 'min', 'count', 'floor', 'error_log',
    'is_scalar', 'is_array', 'is_string'
)

$PhpConstants = @('FILTER_VALIDATE_EMAIL')

$PhpTypes = @(
    'RuntimeException', 'TypeError', 'DivisionByZeroError', 'Error',
    'Exception', 'Throwable', 'DateTimeImmutable'
)

$WpFunctions = @(
    'add_action', 'add_filter', 'add_menu_page',
    'current_user_can',
    'esc_attr', 'esc_html', 'esc_url',
    'get_post', 'get_post_meta', 'get_post_type',
    'is_multisite', 'is_wp_error',
    'register_activation_hook', 'register_block_type',
    'register_post_type', 'register_rest_route', 'register_uninstall_hook',
    'sanitize_text_field', 'update_post_meta',
    'wp_die', 'wp_insert_post', 'wp_kses_post', 'wp_verify_nonce',
    # Named only because they are rejected / replaced (D-160); they must still exist to be named.
    'check_admin_referer', 'check_ajax_referer'
)

$WpClasses = @('WP_Error', 'WP_REST_Request', 'wpdb')

# method => source file relative to $WpRoot (declaration must appear there)
$WpMethods = @{
    'WP_Error::get_error_code'          = 'wp-includes/class-wp-error.php'
    'WP_Error::get_error_message'       = 'wp-includes/class-wp-error.php'
    'WP_REST_Request::get_param'        = 'wp-includes/rest-api/class-wp-rest-request.php'
    'WP_REST_Request::get_url_params'   = 'wp-includes/rest-api/class-wp-rest-request.php'
    'WP_REST_Request::get_parameter_order' = 'wp-includes/rest-api/class-wp-rest-request.php'
    'wpdb::prepare'                     = 'wp-includes/class-wpdb.php'
    'wpdb::get_results'                 = 'wp-includes/class-wpdb.php'
    'wpdb::get_row'                     = 'wp-includes/class-wpdb.php'
    'wpdb::get_var'                     = 'wp-includes/class-wpdb.php'
    'wpdb::query'                       = 'wp-includes/class-wpdb.php'
    'wpdb::insert'                      = 'wp-includes/class-wpdb.php'
}

# properties the generated code reads
$WpProperties = @{
    'wpdb::$insert_id' = 'wp-includes/class-wpdb.php'
}

# --- helpers -----------------------------------------------------------------

function Fail($msg) {
    Write-Host "FAIL  $msg" -ForegroundColor Red
    $script:failures++
}

function Pass($msg) {
    Write-Host "ok    $msg" -ForegroundColor DarkGreen
}

$failures = 0
$checks = 0

if (-not (Test-Path $PhpExe)) {
    Write-Error "PHP binary not found: $PhpExe`nPass -PhpExe <path> or install PHP 8.3+."
}
if (-not (Test-Path $WpRoot)) {
    Write-Error "WordPress source not found: $WpRoot`nPass -WpRoot <path to a WordPress checkout>."
}

# --- PHP tables (generated once, cached in the temp files) -------------------

if (-not (Test-Path $PhpFunctionsFile)) {
    Write-Host "Generating $PhpFunctionsFile ..."
    $code = 'echo implode(PHP_EOL, get_defined_functions()["internal"]);'
    & $PhpExe -r $code | Set-Content -Encoding UTF8 $PhpFunctionsFile
}
$phpFuncSet = @{}
Get-Content $PhpFunctionsFile | ForEach-Object { $phpFuncSet[$_.Trim().ToLowerInvariant()] = $true }

$phpTypeJson = & $PhpExe -r @'
$out = [];
foreach (array_merge(get_declared_classes(), get_declared_interfaces()) as $c) { $out[] = $c; }
echo json_encode($out);
'@
$phpTypeSet = @{}
($phpTypeJson | ConvertFrom-Json) | ForEach-Object { $phpTypeSet[$_.ToLowerInvariant()] = $true }

$phpConstantsJson = & $PhpExe -r 'echo json_encode(array_keys(get_defined_constants()));'
$phpConstantSet = @{}
($phpConstantsJson | ConvertFrom-Json) | ForEach-Object { $phpConstantSet[$_.ToLowerInvariant()] = $true }

# --- WordPress function table (generated from source) ------------------------

if (-not (Test-Path $WpFunctionsFile)) {
    Write-Host "Generating $WpFunctionsFile from $WpRoot ..."
    $wpFiles = Get-ChildItem -Path $WpRoot -Recurse -Filter *.php -File |
        Where-Object { $_.FullName -notmatch '\\tests?\\' }
    $found = foreach ($f in $wpFiles) {
        $t = Get-Content $f.FullName -Raw
        [regex]::Matches($t, '(?m)^\s*function\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(') |
            ForEach-Object { $_.Groups[1].Value }
    }
    $found | Sort-Object -Unique | Set-Content -Encoding UTF8 $WpFunctionsFile
}
$wpFuncSet = @{}
Get-Content $WpFunctionsFile | ForEach-Object {
    $n = $_.Trim()
    if ($n) { $wpFuncSet[$n.ToLowerInvariant()] = $true }
}

# --- checks ------------------------------------------------------------------

Write-Host "`nPHP functions:" -ForegroundColor Cyan
foreach ($n in $PhpFunctions) {
    $checks++
    if ($phpFuncSet.ContainsKey($n.ToLowerInvariant())) { Pass "php $n" } else { Fail "php $n (not in PHP's internal function table)" }
}

Write-Host "`nPHP constants:" -ForegroundColor Cyan
foreach ($n in $PhpConstants) {
    $checks++
    if ($phpConstantSet.ContainsKey($n.ToLowerInvariant())) { Pass "php const $n" } else { Fail "php const $n" }
}

Write-Host "`nPHP classes/interfaces:" -ForegroundColor Cyan
foreach ($n in $PhpTypes) {
    $checks++
    if ($phpTypeSet.ContainsKey($n.ToLowerInvariant())) { Pass "php type $n" } else { Fail "php type $n (not declared)" }
}

Write-Host "`nWordPress functions:" -ForegroundColor Cyan
foreach ($n in $WpFunctions) {
    $checks++
    if ($wpFuncSet.ContainsKey($n.ToLowerInvariant())) { Pass "wp $n" } else { Fail "wp $n (no function declaration in WP source)" }
}

Write-Host "`nWordPress classes:" -ForegroundColor Cyan
foreach ($n in $WpClasses) {
    $checks++
    $hit = Get-ChildItem -Path $WpRoot -Recurse -Filter *.php -File |
        Where-Object { (Get-Content $_.FullName -Raw) -match ('(?m)^\s*(abstract\s+|final\s+)?class\s+' + [regex]::Escape($n) + '\b') } |
        Select-Object -First 1
    if ($hit) { Pass "wp class $n ($($hit.Name))" } else { Fail "wp class $n" }
}

Write-Host "`nWordPress methods:" -ForegroundColor Cyan
foreach ($m in $WpMethods.Keys | Sort-Object) {
    $checks++
    $parts = $m -split '::'
    $method = $parts[1]
    $rel = $WpMethods[$m]
    $path = Join-Path $WpRoot $rel
    if (-not (Test-Path $path)) { Fail "$m (source file missing: $rel)"; continue }
    $src = Get-Content $path -Raw
    if ($src -match ('function\s+' + [regex]::Escape($method) + '\s*\(')) { Pass "$m" } else { Fail "$m (no declaration in $rel)" }
}

Write-Host "`nWordPress properties:" -ForegroundColor Cyan
foreach ($p in $WpProperties.Keys | Sort-Object) {
    $checks++
    $prop = ($p -split '::')[1].TrimStart('$')
    $rel = $WpProperties[$p]
    $path = Join-Path $WpRoot $rel
    if (-not (Test-Path $path)) { Fail "$p (source file missing: $rel)"; continue }
    $src = Get-Content $path -Raw
    if ($src -match ('\$' + [regex]::Escape($prop) + '\s*[;=]')) { Pass "$p" } else { Fail "$p (no declaration in $rel)" }
}

# --- summary -----------------------------------------------------------------

Write-Host "`n$checks checks, $failures failure(s)." -ForegroundColor $(if ($failures -eq 0) { 'Green' } else { 'Red' })
if ($failures -gt 0) { exit 1 } else { exit 0 }
