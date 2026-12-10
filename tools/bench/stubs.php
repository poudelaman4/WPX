<?php
declare(strict_types=1);

// Minimal WordPress/$wpdb stubs so generated WPX code can run under bare
// PHP CLI for benchmarking. The $wpdb stub is backed by in-memory SQLite;
// prepare() mimics wpdb's %d/%s substitution.

final class WP_Error
{
    public function __construct(
        private string $code = '',
        private string $message = '',
        private mixed $data = null,
    ) {
    }
    public function get_error_code(): string { return $this->code; }
    public function get_error_message(): string { return $this->message; }
    public function get_error_data(): mixed { return $this->data; }
}

final class WP_REST_Request
{
    public function __construct(
        private array $params = [],
        private array $urlParams = [],
    ) {
    }
    public function get_param(string $key): mixed
    {
        return $this->params[$key] ?? null;
    }
    public function get_url_params(): array
    {
        return $this->urlParams;
    }
    public function get_header(string $key): ?string
    {
        return null;
    }
}

if (!defined('ARRAY_A')) {
    define('ARRAY_A', 'ARRAY_A');
    define('OBJECT', 'OBJECT');
}

function current_user_can(string $capability): bool { return true; }
function wp_verify_nonce(string $nonce, mixed $action): bool { return true; }
function esc_html(string $s): string { return htmlspecialchars($s, ENT_QUOTES, 'UTF-8'); }
function esc_attr(string $s): string { return htmlspecialchars($s, ENT_QUOTES, 'UTF-8'); }
function esc_url(string $s): string { return htmlspecialchars(trim($s), ENT_QUOTES, 'UTF-8'); }
function sanitize_text_field(string $s): string { return trim(strip_tags($s)); }

final class BenchWpdb
{
    public string $prefix = '';

    public function __construct(private PDO $pdo)
    {
    }

    public function __get(string $name): mixed
    {
        if ($name === 'insert_id') {
            return (int) $this->pdo->lastInsertId();
        }
        return null;
    }

    public function prepare(string $sql, mixed ...$args): string
    {
        $flat = [];
        foreach ($args as $a) {
            if (is_array($a)) {
                foreach ($a as $v) {
                    $flat[] = $v;
                }
            } else {
                $flat[] = $a;
            }
        }
        $i = 0;
        $out = '';
        $len = strlen($sql);
        for ($p = 0; $p < $len; $p++) {
            $ch = $sql[$p];
            if ($ch === '%' && $p + 1 < $len) {
                $next = $sql[$p + 1];
                if ($next === '%') {
                    $out .= '%';
                    $p++;
                    continue;
                }
                if ($next === 'd' || $next === 's') {
                    $v = $flat[$i++] ?? null;
                    $out .= $next === 'd'
                        ? (string) (int) $v
                        : "'" . str_replace("'", "''", (string) $v) . "'";
                    $p++;
                    continue;
                }
            }
            $out .= $ch;
        }
        return $out;
    }

    public function get_results(string $sql): array
    {
        $stmt = $this->pdo->query($sql);
        if ($stmt === false) {
            return [];
        }
        return $stmt->fetchAll(PDO::FETCH_ASSOC);
    }

    public function get_row(string $sql): ?array
    {
        $stmt = $this->pdo->query($sql);
        if ($stmt === false) {
            return null;
        }
        $row = $stmt->fetch(PDO::FETCH_ASSOC);
        return $row === false ? null : $row;
    }

    public function get_var(string $sql): mixed
    {
        $stmt = $this->pdo->query($sql);
        if ($stmt === false) {
            return null;
        }
        $v = $stmt->fetchColumn();
        return $v === false ? null : $v;
    }

    public function query(string $sql): int|false
    {
        return $this->pdo->exec($sql);
    }
}

function bench_load_generated(): void
{
    static $loaded = false;
    if ($loaded) {
        return;
    }
    $loaded = true;
    $base = __DIR__ . '/app/dist/bench-app';
    require_once $base . '/wpx/vendor/Result.php';
    require_once $base . '/wpx/vendor/Decimal.php';
    require_once $base . '/wpx/vendor/Util.php';
    require_once $base . '/wpx/vendor/Query.php';
    require_once $base . '/src/BenchApp/plugin.php';
}

function bench_setup_sqlite(): PDO
{
    $pdo = new PDO('sqlite::memory:');
    $pdo->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_EXCEPTION);
    $pdo->exec('CREATE TABLE items (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, qty INTEGER NOT NULL, price TEXT NOT NULL, active INTEGER NOT NULL DEFAULT 1)');
    $stmt = $pdo->prepare('INSERT INTO items (name, qty, price, active) VALUES (?, ?, ?, ?)');
    for ($i = 0; $i < 200; $i++) {
        $stmt->execute(['item-' . $i, $i % 50, '9.99', $i % 3 === 0 ? 0 : 1]);
    }
    return $pdo;
}

/** Run $fn $rounds times (after one warmup), return [median_seconds, ops_per_sec]. */
function bench_median(callable $fn, int $iterations, int $rounds = 5): array
{
    $fn(); // warmup
    $times = [];
    for ($r = 0; $r < $rounds; $r++) {
        $t0 = hrtime(true);
        for ($i = 0; $i < $iterations; $i++) {
            $fn();
        }
        $times[] = (hrtime(true) - $t0) / 1e9;
    }
    sort($times);
    $median = $times[intdiv(count($times), 2)];
    return [$median, $iterations / max($median, 1e-9)];
}

function bench_report(string $name, float $medianSec, float $ops, int $iterations): void
{
    printf("  %-52s %8.4fs total  %10.0f ops/s (%d iters/round)\n", $name, $medianSec, $ops, $iterations);
}
