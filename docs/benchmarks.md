# WPX Benchmarks (Phase 7.8)

Microbenchmarks of generated WPX PHP against hand-written native
equivalents, per NFR-02 ("benchmark-validated"). These are *micro*
measurements under PHP CLI with stubbed WordPress APIs (SQLite-backed
`$wpdb`) — they price the generated code's own overhead, not WordPress
or MySQL. Real-WordPress execution is Phase 10 (L3).

**Environment:** PHP 8.5.12 (cli, NTS, OPcache present but CLI opcache
off by default), Linux x86_64. No bcmath/gmp extensions installed.
**Method:** each benchmark warms up once, then 5 rounds of N iterations;
the median round is reported. Re-run with `tools/bench/run_all.sh`
(rebuilds the bench app, then runs all three suites). Numbers below are
the median of two consecutive full runs (ratios stable to ~±10%).

## Results

| Benchmark | WPX generated | Native equivalent | Ratio (WPX/native) |
|---|---|---|---|
| Decimal chain (×20 add+mul) | ~6,000 ops/s | int-cents ≥2,000,000 ops/s | ~300–500× slower |
| Query fetch (prepared) | ~11,500 ops/s | PDO prepared ~19,200 ops/s | **1.65–1.67×** |
| Write pipeline (sanitize+validate+create) | ~58–61k ops/s | native equivalent ~83–85k ops/s | **1.37–1.46×** |

Security-cost lines:

- **Bound parameters are essentially free:** prepared vs interpolated
  (insecure) native queries differ by **1.02×**. `prepare()` is not a
  measurable tax at this scale.
- **The whole sanitize+validate pipeline** costs **1.13–1.14×** over a
  bare insert. The security boundary is cheap; most of the remaining
  WPX/native delta is descriptor/hydration/Result plumbing.

## Decimal finding (important)

WPX `Decimal` is exact string arithmetic: multiplication adds operand
scales. A loop multiplying by `1.01` a hundred times therefore grows the
scale (and digit-string length) every iteration — measured blowup:
~200-digit intermediate values and quadratic-ish degradation
(166 ops/s and falling at 300 iterations of a 100-step ×1.01 chain,
first bench run). Result values stay *correct* (485.714… vs native
485.74 with per-step cent rounding), but long in-memory
multiplication chains are a real performance hazard the language
currently exposes silently. Mitigations available to authors today:
multiply by scale-0 factors, or round at the boundary. (Generated code
binds decimal strings as-is; any quantization to a field's
`decimal(p,s)` is the database column's doing, not guaranteed by
generation.) A
scale-management surface (e.g. rounding intrinsic) would be a reviewed
language change, not a benchmark fix — recorded here, not papered over.

The headline decimal ratio (~300–500× vs int-cents) is expected: the
comparator is a handful of machine-int ops, WPX does schoolbook string
arithmetic with no bcmath dependency (by design, dependency-free
helpers). On hosts with bcmath, a hand-written dev *could* be faster
still; WPX chooses portability (NFR-04) over that dependency.

## What was measured, precisely

- `bench_decimal.php`: generated `price_chain` (20× add 1.25, mul 2)
  vs int-cents loop. Outputs match exactly (`107479037.50`).
- `bench_query.php`: generated `GET /items` handler (Query descriptor,
  `where`/`order`/`limit`, prepare, fetch, hydrate, serialize) vs
  hand-written PDO prepared equivalent; interpolated variant is an
  explicitly insecure baseline. Row counts match (10).
- `bench_validate.php`: generated `POST /items` (params binding,
  sanitize, collect-all validate, insert) vs hand-written equivalent
  performing identical steps; insert-only isolates pipeline overhead.

## Phase 10.4 — system-level (real WordPress)

Executed on the disposable WP 6.5 site (PHP 8.5.12, built-in server,
authenticated requests, 200 requests/endpoint, median):

| Path | WPX generated | Native equivalent | Ratio |
|---|---|---|---|
| `GET /students` over HTTP | 25.8 ms | 25.5 ms | **1.01×** |
| Block render via `render_block` | ~29k ops/s | ~34k ops/s | **1.15×** |

Payloads byte-identical in shape and content check. At system level
the generated-code overhead disappears into WordPress bootstrap +
HTTP cost. Build time for the reference project: ~20 ms (`wpx build`,
debug binary, median of 5).

Caveats: HTTP numbers are PHP built-in server (single-threaded), not
nginx/FPM; both sides shared the server, so the *ratio* is the
meaningful figure. The native comparators were throwaway mu-plugins
on the disposable site (removed afterwards).

## Not covered

- JavaScript comparison (no JS generation until Phase 8).
- Real WordPress/MySQL (Phase 10 L3); SQLite stub results price PHP-side
  overhead only.
- Long multiplication chains (see Decimal finding) and query-plan/index
  effects (no database server in the loop).
