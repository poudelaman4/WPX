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
  - 3.3 Type Rules — **v0.1 approved** (D-90…D-103, D-156/D-157; E-WPX230–236 formalized, 259–262 new)
  - 3.4 Security Semantics — **v0.1 approved** (D-104…D-116, D-158–D-160; E-WPX263–266; block permission, non-dying CSRF)
  - 3.5 Compilation Rules — **v0.1 approved** (D-117…D-130, D-161–D-168; four helpers incl. `Query`; status map; WP action mapping)
  - 3.6 Compatibility Rules — **v0.1 approved** (D-131…D-137, D-169/D-170; **PHP 8.3–8.5 × WP ≥ 6.5** — resolves D-04; symbol check 65/65)
- ✅ **Phase 4 — Compiler Architecture & Infrastructure complete (reviewed)**
  - 4.1 Compiler Architecture — **v0.1 reviewed** (D-138…D-142; Rust core resolves D-02; 9 review findings fixed)
  - 4.2 WPIR — **v0.1 reviewed** (D-143…D-146; `Query` runtime descriptor, block `permission`, D-165 registration grouping; 7 findings fixed)
  - 4.3 Compiler Infrastructure — **v0.1 reviewed** (D-147…D-151; E-WPX267 severity split, determinism exception, exit-code fix; 10 findings fixed)
  - 4.4 Testing Infrastructure — **v0.1 reviewed** (D-152…D-155; severity-aware coverage incl. E-WPX236/267/268, Appendix B fixtures; 9 findings fixed)
- ✅ **Phase 5 — Core Compiler Implementation complete (5.1–5.7 in `compiler/` — Rust workspace, 277 tests green)**
- ✅ Phase 3 complete — 3.3–3.6 approved by owner Dec 2026 (Phase 4/5 consumed them as drafted; implementation unchanged)
- ✅ **Phase 6 — WordPress Integration complete (6.1–6.7)**
  - 6.1 Project Structure ✅ — `wpx.toml` + `wpx.lock`, `dist/<slug>/` build, `wpx build|check` CLI, `Requires Plugins:` header + activation/load gates, `examples/student-manager/` reference app
  - 6.2 Hooks/Filters ✅ — optional leading `priority:` line (D-171) · 6.3 CPTs/Taxonomies ✅ — `taxonomy "slug" { for: [...] }` on `init` 9 (D-172) · 6.4 Models/DB ✅ — `index`/`unique` field flags with prefix indexing (D-173, E-WPX269/270)
  - 6.5 REST API ✅ — §8 parity audit + PUT/PATCH/DELETE/`params` corpus coverage, example PATCH/DELETE endpoints
  - 6.6 Admin Pages ✅ — §11/§9.1 parity audit, duplicate-entry E-WPX266 fix, bare/partial-menu corpus coverage
  - 6.7 Packaging ✅ — `wpx package` → deterministic installable `dist/<slug>.zip` (D-43)
- ✅ **Phase 7 — Security & Performance Engineering complete (7.1–7.8)**
  - 7.1 Validation and Type Safety ✅ — §6/§14 parity audit, constraint-error fixtures, `endpoint-validate`/`model-validate` snapshots (deeper taint = 7.5)
  - 7.2 Output Escaping ✅ — URL-attr set completed to §8.1; `escape.*` wrappers implemented (were generating `$escape->…`); `template-contexts`/`escape-wrappers` snapshots
  - 7.3 Authorization/CSRF ✅ — `[build] strict_capabilities` implemented; CSRF nonce sources fixed to §5 (`_ajax_nonce`, header fallback, `-1` default)
  - 7.4 Safe DB Operations ✅ — bound-parameter audit; uninstall-hook generation implemented (`drop_on_uninstall` was inert); null-predicate checker fix
  - 7.5 Static Security Analysis ✅ — E-WPX212 taint now intra- + inter-procedural (fixpoint sink summaries); IDOR analysis deferred pending a reviewed diagnostic decision
  - 7.6 Query/Performance Analysis ✅ — `wpx analyze` static callsite counts + loop-nested (N+1) findings; `docs/performance.md`
  - 7.7 Caching/Optimization ✅ — WPIR dead-code elimination + checked constant folding with build-summary counts (query caching/inlining explicitly deferred)
  - 7.8 Benchmarking ✅ — `tools/bench/` vs native PHP: fetch ~1.7×, write pipeline ~1.4×, prepare overhead ~1.0×; documented Decimal scale-growth hazard (`docs/benchmarks.md`)
- ✅ **Phase 8 — Frontend & Advanced Development complete (8.1–8.6)**
  - 8.1 JavaScript Generation ✅ — block `edit` (D-176) + `wpx-gen-js` plain-ESM `createElement` output with PHP `editor_script` registration (D-177…D-179)
  - 8.2 React Integration ✅ — pure-fn JS compilation from edits, `use_state` intrinsic, event-handler attributes (D-180)
  - 8.3 Gutenberg Blocks ✅ — generated block.json + directory registration, set_attributes param, inspector controls (D-181..D-183)
  - 8.4 Components ✅ — component declarations with typed props, invoked as template elements for PHP + JS (D-184..D-186)
  - 8.5 CSS/Assets ✅ — manifest [assets] declarations, verbatim source-assets copy, per-context enqueue generation (D-187/D-188)
  - 8.6 Full-Stack Types ✅ — WPX→TS mapping, model interfaces + typed REST client with inferred return types (D-189/D-190)
- ✅ **Phase 9 — Developer Experience & Tooling complete (9.1–9.7)**
  - 9.1 WPX CLI ✅ — hardened parser (positional DIR, --format, --version/help), true check fast-path, exit-code contract
  - 9.2 Scaffolding ✅ — `wpx new <dir>` writes a compilable starter project (slug derivation, --force guard)
  - 9.3 VS Code Extension ✅ — editors/vscode shell: manifest, TextMate grammar, build/check commands (LSP in 9.4)
  - 9.4 LSP Server ✅ — `wpx lsp` stdio server: pipeline diagnostics + heuristic completions, VS Code client bridge
  - 9.5 Source Mapping ✅ — decl-level line maps, standard v3 .php.map emission, `wpx map` lookup, Xdebug launch docs
  - 9.6 Testing/Build Tools ✅ — `wpx watch` rebuild loop + `wpx test` compile-and-lint gate
  - 9.7 Documentation ✅ — author guide (`docs/guide.md`) + generated docs site (14 pages, `tools/make_docs_site.py`)
- 🔨 **Phase 10 — Validation, Release & Ecosystem in progress**
  - 10.1 Real-World Projects ✅ — student-manager executed on WP 7.2/PHP 8.5 (3 L3 bugs found+fixed; `docs/validation.md`)
  - 10.2 Compatibility ✅ — WP 6.5 cell identical; 8.2 lint clean; E-WPX267 floor regression fixed (unexecuted cells documented)
  - 10.3 Security Audit ✅ — live-fire SQLi/XSS/CSRF/capability tests pass; composer-deps-never-installed finding fixed (`docs/security-audit.md`)
  - 10.4 Benchmarking ✅ — real-WP HTTP 1.01×, block render 1.15× vs native equivalents (byte-identical payloads)
  - 10.5 Developer Feedback ✅ — dogfood run + friction log (`docs/feedback.md`); guide corrections landed
  - 10.6 Stable Release ✅ — v1.0.0 (CHANGELOG + release tarball + sha256; committed + tagged by owner request)
  - 10.7 Ecosystem ✅ — `wpx pack`/`wpx add`, registry index format + example, CONTRIBUTING/SECURITY/templates
  - Post-1.0 verification ✅ — WP 6.5–7.2 cells executed; vendor PSR-4 rewrite, JS maps, IDOR/element warnings, Decimal `round()`

## Key Principles

1. **Faster development and execution**
2. **Secure-by-default development**
3. **Flexibility for beginner and advanced developers**
4. **Zero unnecessary runtime overhead**
