# WPX — Product Blueprint

**Version:** 0.1 (Draft for Approval)
**Date:** December 2026
**Phase:** 1.5 — Architecture Overview (completes Phase 1)
**Status:** 🔨 Draft — requires approval before Phase 2

> This blueprint answers the six questions that define the project:
> 1. What exactly are we building?
> 2. Who will use it?
> 3. What WordPress problems are we solving?
> 4. What will WPX do differently?
> 5. What are its technical boundaries?
> 6. What should the first working version accomplish?

---

## 1. What Exactly Are We Building?

**WPX is a programming language plus a complete toolchain for WordPress** — not a framework, not a library, not a code generator bolted onto existing PHP.

### The Five Components

| # | Component | What it is | Maturity target |
|---|-----------|------------|-----------------|
| 1 | **WPX Language** | A statically-analyzed, high-level language (`.wpx` files) designed around WordPress concepts | Spec v0.1 → stable |
| 2 | **WPX Compiler** | Transpiles WPX → WPIR → native PHP (and later TS/JS), with no required runtime | Phase 4–5 |
| 3 | **Security & Performance Engine** | Static analysis + safe-by-default code generation | Phase 7 |
| 4 | **WPX CLI** | Project scaffolding, compiling, testing, building | Phase 9 |
| 5 | **Developer Tools** | VS Code extension, LSP diagnostics, autocomplete, debugging | Phase 9 |

### What makes it a "language" and not a framework?

- It has its **own syntax and type system** (not PHP with helpers).
- It **compiles away** — output is plain PHP/JS that runs on any standard WordPress host.
- It **never requires WPX to be installed on the server.**

---

## 2. Who Will Use It?

### Primary Personas

| Persona | Profile | What they need from WPX |
|---------|---------|--------------------------|
| **"The Plugin Builder"** — Beginner/Intermediate PHP developer | Knows basic PHP, copies snippets from tutorials, has been burned by escaping/nonce mistakes | Level 1 syntax: define a model or endpoint in a few lines, get secure code for free |
| **"The Agency Developer"** — Professional WordPress dev | Builds client sites/plugins daily, values speed and consistency, worries about maintainability | Level 2: hooks, services, REST APIs, reusable patterns with less boilerplate |
| **"The Full-Stack Builder"** — Advanced developer | Builds complex apps (e-commerce, membership, SaaS-on-WP), needs React/Gutenberg, uses Composer/npm | Level 3: full native interop, never trapped — can drop to PHP/JS at any point |

### Explicitly NOT the target (for v1)

- Developers who want to replace WordPress with a headless custom CMS
- Teams requiring support for non-WordPress PHP applications
- Users unable to run standard PHP hosting (no proprietary runtime)

---

## 3. What WordPress Problems Are We Solving?

| Problem | Evidence in real WP development | WPX solution | Solvable by WPX? |
|---------|--------------------------------|--------------|------------------|
| **Boilerplate** | Registering a CPT + REST route + admin page + validation = ~300 lines of repeated PHP | Declarative `model`, `endpoint`, `admin` constructs → generated PHP | ✅ Yes — core value |
| **Security mistakes** | Forgetting `esc_html()`, missing capability checks, unsafe `$wpdb` queries | Context-aware escaping, forced permission checks, prepared queries by default | ✅ Yes — *in code WPX generates or analyzes* |
| **Inconsistent structure** | Every plugin organizes files differently | Standard project layout + CLI scaffolding | ✅ Yes |
| **Type errors** | PHP's loose typing causes runtime surprises | Static type checking before runtime | ✅ Yes |
| **Boilerplate across layers** | One model → PHP class + TS interface + validation + REST schema | Single WPIR definition generates all layers | ✅ Yes — key differentiator |
| **Performance mistakes** | N+1 queries, unbounded loops, missing caching | Query analysis, caching abstractions, diagnostics | ⚠️ Partly — detect & warn, can't fix bad architecture |
| **Core/plugin vulnerabilities** | Vulnerabilities in WP core or third-party code | — | ❌ No — out of scope |
| **Hosting misconfiguration** | Outdated PHP, exposed servers | — | ❌ No — out of scope |

### The honest boundary

> WPX secures and optimizes **what it writes and what it can statically analyze**. It cannot magically protect arbitrary legacy PHP or third-party plugins. We say this in the docs, loudly.

---

## 4. What Will WPX Do Differently?

### Differentiators vs. existing options

| Existing approach | Limitation | WPX difference |
|-------------------|------------|----------------|
| **Plain PHP + WordPress APIs** | Verbose, error-prone, no static checking | High-level constructs compile *down* to the same APIs |
| **Laravel/Symfony on WP** | Heavy runtimes, fight WordPress's architecture | Zero runtime overhead — output is idiomatic WordPress PHP |
| **ACF / page-builder tools** | Limited to specific use cases, lock-in | General-purpose language, no lock-in, native escape hatch |
| **TypeScript-only tooling** | Backend still written in unsafe PHP | Type safety on **both** sides from one definition |
| **Other WP "frameworks"** | Still PHP; no language-level security | Security is a **language semantic** (escaping context is known at compile time) |

### The one-line pitch

> **Write a few lines of WPX, get properly structured, secure, optimized native code — and drop to PHP/JS anytime you need to.**

### The three non-negotiable principles

1. **Zero unnecessary runtime overhead** — generated code must benchmark against hand-written native code.
2. **Secure by default, developer in control** — safe defaults, but no language straitjacket.
3. **Never trapped** — Level 3 native interop is a first-class feature, not an afterthought.

---

## 5. What Are Its Technical Boundaries?

### In scope (v1 line)

- ✅ Compiles to **native PHP** for WordPress plugins and themes
- ✅ Static type checking, modules, imports
- ✅ Security semantics for generated code (escaping, caps, nonces, prepared queries)
- ✅ WordPress abstractions: models, hooks, CPTs, REST endpoints, admin pages
- ✅ PHP / Composer / WordPress API interop
- ✅ CLI + compiler diagnostics

### Deferred (post-v1)

- ⏭️ TypeScript/React/Gutenberg generation (Phase 8)
- ⏭️ VS Code extension, debugging, source maps (Phase 9)
- ⏭️ Caching engine and advanced perf diagnostics (Phase 7+)

### Out of scope (permanently)

- ❌ Fixing vulnerabilities in WP core, third-party plugins, or host config
- ❌ Securing arbitrary PHP/JS that WPX didn't generate or analyze
- ❌ Replacing WordPress, PHP, JS, or React
- ❌ A server-side WPX runtime — **generated code must run with WPX absent**
- ❌ Non-WordPress PHP targets

### Known technical risks

| Risk | Impact | Mitigation |
|------|--------|------------|
| WP API surface is huge and loosely typed | Compiler can't cover everything | Design Level 3 escape hatch first; wrap APIs incrementally |
| PHP's dynamic nature defeats static analysis at interop boundaries | False confidence | Mark interop boundaries as "unsafe" zones with explicit types; emit warnings |
| Escaping context can be wrong if developer misuses interop | Security gap | Document boundaries; static analysis warns on unescaped native output |
| Rust toolchain raises contribution bar (D-02) | Slower community growth | Evaluate TypeScript as alternative in 1.4 |

---

## 6. What Should the First Working Version Accomplish?

### v0.1 — "The Proof" (End of Phase 5)

**One-sentence goal:** A developer can write a small WPX plugin, run one CLI command, and get working, secure PHP on a standard WordPress install.

**Concrete v0.1 feature checklist:**

| # | Capability | Example |
|---|-----------|---------|
| 1 | Variables, functions, classes with static types | `fn greet(name: string): string` |
| 2 | A `model` construct → PHP class + validation | `model Student { name: string, email: email }` |
| 3 | An `endpoint` construct → REST route with caps + nonce checks | `endpoint getStudents { ... }` |
| 4 | Hooks/filters → `add_action` / `add_filter` output | `hook init { ... }` |
| 5 | PHP interop — call any WP function safely | `wp.getOption("blogname")` or raw `php.call(...)` |
| 6 | Compile command producing a loadable plugin | `wpx build` → `plugin.php` + `/src` |
| 7 | Readable, idiomatic generated code | A human can debug the PHP without reading WPX |
| 8 | Errors with source locations | `error: type mismatch at student.wpx:12:5` |

**v0.1 explicitly does NOT include:** TS/React output, VS Code extension, caching engine, package registry.

### Definition of "v0.1 approved"

- [ ] A sample plugin (e.g., a simple Student directory) built in WPX runs on WordPress 6.x / PHP 8.1+
- [ ] Generated PHP passes a basic security review (no unescaped output, all endpoints permission-checked)
- [ ] Compiler errors include file:line locations
- [ ] Blueprint + Spec v0.1 both signed off

---

## 7. Immediate Decisions Required

These block Phase 2 and must be answered during Phase 1:

| ID | Decision | Recommendation | Why now |
|----|----------|----------------|---------|
| **D-02** | Compiler implementation language | **Rust** for the compiler core (performance, single-binary CLI, mature parser ecosystems); TypeScript only if community contribution speed is prioritized | Phase 1.4 feasibility study confirms or rejects this |
| **D-03** | First release target | **PHP only** for v0.1; TS/JS in Phase 8 | Halves generator work before proof of concept |
| **D-01** | Syntax style | ~~Hybrid~~ — superseded by D-2: **Style C (Natural)** selected | Originally: mix PHP-like surface + declarative blocks; resolved in 02-syntax-exploration |

*(D-04, D-05, D-06 remain Phase 2–3 decisions.)*

---

## 8. Phase 1 Exit Criteria — Status

| # | Criterion | Status |
|---|-----------|--------|
| 1 | Target developers and use cases documented | ✅ §2 |
| 2 | In-scope / out-of-scope list for v0.1 approved | ⏳ Needs your approval |
| 3 | Compiler language evaluation completed with recommendation | ⏳ Recommendation in §7; feasibility study pending |
| 4 | Technical limitations and risks listed | ✅ §5 |
| 5 | Component architecture diagram approved | ⏳ §7 + pipeline in ROADMAP.md needs sign-off |
| 6 | Product Blueprint document written and approved | 🔨 This document — awaiting approval |

---

## Approval

- [ ] **Blueprint approved** → proceed to Phase 2 (Language Research & Design)
- [ ] Changes requested → revise before Phase 2

**Next deliverable after approval:** Phase 2.1 — Language Philosophy document (declarative vs. imperative, syntax direction, resolving D-01).

---

*See also: [PROJECT_REQUIREMENTS.md](PROJECT_REQUIREMENTS.md) · [ROADMAP.md](ROADMAP.md) · [PROGRESS.md](PROGRESS.md)*
