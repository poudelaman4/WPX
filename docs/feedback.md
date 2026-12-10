# Developer Feedback Log (Phase 10.5)

Method: a fresh-eyes dogfood run — scaffold a new plugin shape
(recipe-box: model + paginated/validated endpoints + component +
block with inspector toggle) using only the guide and CLI, install on
the WP 6.5 test site, and exercise it. Everything below was
encountered while doing real work, not invented.

## What worked without friction

- `wpx new` → `wpx build` → `wpx package` → install → activate:
  zero manual steps; scaffold compiles as-is.
- Component invocation in templates, `validate`/`validated()` flow,
  paginated envelope, and the generated TS client all behaved as
  documented on first use.
- `wpx test` gate and `wpx analyze` output matched reality.

## Friction findings

| # | Finding | Severity | Disposition |
|---|---|---|---|
| F1 | Bare `fn_call(x)` inside a template is an *element*, not a call (D-74): a mis-typed function name silently renders as an unknown HTML tag instead of erroring. Underscore-bearing element names that aren't components are almost certainly this mistake. | Medium | **Fixed post-1.0:** E-WPX272 warning in the checker (D-192), guide documented. |
| F2 | Block attribute defaults accept only scalar literals: `items: list<string> = []` fails to parse with a generic "expected literal". | Low | Documented in guide §3; parser hint improvement candidate. |
| F3 | `Decimal` multiplication adds scales: long `* decimal("1.01")` chains grow digit strings quadratically (measured in 7.8). No rounding surface exists yet. | Medium (perf) | **Fixed post-1.0:** `round(decimal, places)` intrinsic (D-193) quantizing at carried scale, PHP + JS. |
| F4 | `wpx analyze` counts a paginated fetch as 1 callsite; the boundary `COUNT(*)` is extra and only footnoted in docs. | Low | Documented in `docs/performance.md`; analyzer note is a cheap follow-up. |
| F5 | LSP completion doesn't resolve instance-variable members (`s.` after a typed local yields defaults, not fields/methods). | Low | **Fixed post-1.0:** completion consults the retained checker type map (instance fields + model methods at the dot). |
| F6 | Unused component props/params pass silently (no unused-parameter warning). | Low | Noted; consistent with current fn-param behavior. |
| F7 | `wpx test` reads like a unit-test runner; it is a compile+lint gate. | Low | Guide §5 already states this plainly; kept. |

## Previously documented limitations (rolled up)

- Query-result caching absent (05 §9 re-execution semantics) and
  WPIR inlining (4.2 deferral) — 7.7.
- IDOR/per-object authorization analysis needs a new diagnostic
  decision — 7.5.
- Variable-null predicate comparisons bind via placeholders (literal
  null is correct) — 10.3 audit.
- Vendor namespace rewriting (Strauss) deferred — 10.3 audit.
- JS source maps deferred; PHP maps are decl-granularity — 9.5.
- Unexecuted compatibility cells (PHP 8.3/8.4, WP 6.6–7.1) — 10.2.

## Reporting feedback

Open an issue on the project tracker with: the `.wpx` snippet, the
command you ran, and the full diagnostic output. For security
reports, include the generated PHP you expected versus what was
emitted. Findings that need new diagnostics/language surface are
recorded here first, then settled through the addendum process
(`docs/language-spec/08-phase8-addendum.md` pattern).


## Post-1.0 verification round (compatibility + fixes)

Executed after v1.0.0 tagging: WP 6.6/6.7/6.8/7.0/7.1 cells (full
lifecycle, all pass), PHP 8.3/8.4 bench-level execution, vendor
PSR-4 rewriting against a real `psr/log` install, JS source maps,
the E-WPX271/E-WPX272 warnings, `round()` intrinsic, variable-null
predicates, and LSP instance completion. Evidence:
`docs/validation.md`; security disposition: `docs/security-audit.md`.
