# WPX Compiler Architecture — Index

**Version:** 0.1 (review complete)
**Phase:** 4 — Compiler Architecture & Infrastructure
**Deliverable:** `Compiler Architecture Document` + test harness skeleton
**Base:** Style C (**Natural**) · **Governing docs:** `BLUEPRINT.md`, `PROJECT_REQUIREMENTS.md`, `docs/language-design/03`–`06` (approved), `docs/language-spec/01` (v0.3) + `02` (v0.1 + Appendix B) approved, `03`–`06` (v0.1 drafts, review fixes applied; awaiting approval)

This directory holds the Phase 4 design. Each file is one Phase 4 milestone; the architecture is reviewed and ready for Phase 5 implementation (implementation itself is Phase 5).

| File | Milestone | Status | Scope |
|---|---|---|---|
| [`01-compiler-architecture.md`](01-compiler-architecture.md) | 4.1 Compiler Architecture | ✅ **Reviewed v0.1 — complete** | Rust core (D-02 resolved), pipeline stages, span-carrying AST, module graph determinism, registry inputs, crate layout; D-138…D-142 |
| [`02-wpir.md`](02-wpir.md) | 4.2 Intermediate Representation | ✅ **Reviewed v0.1 — complete** | WPIR node families, lowering/desugaring table, node metadata + dump format, target trait; D-143…D-146 |
| [`03-infrastructure.md`](03-infrastructure.md) | 4.3 Compiler Infrastructure | ✅ **Reviewed v0.1 — complete** | Diagnostic model + bounded recovery, spans/source maps (`wpx-sourcemap/v1`), deterministic build pipeline + caching, CLI contract; D-147…D-151 |
| [`04-testing-infrastructure.md`](04-testing-infrastructure.md) | 4.4 Testing Infrastructure | ✅ **Reviewed v0.1 — complete** | Five test layers, corpus fixture formats, coverage obligations (every code/example/production), harness skeleton, benchmark hooks; D-152…D-155 |

**Rules for this directory**

- Section-ID citations only (no line numbers) — same rule as earlier phases.
- No language-surface changes: this phase designs the compiler for the Phase 3 specification; a spec contradiction found here is recorded in an appendix, not silently resolved.
- Design-level claims are **untested** until Phase 5 implements and Phase 7/10 execute them.
- No new E-WPX codes: compiler infrastructure *renders* the codes allocated in Phase 3; it allocates none.
