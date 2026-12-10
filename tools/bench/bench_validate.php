<?php
declare(strict_types=1);

// Write-path security pipeline: WPX-generated POST /items handler
// (sanitize -> validate -> create) vs a hand-written native equivalent
// doing the same sanitize/validate/insert steps, vs insert-only.

require_once __DIR__ . '/stubs.php';
bench_load_generated();

$pdo = bench_setup_sqlite();
$wpdb = new BenchWpdb($pdo);
$GLOBALS['wpdb'] = $wpdb;

$makeRequest = static fn(): WP_REST_Request => new WP_REST_Request([
    'name' => "  <b>Widget</b>  ",
    'qty' => '3',
]);

$wpx = static function () use ($makeRequest): mixed {
    return \BenchApp\__wpx_ep_post_2($makeRequest());
};

$native = static function () use ($makeRequest, $wpdb): mixed {
    $request = $makeRequest();
    $raw = [];
    $v = $request->get_param('name');
    $raw['name'] = is_scalar($v) ? (string) $v : '';
    $raw['name'] = trim($raw['name']);
    $raw['name'] = strip_tags($raw['name']);
    $qtyRaw = $request->get_param('qty');
    $qty = $qtyRaw === null ? 0 : (filter_var($qtyRaw, FILTER_VALIDATE_INT) === false ? null : (int) $qtyRaw);
    if ($qty === null) {
        return new WP_Error('invalid_param', 'Invalid parameter.', ['status' => 400]);
    }
    $errors = [];
    if ($raw['name'] === '') {
        $errors['name'][] = 'name is required.';
    }
    $len = mb_strlen($raw['name']);
    if ($len < 2 || $len > 100) {
        $errors['name'][] = 'name must be between 2 and 100 characters.';
    }
    if ($errors) {
        return new WP_Error('validation_failed', 'Validation failed.', ['status' => 400, 'fields' => $errors]);
    }
    $ok = $wpdb->query($wpdb->prepare(
        "INSERT INTO {$wpdb->prefix}items (name, qty, price, active) VALUES (%s, %d, %s, %d)",
        $raw['name'], $qty, '9.99', 1
    ));
    return $ok !== false;
};

$insertOnly = static function () use ($wpdb): mixed {
    return $wpdb->query($wpdb->prepare(
        "INSERT INTO {$wpdb->prefix}items (name, qty, price, active) VALUES (%s, %d, %s, %d)",
        'Widget', 3, '9.99', 1
    ));
};

$wpxResult = $wpx();
$nativeResult = $native();
echo "bench_validate: POST /items (sanitize+validate+create)\n";
printf("  result check: wpx ok=%s native ok=%s\n", $wpxResult instanceof WP_Error ? 'error' : 'row', $nativeResult ? 'true' : 'false');

$iters = 500;
[$tw, $ow] = bench_median($wpx, $iters);
[$tn, $on] = bench_median($native, $iters);
[$ti, $oi] = bench_median($insertOnly, $iters);
bench_report('WPX generated (sanitize+validate+create)', $tw, $ow, $iters);
bench_report('native equivalent pipeline', $tn, $on, $iters);
bench_report('insert only (no pipeline)', $ti, $oi, $iters);
printf("  ratio: WPX is %.2fx native equivalent; pipeline overhead vs insert-only %.2fx\n", $tw / $tn, $tn / $ti);
