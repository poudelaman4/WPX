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
  - 3.1 Formal Grammar — **v0.2 approved** (D-62…D-75; E-WPX100–119 with 113 retired; `unsafe php` lexer; full EBNF; path placeholders; keyword/record/attribute names)
  - 3.2 Language Semantics — **v0.1 approved** (D-76…D-89; E-WPX221–229, 237–239; pipeline, path params, queries)
  - 3.3 Type Rules — **v0.1 drafted, in review** (D-90…D-103; E-WPX230–236 formalized, 259–262 new)
  - 3.4 Security Semantics — **v0.1 drafted, in review** (D-104…D-116; E-WPX263–266)
  - 3.5 Compilation Rules — **v0.1 drafted, in review** (D-117…D-130; WPX→PHP lowering)
  - 3.6 Compatibility Rules — **v0.1 drafted, in review** (D-131…D-137; PHP 8.2–8.5 × WP ≥ 6.4 — resolves D-04)
- ⏳ Phase 3 documents complete as drafts — owner review of 3.3–3.6 next; then Phase 4 (Compiler Architecture)

## Key Principles

1. **Faster development and execution**
2. **Secure-by-default development**
3. **Flexibility for beginner and advanced developers**
4. **Zero unnecessary runtime overhead**
