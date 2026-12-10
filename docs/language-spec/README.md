# WPX Language Specification — Index

**Version:** 0.1 (reached — all six milestones approved)
**Phase:** 3 — Language Specification
**Deliverable:** `WPX Language Specification v0.1`
**Base:** Style C (**Natural**) · **Governing design docs:** `docs/language-design/01`–`06` (all approved)

This directory holds the formal specification. Each file is one Phase 3 milestone; the specification reached v0.1 when all six were approved (3.3–3.6 approved by owner, Dec 2026).

| File | Milestone | Status | Scope |
|---|---|---|---|
| [`01-formal-grammar.md`](01-formal-grammar.md) | 3.1 Formal Grammar | ✅ **Approved v0.3** | Tokens, newline rule, `unsafe php` lexer mode, full EBNF, precedence, syntax-error codes E-WPX100–119 (113 retired; 117 deferred, 118 PHP-ism, 119 unterminated native); v0.3 adds the reviewed block `permission` production (D-158) |
| [`02-semantics.md`](02-semantics.md) | 3.2 Language Semantics | ✅ **Approved v0.1** (+ Appendix B errata) | Execution model, declarations vs. runtime, evaluation order, scopes/bindings, construct meanings, path parameters, `params`/endpoint pipeline, queries/persistence, lifecycle; D-76…D-89; E-WPX221–229, 237–239; Appendix B records the Phase 3 review refinements |
| [`03-type-rules.md`](03-type-rules.md) | 3.3 Type Rules | ✅ **Approved v0.1** (fixes D-156/D-157 applied)** | Assignability, inference, nullability/narrowing, operators/equality, decimal scale, conversions, calls/constructors, records, `match`, queries/models, core methods, `EndpointOut`; formalizes E-WPX230–236; new E-WPX259–262 |
| [`04-security-semantics.md`](04-security-semantics.md) | 3.4 Security Semantics | ✅ **Approved v0.1** (fixes D-158–D-160 applied)** | Check/phase matrix, capability resolution (E-WPX210/strict), CSRF matrix (E-WPX215/266; non-dying), sanitizer whitelist (E-WPX263), mass assignment (E-WPX212), escaping contexts + `raw()` (E-WPX264/265), block permission, IDOR boundary; D-104…D-116 |
| [`05-compilation-rules.md`](05-compilation-rules.md) | 3.5 Compilation Rules | ✅ **Approved v0.1** (fixes D-161–D-168 applied)** | Artifact layout/bootstrap/gates, four helpers (`Result`/`Decimal`/`Util`/`Query`), `?`/transaction expansion, arithmetic/conversions, endpoint generation + status mapping, `Query` descriptor/SQL, persistence/post_meta, templates/blocks, registrations; D-117…D-130 |
| [`06-compatibility.md`](06-compatibility.md) | 3.6 Compatibility Rules | ✅ **Approved v0.1** (fixes D-169/D-170 applied)** | Supported matrix PHP 8.3–8.5 × WP ≥ 6.5 pair rule (resolves D-04; facts checked Dec 2026), window maintenance, E-WPX267 error/warning split, spec/compiler versioning, backward-compatibility + deprecation, multisite refusal, Phase-10 test obligation; D-131…D-137 |
| [`07-phase6-addendum.md`](07-phase6-addendum.md) | Phase 6 Addendum | ✅ **Approved** (Dec 2026) | Adds the Phase 6 surface the approved docs deferred but never defined: hook/filter `priority:` (D-171), `taxonomy "slug" { … }` (D-172), model field `index`/`unique` (D-173), and E-WPX269/E-WPX270 (D-174). Additive only. |
| [`08-phase8-addendum.md`](08-phase8-addendum.md) | Phase 8 Addendum | ✅ **Approved** (Dec 2026) | Defines the 8.1 frontend slice: block `edit(attributes)` production (D-176), plain-ESM `createElement` JS emission to `assets/blocks/<name>.js` (D-177/D-178), and PHP `editor_script` registration (D-179). No new error codes. |

**Rules for this directory**

- Section-ID citations only (no line numbers) — same rule as Phase 2.
- No new language surface: the specification formalizes approved design docs; a change in surface syntax requires a reviewed decision in the owning design doc first.
- Every error code is single-meaning and allocated in exactly one milestone.
- Design-level claims are marked **untested** until the Phase 5 compiler / Phase 7 benchmarks exercise them.

**Code ranges (allocated so far)**

| Range | Owner |
|---|---|
| E-WPX100–119 | 3.1 Formal Grammar (syntax/lexing) |
| E-WPX120–199 | reserved for later Phase 3 milestones |
| E-WPX201, 210–220 | 2.2/2.3 design (syntax semantics) |
| E-WPX221–229 | 3.2 Language Semantics (bindings, params, path params, loop control, returns, header, models, paginate, templates) |
| E-WPX230–236 | 2.3 Type System |
| E-WPX237–239 | 3.2 Language Semantics (module initializers, query/persistence use, `validate`/`sanitize` declarations) |
| E-WPX240–251 | 2.4 Packages & Modules |
| E-WPX252–258 | 2.5 Native Interop |
| E-WPX259–262 | 3.3 Type Rules (invalid type form; argument count/order; invalid literal conversion; duplicate record key) |
| E-WPX263–266 | 3.4 Security Semantics (unknown sanitizer; `raw()` warning; unsupported output context; invalid security declaration) |
| E-WPX267 | 3.6 Compatibility Rules (declared requirement below technical minimum = error; above tested ceiling / below moved window = warning) |
| E-WPX268 | 3.5 Compilation Rules (`post_meta` model queried or locked) |
| E-WPX269–270 | Phase 6 Addendum (D-174): taxonomy / index validation |
| E-WPX271–272 | Phase 8 Addendum §11 (D-191/D-192): IDOR / unknown-element warnings |
| E-WPX271+ | free |
