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
| `04-security-semantics.md` | 3.4 Security Semantics | ⬜ Not started | Escape contexts, `unsafe php` boundaries/warnings, compile-time vs. runtime checks |
| `05-compilation-rules.md` | 3.5 Compilation Rules | ⬜ Not started | WPX→PHP mapping for every construct; generated-code behavior |
| `06-compatibility.md` | 3.6 Compatibility Rules | ⬜ Not started | Supported PHP/WordPress versions; backward compatibility (resolves D-04) |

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
| E-WPX263+ | free |
