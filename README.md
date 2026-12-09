# WPX

**A modern development language and toolchain for WordPress.**

WPX lets developers write less repetitive code, build more securely, and retain full access to the existing WordPress, PHP, JavaScript, and React ecosystems. It compiles to native PHP and JavaScript/TypeScript — no expensive runtime required.

## Project Documents

| Document | Description |
|----------|-------------|
| [PROJECT_REQUIREMENTS.md](PROJECT_REQUIREMENTS.md) | Full project requirements: vision, architecture, functional/non-functional requirements, and open decisions |
| [BLUEPRINT.md](BLUEPRINT.md) | **Product Blueprint** — the Phase 1 deliverable: users, problems, differentiators, boundaries, v0.1 scope |
| [ROADMAP.md](ROADMAP.md) | Master development roadmap — 10 phases, each with minor milestones and completion criteria |
| [PROGRESS.md](PROGRESS.md) | Live progress tracker — status of every milestone, pending decisions, and exit criteria |

## Status

- ✅ Vision and product design defined
- 📝 Requirements document drafted (v0.1)
- ✅ **Phase 2 — Language Design complete**
  - 2.1 Philosophy **v0.3 approved** (D-1 ✓)
  - 2.2 Exploration final (v0.6) — **Style C (Natural) selected** (D-2 ✓)
  - 2.3 Type System **v0.3 approved** (D-14…D-33)
  - 2.4 Module & Package System **v0.3 approved** (D-34…D-48)
  - 2.5 Native Interoperability **v0.2 approved** (D-49…D-61)
- 🔨 **Current: Phase 3 — Language Specification**
  - 3.1 Formal Grammar — **v0.3 approved** (D-62…D-75; E-WPX100–119 with 113 retired; `unsafe php` lexer; full EBNF; path placeholders; v0.3 block `permission` production)
  - 3.2 Language Semantics — **v0.1 approved** + Appendix B errata (D-76…D-89; E-WPX221–229, 237–239; pipeline, path params, queries)
  - 3.3 Type Rules — **v0.1 in review, fixes applied** (D-90…D-103, D-156/D-157; E-WPX230–236 formalized, 259–262 new)
  - 3.4 Security Semantics — **v0.1 in review, fixes applied** (D-104…D-116, D-158–D-160; E-WPX263–266; block permission, non-dying CSRF)
  - 3.5 Compilation Rules — **v0.1 in review, fixes applied** (D-117…D-130, D-161–D-168; four helpers incl. `Query`; status map; WP action mapping)
  - 3.6 Compatibility Rules — **v0.1 in review, fixes applied** (D-131…D-137, D-169/D-170; **PHP 8.3–8.5 × WP ≥ 6.5** — resolves D-04; symbol check 65/65)
- 🔨 **Current: Phase 4 — Compiler Architecture & Infrastructure**
  - 4.1 Compiler Architecture — **v0.1 drafted, in review** (D-138…D-142; Rust core resolves D-02)
  - 4.2 WPIR — **v0.1 drafted, in review** (D-143…D-146; `Query` runtime descriptor noted)
  - 4.3 Compiler Infrastructure — **v0.1 drafted, in review** (D-147…D-151)
  - 4.4 Testing Infrastructure — **v0.1 drafted, in review** (D-152…D-155)
- ⏳ Phase 3 (3.3–3.6) and Phase 4 documents drafted, review fixes applied — owner approval pending; then Phase 5 (Core Compiler Implementation)

## Key Principles

1. **Faster development and execution**
2. **Secure-by-default development**
3. **Flexibility for beginner and advanced developers**
4. **Zero unnecessary runtime overhead**
