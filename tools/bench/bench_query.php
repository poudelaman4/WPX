<?php
declare(strict_types=1);

// Query fetch: WPX-generated GET /items handler (Query descriptor +
// $wpdb->prepare) vs hand-written native equivalents over the same
// SQLite-backed stub. The interpolated variant is the INSECURE baseline
// (values spliced into SQL text) included only to price prepare().

require_once __DIR__ . '/stubs.php';
bench_load_generated();

$pdo = bench_setup_sqlite();
$GLOBALS['wpdb'] = new BenchWpdb($pdo);

$wpx = static function (): mixed {
    return \BenchApp\__wpx_ep_get_1(new WP_REST_Request(['min_qty' => 5]));
};

$nativeSecure = static function () use ($pdo): array {
    $stmt = $pdo->prepare('SELECT id, name, qty, price, active FROM items WHERE qty > :q AND active = 1 ORDER BY qty DESC, id ASC LIMIT 10');
    $stmt->bindValue(':q', 5, PDO::PARAM_INT);
    $stmt->execute();
    return $stmt->fetchAll(PDO::FETCH_ASSOC);
};

$nativeInsecure = static function (): array {
    global $wpdb;
    $minQty = 5;
    // INSECURE BASELINE (not a recommendation): value interpolated into SQL.
    $sql = "SELECT id, name, qty, price, active FROM {$wpdb->prefix}items WHERE qty > {$minQty} AND active = 1 ORDER BY qty DESC, id ASC LIMIT 10";
    return $wpdb->get_results($sql);
};

$wpxResult = $wpx();
$secureResult = $nativeSecure();
echo "bench_query: GET /items (where qty>5, active, order qty desc, limit 10)\n";
printf("  result check: wpx rows=%d native rows=%d\n", count($wpxResult), count($secureResult));

$iters = 500;
[$tw, $ow] = bench_median($wpx, $iters);
[$ts, $os] = bench_median($nativeSecure, $iters);
[$ti, $oi] = bench_median($nativeInsecure, $iters);
bench_report('WPX generated (Query + prepare)', $tw, $ow, $iters);
bench_report('native PDO prepared', $ts, $os, $iters);
bench_report('native interpolated (INSECURE baseline)', $ti, $oi, $iters);
printf("  ratio: WPX is %.2fx native prepared; prepare overhead vs insecure %.2fx\n", $tw / $ts, $ts / $ti);
