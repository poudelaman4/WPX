# WPX Language Specification — Index

**Version:** 0.1 (in progress)
**Phase:** 3 — Language Specification
**Deliverable:** `WPX Language Specification v0.1`
**Base:** Style C (**Natural**) · **Governing design docs:** `docs/language-design/01`–`06` (all approved)

This directory holds the formal specification. Each file is one Phase 3 milestone; the specification reaches v0.1 only when all six are approved.

| File | Milestone | Status | Scope |
|---|---|---|---|
| [`01-formal-grammar.md`](01-formal-grammar.md) | 3.1 Formal Grammar | ✅ **Approved v0.2** | Tokens, newline rule, `unsafe php` lexer mode, full EBNF, precedence, syntax-error codes E-WPX100–119 (113 retired; 117 deferred, 118 PHP-ism, 119 unterminated native) |
| [`02-semantics.md`](02-semantics.md) | 3.2 Language Semantics | ✅ **Approved v0.1** | Execution model, declarations vs. runtime, evaluation order, scopes/bindings, construct meanings, path parameters, `params`/endpoint pipeline, queries/persistence, lifecycle; D-76…D-89; E-WPX221–229, 237–239 |
| [`03-type-rules.md`](03-type-rules.md) | 3.3 Type Rules | 🔨 **Draft v0.1 — in review** | Assignability, inference, nullability/narrowing, operators/equality, decimal scale, conversions, calls/constructors, records, `match`, queries/models, core methods; formalizes E-WPX230–236; new E-WPX259–262 (formalizes 04) |
| [`04-security-semantics.md`](04-security-semantics.md) | 3.4 Security Semantics | 🔨 **Draft v0.1 — in review** | Check/phase matrix, capability resolution (E-WPX210/strict), CSRF matrix (E-WPX215/266), sanitizer whitelist (E-WPX263), mass assignment (E-WPX212), escaping contexts + `raw()` (E-WPX264/265), admin/block guards; D-104…D-116 |
| [`05-compilation-rules.md`](05-compilation-rules.md) | 3.5 Compilation Rules | 🔨 **Draft v0.1 — in review** | Artifact layout/bootstrap/gates, inline lowering (no query runtime), helpers, `?`/transaction expansion, arithmetic/conversions, endpoint generation + serialization, SQL, persistence/post_meta, templates/blocks, registrations; D-117…D-130 |
| [`06-compatibility.md`](06-compatibility.md) | 3.6 Compatibility Rules | 🔨 **Draft v0.1 — in review** | Supported matrix PHP 8.2–8.5 × WP ≥ 6.4 pair rule (resolves D-04; facts checked Dec 2026), window maintenance, E-WPX267, spec/compiler versioning, backward-compatibility + deprecation, Phase-10 test obligation; D-131…D-137 |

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
| E-WPX267 | 3.6 Compatibility Rules (declared requirement outside supported matrix) |
| E-WPX268+ | free |
