# WPX Validation Evidence (Phase 10)

Executed-cell evidence only, per 4.4: a cell counts as validated only
for the exact (PHP × WordPress) pair actually run. The full matrix is
Phase 10.2's target; this log records what has actually executed.

## 10.1 Real-World Projects — student-manager on WP 7.2 / PHP 8.5

**Cell:** WordPress 7.2 (LocalWP site `wpx-tests.local`), PHP 8.5.13
(FPM) / 8.5.12 (CLI), MySQL 8.4 (Local bundled), package installed from
the `wpx package` zip.

Executed and verified:

- Zip install + activation: `wp_sm_students` created by activation
  `dbDelta` (incl. the 191-char prefix indexes and unique key).
- REST lifecycle via `rest_do_request` as admin: empty paginated list
  envelope `{items:[],page:1,per_page:20,total:0}`; POST create with
  sanitize (`<b>Ada</b>` → `Ada Lovelace`, email lowercased) and
  defaults/auto filled; list projection; `find_or_fail` detail;
  PATCH status persisted; DELETE returns its record (by design);
  unknown id → 404 `not_found`.
- HTTP layer: unauthenticated `GET /wp-json/student-manager/v1/students`
  → `401 rest_forbidden` (permission callbacks enforced over HTTP).
- Block: `student-manager/student-card` registered from generated
  `block.json`; `render_block` escapes heading HTML and neutralizes
  `javascript:` URLs; `enabled: false` renders empty.
- Admin page callback renders live rows through the `student_badge`
  component.

**Bugs found by execution (fixed same-day, re-verified):**

1. Select-projection rows bypassed hydration casts — `id` serialized
   as `"1"` (string) in lists vs `1` (int) in detail views. Fixed:
   generated `fetch()` now applies the same per-field casts on the
   select path.
2. Nullable writes bound via `%d`/`%s` placeholders: wpdb converts
   `null` to `0`/`''`, so omitted nullable fields were stored as `0`
   — colliding on the unique `legacy_ref` key. Fixed: generated
   create omits null-valued nullable columns (DB default NULL) and
   save assigns explicit `NULL`.
3. Nullable hydration cast `(int)($v) ?? null` never yields null
   (`(int)null === 0` in PHP), corrupting NULL reads (and string
   nullables read as `""`). Fixed: ternary null check in `cast_code`.

Fixed in the same pass (post-10.1): variable-null predicate
comparisons now emit a runtime ternary (`IS NULL` vs placeholder with
branch-matched params — the first attempt shifted later bindings and
was caught by the live LIMIT check; the params-expression form is the
verified fix).

## 10.2 Compatibility matrix

Executed cells:

| Cell | Evidence |
|---|---|
| PHP 8.5.13 (FPM) × WP 7.2 | 10.1 full lifecycle (install/activate/REST/block/admin) |
| PHP 8.5.12 (CLI) × WP 7.2 | wp-cli eval smoke paths (same lifecycle) |
| PHP 8.5.12 (CLI) × WP 6.5 | WP 6.5 installed fresh beside 7.2; zip install + activation + REST create/list/detail + block render all pass identically |
| PHP 8.5.12 (built-in server) × WP 6.5 | 10.4 HTTP bench: WPX vs native endpoint median ratio 1.01× (payloads identical); block render ratio 1.15× vs native block |
| PHP 8.2.29 (lint only) | All generated PHP files lint clean under 8.2 — generated syntax needs nothing 8.3-specific; the 8.3 floor is *policy* (E-WPX267), enforced: `requires: php ">=8.2"` fails `wpx check` with E-WPX267 (verified after fixing a fast-path regression where check skipped header-matrix diags) |
| PHP 8.5 (CLI) × WP 6.6 / 6.7 / 6.8 / 7.0 / 7.1 | Fresh installs of each version beside the others (same Local MySQL, separate databases); student-manager zip installs, activates, and passes the identical REST lifecycle smoke on every version |
| PHP 8.3.31 / 8.4.23 (static CLI, bench-level) | Generated code executes correctly under both (decimal/query/validate benches, ratios consistent with 8.5); full-WP runtime not run — static builds lack the `mysqli` extension WordPress requires |

Remaining unexecuted (documented, **not** claimed): PHP 8.3/8.4 ×
full WordPress HTTP runtime (no `mysqli`-capable 8.3/8.4 binary
available in this environment), and FPM-level HTTP cells per WP
version beyond 7.2. The supported matrix remains PHP 8.3–8.5 ×
WP ≥ 6.5 per the 3.6 pair rule.

Regression found during 10.2: the 9.1 `check` fast path omitted
header-matrix/manifest diagnostics, so E-WPX267/E-WPX244 were not
enforced by `wpx check`/`wpx analyze`. Fixed in both paths (with the
floor test above as the regression proof).
