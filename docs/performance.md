# WPX Performance Characteristics

**Status:** Phase 7.6 (static analysis). Query *counts* below are derived
from the generated code (05 §9/§10 shapes); they are not timings.
Benchmarks against well-written native PHP are Phase 7.8 — no timing claim
in this document should be read as benchmark-validated (NFR-02).

## Static query analysis (`wpx analyze`)

`wpx analyze [--project DIR] [--json]` compiles the project (no output
written) and walks the WPIR program, reporting per function-like
declaration the static database callsites it contains, and flagging
**loop-nested evaluations**: database operations inside a `for`/`while`
body or a template `table` body, which execute once per iteration/row
(the N+1 shape).

```text
$ wpx analyze
query analysis: 5 function(s), 6 database callsite(s), 0 loop-nested
  PATCH /students/{id}: 2 callsite(s) (find 1, create 0, save 1, ...)
```

Limitations (stated, not hidden):

- Counts are *static callsites in the declaring function*; user-function
  calls are not inlined. An N+1 hidden behind a helper (`advisor_name(id)`
  called per row) is not detected.
- A paginated endpoint evaluation additionally runs one `COUNT(*)`
  (envelope `total`, generated at the boundary layer) — add 1 per
  paginated evaluation to the fetch count.
- Findings are a report, not diagnostics: the build does not fail on them.

## Queries per generated operation

| WPX operation | Database work in generated code |
|---|---|
| `Model.find(id)` / `find_or_fail` | 1 prepared `SELECT … WHERE pk = %d` |
| `Model.lock(id)` | 1 prepared `SELECT … FOR UPDATE` |
| `instance.save()` | 1 prepared `UPDATE … WHERE pk = %d` (after in-PHP validation) |
| `Model.create(record)` | 1 prepared `INSERT` (after in-PHP validation) |
| `instance.refresh()` | 1 prepared `SELECT` by pk |
| Query fetch (`fetch($q)`) | 1 prepared `SELECT` (where/order/limit bound as params) |
| Query count (`count($q)`) | 1 prepared `SELECT COUNT(*)` (same where, no limit) |
| Paginated endpoint return | fetch + count = 2 |
| `post_meta` find/create/save | WordPress API calls (`get_post` + `get_post_meta` per field; `wp_insert_post` + `update_post_meta` per field) — no direct SQL |

Validation (`validate` constraints) runs in PHP before any SQL and runs
no queries. Transactions are single `START TRANSACTION`/`COMMIT`/
`ROLLBACK` statements around the block's own operations.

## Helper costs

- **`Decimal`** is string-based schoolbook arithmetic (no bcmath/GMP
  dependency): cost grows with operand digit count; fine for money-scale
  values, not a general bigint library. Multiplication **adds operand
  scales** (exact arithmetic), so long `* decimal("1.01")`-style chains
  grow scale/digits per step and degrade quadratically — measured in
  `docs/benchmarks.md`. Generated code binds decimal strings as-is
  (quantization to a field's `decimal(p,s)`, if any, is the database
  column's doing); scale management in long in-memory chains is the
  author's responsibility until a reviewed rounding surface exists.
- **`Query`** descriptor: each chain step clones the descriptor
  (shallow; condition/order lists are small). A stored `Query` value
  re-executes per evaluation — there is no result caching in v0.1
  (05 §9); caching abstractions are 7.7 territory.
- **Hydration**: table models map rows directly; `post_meta` models
  assemble instances via `ReflectionClass::newInstanceWithoutConstructor`
  (one reflection instantiation per row).
- **Result** wrapping is one small object per fallible operation; `?`
  short-circuits via early returns, no exceptions on the happy path.

## WPIR optimization passes (7.7)

The compile pipeline runs two conservative, semantics-preserving passes
between lowering and generation (`wpx-wpir/src/optimize.rs`); the build
summary reports how many transformations were applied
(`optimized: N transformation(s)`):

- **Dead-code elimination** — statements after an unconditional
  `return`/`break`/`continue` in the same statement list are dropped.
- **Constant folding** — literal int arithmetic (`+`, `-`, `*`, checked:
  overflowing expressions are *not* folded, preserving the runtime
  E-WPX236 path), literal int/string/bool comparisons, and literal bool
  logic. Division is never folded (runtime div-by-zero semantics).

Deliberately not done: query-result caching (05 §9 specifies that a
stored `Query` re-executes per evaluation — caching would change spec'd
semantics and needs a reviewed language decision), function inlining
(4.2 deferral, post-v0.1), and compiler-side incremental build caching
(builds remain full and deterministic).

## What is not claimed

- No comparison against hand-written native PHP/JS yet (7.8 benchmarks).
- No query-plan or index-usage analysis beyond the option of declaring
  `index`/`unique` model fields (D-173).
- Frontend (JS) generation does not exist until Phase 8; FR-PERF-05 is
  out of scope here.
