<?php
declare(strict_types=1);

// Decimal arithmetic: WPX-generated price_chain (string-based Decimal
// helper) vs the standard dependency-free native approach (int cents).
// No bcmath/gmp on this system (verified); a native dev on shared hosting
// would typically use int minor units exactly like the comparator below.

require_once __DIR__ . '/stubs.php';
bench_load_generated();

$native = static function (): string {
    $total = 10000; // 100.00 in cents
    for ($i = 0; $i < 20; $i++) {
        $total += 125; // + 1.25
        $total *= 2;   // * 2 (scale-stable; see benchmarks.md for the x1.01 case)
    }
    return intdiv($total, 100) . '.' . str_pad((string) ($total % 100), 2, '0', STR_PAD_LEFT);
};

$wpx = static fn(): string => \BenchApp\price_chain('100.00');

echo "bench_decimal: 20 add+mul chain iterations per call\n";
printf("  result check: wpx=%s native=%s\n", $wpx(), $native());

$iters = 300;
[$tw, $ow] = bench_median($wpx, $iters);
[$tn, $on] = bench_median($native, $iters);
bench_report('WPX Decimal (string schoolbook)', $tw, $ow, $iters);
bench_report('native int-cents', $tn, $on, $iters);
printf("  ratio: WPX is %.2fx the time of native int-cents\n", $tw / $tn);
