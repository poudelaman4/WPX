# Contributing to WPX

Thanks for your interest. The short version: build, test, keep the
corpus honest.

## Setup

```sh
cd compiler
cargo build            # debug binary + libraries
cargo test --workspace # 270+ tests: unit + corpus L1/L2 + CLI/LSP integration
```

Requirements: Rust (stable), PHP 8.3+ (for lint gates and benchmarks),
Node 20+ (JS checks), and — for L3 execution — a local WordPress
install (see `docs/validation.md` for the cells already executed).

## Working on the compiler

- Follow the existing crate split: `wpx-ast` → `wpx-lexer`/`wpx-parser`
  → `wpx-resolve` → `wpx-check` → `wpx-wpir` (+`optimize`) →
  `wpx-gen-php`/`wpx-gen-js` → `wpx-driver` (CLI, LSP, packaging).
- New language surface goes through the addendum process first
  (`docs/language-spec/08-phase8-addendum.md` is the pattern):
  a decision entry, then implementation, then corpus fixtures.
- Corpus: add/adjust fixtures under `compiler/tests/corpus/`, bless
  with `WPX_BLESS=1 cargo test -p wpx-driver --test corpus` and
  **review the golden diffs** before committing. Never bless blindly.
- Generated-code changes must keep `php -l` clean; run
  `tools/bench/run_all.sh` and `wpx test` on the example after
  codegen changes.

## Commits

One milestone (or one coherent fix) per commit, imperative mood,
trailers with test counts — see `git log` for the house style,
e.g. `Phase 5.7 Compiler Testing - corpus harness and coverage audit, 184 tests green`.

## Reporting bugs

Use the issue templates. Include the `.wpx` snippet, the command you
ran, and full diagnostic output. Security issues: see `SECURITY.md`.
