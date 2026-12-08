# WPX Language Design — 2.4 Module & Package System

**Version:** 0.1 (Draft for Review)
**Phase:** 2 — Language Research & Design
**Status:** 🔨 Draft — awaiting review
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved) · `02-syntax-exploration.md` v0.4 (evidence) · `03-syntax-design.md` v0.3 (approved — container §4.1, two import forms, per-plugin helper namespaces) · `04-type-system.md` v0.2 (draft — `pub`, plugin-private default, records)

> **What this document decides:** how a WPX **project** is laid out, how **files import each other**, what **visibility** means inside a plugin and across packages, how **dependencies** of the three WordPress-relevant kinds are declared/resolved/locked, how packages map to **PHP namespaces** and **build output**, and the error codes for import/resolution failures. It closes the **module half of D-05** (PROGRESS decision log).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Specify a package/module system that supports the approved multi-file pattern (02 §4.9, 03 §4.1) without adding hidden resolution, that maps cleanly onto WordPress's reality (no runtime package manager for plugins; zip-installed artifacts), and that states dependency/version management precisely enough to build. |
| **Deliverables** | This document · decisions D-34…D-46 · manifest schema (`wpx.toml`) · import/visibility rules · dependency model + lockfile · PHP namespace/build mapping · error registry (E-WPX240–247) · multi-file + multi-package walkthrough · deferrals |
| **Dependencies** | ✅ 01 v0.3 · ✅ 02 v0.4 (§4.9 containers, §4.5 allowlists) · ✅ 03 v0.3 (§4.1 container/header/imports, §3.6a helper namespacing, §2.12 `wpx.toml`) · 🔶 04 v0.2 (draft — this doc consumes its D-24 visibility; if 04 changes, D-37 here follows) · **produces:** input for 2.5 (interop boundaries), 3.x (build spec), Phase 9 (CLI) |
| **Acceptance criteria** | ① both approved import forms reconciled into one coherent model (no third form invented) ② visibility defined at plugin and package levels ③ dependency kinds separated with rules for each ④ reproducibility (lockfile) specified ⑤ every failure mode has a code ⑥ walkthrough compiles by hand against 02 §4.9 + 03 §4.1 ⑦ honest deferral list |
| **Testing** | Hand-walkthrough of 02 §4.9 layout and a two-package example (§4) · conflict matrix (versions, cycles, duplicate symbols) (§3.4–3.5) · traceability to evidence · review cycle |

---

## 1. Scope: Decides vs Defers

**Decides now:** unit of compilation, project layout, manifest (§3.1) · import forms and resolution (§3.2) · visibility at plugin/package/field level (§3.3) · dependency kinds, versions, lockfile, reproducibility (§3.4) · PHP namespace and build-output mapping (§3.5) · error registry (§3.6)

**Defers** (destinations in §7):

| Topic | Goes to |
|-------|---------|
| Themes / mu-plugin container variants (02 OQ-4) | Phase 6 — 6.1 Project Structure (03 §4.8 deferral) |
| JS/TS asset pipeline (`block` `edit`, npm deps) | Phase 8 (D-12) |
| CLI surface (`wpx build`, `wpx check`, flags) | Phase 9 |
| Field-level visibility modifiers | post-v0.1 (same standard as 04 D-25: no driving example) |
| Package publishing registry, signing | post-v0.1 |
| Composer autoload mechanics details | 2.5 Native Interoperability |
| Nested package-of-packages catalogs | post-v0.1 |

---

## 2. Decision Log — D-34 … D-46

| ID | Decision | Chosen | Evidence |
|----|----------|--------|----------|
| D-34 | Unit of compilation | **one package = one plugin = one build artifact** | §3.1 |
| D-35 | Manifest | **`wpx.toml` = build/deps/allowlists; `header { }` = WP metadata; slug+version must agree** | §3.1 |
| D-36 | Import forms | **two forms, one purpose each: `import "path.wpx"` (include + register side effects) and `import { A, B } from "path.wpx"` (include + bind symbols)** | §3.2 |
| D-37 | Visibility | **plugin-private default · `pub` = cross-package export · fields follow type · no field-level modifiers (v0.1)** | §3.3 |
| D-38 | Dependency kinds | **three, separately ruled: WPX packages (compiled in) · Composer PHP (vendored, Level 3) · WP plugins (runtime-declared)** | §3.4 |
| D-39 | Reproducibility | **`wpx.lock` pins versions + integrity; one version per package per build** | §3.4 |
| D-40 | Version rules | **semver (`^`, `~`, exact); conflicts = E-WPX243; no duplicate-version diamonds** | §3.4 |
| D-41 | PHP namespacing | **class namespace = package slug; vendored helpers = root artifact's slug namespace (03 §3.6a preserved)** | §3.5 |
| D-42 | Resolution | **explicit imports only; no implicit visibility; cycles = E-WPX240; duplicate top-level symbol = E-WPX241** | §3.2 |
| D-43 | Build output | **`dist/<slug>/` deterministic layout + generated autoload map; assets placeholder** | §3.5 |
| D-44 | Runtime plugin deps | **activation guard blocks on missing declared plugins, with message (E-WPX247 as activation-time check)** | §3.4 |
| D-45 | Allowlists | **`[allowlists]` in `wpx.toml` extends curated WP/PHP lists per project** | §3.1 |
| D-46 | Package boundary errors | **non-`pub` import across a package boundary = E-WPX245 (latent until package-in-package builds exist)** | §3.3 |

---

## 3. Specification

### 3.1 Project anatomy and the manifest (D-34, D-35, D-45)

**One package = one plugin = one compiled artifact.** A project (package) is a directory containing `wpx.toml`; it produces exactly one WordPress plugin zip. A WPX build never produces "several plugins from one project" — that would make activation/uninstall/lifecycle (03 §4.2) ambiguous. *(Flagged new; consistent with 03 D-5's single `plugin { }` container.)*

**`wpx.toml` — minimal schema (v0.1):**

```toml
[package]
name    = "Student Manager"
slug    = "student-manager"        # must equal header.slug (E-WPX244)
version = "0.1.0"                  # must equal header.version (E-WPX244)
entry   = "plugin.wpx"             # the file containing the single plugin { } block

[dependencies]
"acme/student-core" = "^1.2"       # WPX package (source, compiled in)
"symfony/uid"       = "^6.4"       # Composer PHP package (vendored, Level 3)

[requires.plugins]
woocommerce = ">=8.0"              # runtime WP plugin (activation-checked, D-44)

[allowlists]
wp  = ["acme_legacy_helper"]       # extends wp-core-symbols.txt for this project (03 D-13.2)
php = ["mb_str_split"]

[build]
output = "dist"                    # default
```

- **Authority split (D-35):** the `header { }` in WPX source remains the WordPress-facing metadata (name, version, Requires PHP/WP — 03 §4.1); `wpx.toml` owns build config, dependencies, and allowlists. The only duplicated keys are **slug** and **version** — and they must match (`E-WPX244`), because the slug names output paths and PHP namespaces (§3.5) while the header ships to WordPress.
- **`wp.toml` allowlists (D-45):** extend the curated `wp-core-symbols.txt` / `php-core-symbols.txt` (03 §3.7), project-scoped — exactly the mechanism 03 §2.12 promised ("project allowlist in `wpx.toml`").
- **Exactly one `plugin { }` per project** — a second one anywhere in the import graph = **E-WPX246**.
- Directory layout is free; only `entry` is fixed. *(02 §4.9 shows `plugin.wpx` + `models/` + `endpoints/` + `blocks/` — a convention, not a requirement.)*

### 3.2 Imports and resolution (D-36, D-42)

**Both approved forms, one purpose each:**

| Form | Meaning | Use for |
|---|---|---|
| `import "endpoints/students.wpx"` | include the file **and register its side-effect constructs** (endpoints, hooks, filters, admin pages, blocks — 03 §4.1–4.6) | files whose value is *what they declare to WordPress* |
| `import { Student, Course } from "models/student.wpx"` | include the file **and bind the named symbols** into this file | files whose value is *types and functions* |

- **Why both:** the two forms already exist in approved docs (03 §4.1 line 453 bare `import models.student`; line 459 — and 02 §4.9 line 1078 — the named form). They are *not* alternatives for one job: a model file is useful for its symbols, an endpoint file for its registration. Reconciling them this way uses both without a third form.
- **Path form:** string literal, **relative to the importing file**, **`.wpx` extension required** (02's line 1047 extension-less variant is normalized — accepted and rewritten to the canonical form by the parser; cheap syntax item).
- **Normalized header form:** 03 §4.1's `import models.student` (dotted, no quotes) normalizes to `import "models/student.wpx"` — same semantics, canonical source for new code. *(Documented difference, not a second mechanism.)*
- **Resolution (D-42):**
  1. Explicit imports only — **no implicit same-directory visibility**; a file sees its own top-level declarations plus what it imports. (S-4: every cross-file reference is a visible line.)
  2. `import` is **idempotent**: including a file twice (directly or via two paths) registers its side effects exactly once, ships its code once.
  3. Named imports must resolve to a top-level declaration of the target file — unknown name or missing file = **E-WPX242**.
  4. Import **cycles are forbidden** = **E-WPX240** (any cycle, however indirect). Rationale: cycles make initialization order visible-but-fragile (S-2); WPX has module-level *declarations only* (no top-level statements executing at include time), but cycles still make reads ambiguous — the compiler rejects them outright rather than defining an order.
  5. **One namespace per plugin** (02 §4.9 line 1073 — verified): all files share one top-level symbol table; two files declaring the same top-level name = **E-WPX241**. (A symbol is defined in one imported file **or** inline — never both, 03 §4.1.)
  6. **First-party only:** a package's own files are importable; **WPX package dependencies are imported exactly like local files** (path resolves inside the dependency's source tree — syntax identical, no new form). Cross-*artifact* runtime imports do not exist: dependencies are compiled in (§3.4).

### 3.3 Visibility (D-37, D-46 — consuming 04 D-24)

| Scope | Rule |
|---|---|
| **Within a plugin** | all top-level declarations are **plugin-private by default** and importable by any file of the plugin via `import` (§3.2) — evidence: 02 §4.9 "declarations join the enclosing plugin namespace"; this keeps the approved multi-file pattern valid without per-symbol `pub` noise |
| **Across packages** | only `pub` declarations are importable (D-46 / **E-WPX245**) — latent in v0.1 because a build compiles dependencies *into* the artifact (§3.4); enforced the day published packages are consumed as packages |
| **Fields** | follow their type's visibility (a `pub` model exposes its fields in v0.1 — 04 §3.7); **no per-field modifier** — post-v0.1 (same standard as 04 D-25: no driving example) |
| **`pub` on models** | exports the type **and its field accessors**; the storage schema (`storage:`, `table:`) is never exported metadata — consumers see a type, not a table |

*(Association note: 04 v0.2 is still a draft — if its D-24 changes, this table changes with it, not independently.)*

### 3.4 Dependencies, versions, lockfile, runtime requirements (D-38…D-40, D-44)

**Three dependency kinds — WordPress forces this split (D-38):**

| Kind | Declaration | What the build does | Runtime |
|---|---|---|---|
| **WPX package** | `[dependencies] "acme/student-core" = "^1.2"` | resolves source (vendored path or local), **compiles into** the artifact, namespaced per D-41 | none — no runtime package system exists for WP plugins |
| **Composer PHP library** | `[dependencies] "symfony/uid" = "^6.4"` | runs Composer, **vendors** the package under `<slug>/vendor/`, autoload namespaced | autoloaded by generated bootstrap (Level 3 interop, 03 §4.7) |
| **WordPress plugin** | `[requires.plugins] woocommerce = ">=8.0"` | nothing compiled; requirement recorded in activation guard | **checked at activation**: missing/incompatible → **activation blocked with a message** (E-WPX247), never a silent half-working site (S-5 deny) |

**Versions (D-40):** semver, three operators — `^` (compatible within major), `~` (patch-level), exact. Resolution is **flat: one version per package per build**; two requirements that cannot meet (e.g. `^1.2` vs `^2.0`) = **E-WPX243** — no diamond silos, no two copies of a package in one artifact (they would duplicate helpers, models, and registration side effects).

**Reproducibility (D-39):** `wpx.lock` records the resolved version + integrity hash for every WPX and Composer dependency. A build with a lockfile is **deterministic**: same lockfile ⇒ same dependency set; output file ordering is stable (sorted). `wpx.lock` is committed (libraries may opt out; applications must not).

**Runtime check details:** the generated activation guard reads `[requires.plugins]` and verifies each plugin is active and its version satisfies the constraint (detected via `get_plugin_data` on active-plugins paths); failure aborts activation with the **E-WPX247** message naming the missing plugin and requirement. *(Activation guard itself is the 03 §4.2 dbDelta hook — same generated function, requirement check first.)*

### 3.5 PHP namespaces and build output (D-41, D-43)

**Namespace mapping (D-41):**

| WPX declaration | Generated PHP |
|---|---|
| root package type `Student` (slug `student-manager`) | `StudentManager\Student` |
| dependency package type `Core\Student` from `acme/student-core` | `Acme\StudentCore\Student` (its own slug chain) |
| model persistence helpers | `<PackageSlug>\Models\StudentModel` |
| **vendored helpers (`Result`, `Decimal`, `Util::same`)** | **`<RootSlug>\WPX\…` — emitted once per artifact** |

- **Helpers follow the artifact, not the package (preserving 03 §3.6a):** the approved rule is "every WPX plugin gets its own copy under its slug namespace" — a *build artifact* is exactly that plugin. Dependency sources are compiled into the artifact and therefore reference `<RootSlug>\WPX\Result`; a package consumed by two plugins yields two helper sets (one per artifact). This also means a `Result` returned across package boundaries is the **same class** — types compose.
- **Class names are prefixed by their package's slug** — two packages may each define `Student` without collision; the package slug *is* the namespace, mirroring WordPress's global namespace reality.
- **Slug normalization:** `student-manager` → `StudentManager` (PascalCase per segment), used for namespaces and 03 §3.6a helpers. Collisions between slugs differing only in case/dashes are impossible by normalization (`student-manager` vs `student_manager` → same class; **E-WPX244** at manifest validation? — manifest slug charset is `[a-z0-9-]`, so unambiguous).

**Build output (D-43):** `dist/<slug>/` contains the installable plugin:

```text
dist/student-manager/
  student-manager.php          ← generated bootstrap: header comment, requires-loader, activation guard
  wpx/vendor/Result.php …      ← per-artifact helpers (§3.5)
  vendor/…                     ← vendored Composer libs
  src/…                        ← compiled PHP per package file (namespaced)
  wpx/autoload.php             ← generated deterministic map (sorted)
```

- Deterministic ordering (sorted file map, no timestamps in generated PHP headers) — required by D-39.
- **Assets:** JS/CSS for the `edit` half and `npm` dependencies are **Phase 8** (D-12); v0.1 emits render-half PHP only and the asset directory is empty-by-default.
- `wpx build` / `wpx check` command *names* appear in 03's generated comments; the CLI surface is **Phase 9** — this document only fixes what the build must produce.

### 3.6 Error registry (E-WPX240–247)

| Code | Meaning | When |
|---|---|---|
| E-WPX240 | circular import | compile |
| E-WPX241 | duplicate top-level symbol in the plugin namespace | compile |
| E-WPX242 | unresolved import (missing file or named symbol) | compile |
| E-WPX243 | dependency version conflict (lockfile unsatisfiable) | build |
| E-WPX244 | `wpx.toml` ↔ `header { }` mismatch (slug/version) | build |
| E-WPX245 | non-`pub` import across a package boundary | latent until package-in-package builds (v0.2+) |
| E-WPX246 | more than one `plugin { }` in one project | compile |
| E-WPX247 | required runtime plugin missing/incompatible at activation | **runtime (activation)** |

Codes 201/210–220 (03) and 230–236 (04) are unaffected; 237–239 remain free.

---

## 4. Hand Walkthroughs

**4.1 The approved multi-file layout (02 §4.9 lines 1055–1081):**

```rust
// plugin.wpx  — entry (wpx.toml entry = "plugin.wpx")
plugin StudentManager {
    header { name: "Student Manager", slug: "student-manager", version: "0.1.0", … }

    import "models/student.wpx"          // include once; no symbol bound here
    import "endpoints/students.wpx"      // include + register the endpoint (side effect)
    import "blocks/student_card.wpx"     // include + register the block
}

// models/student.wpx
model Student { storage: table; … }      // included once; its symbols are bound by named imports
```

> **Walkthrough finding (v0.1-internal defect, resolved here):** the bare form must **not** implicitly bind symbols — otherwise the "no implicit visibility" law (§3.2 rule 1) would be violated. Consumers bind what they use with a named import, and 02 §4.9 already does exactly that in the endpoint file (line 1078). So: **bare `import` = include + register; named `import { … }` = include + bind.** The model file is included once (idempotent) and imported by name where used. No approved example needs an edit.

```rust
// endpoints/students.wpx
import { Student } from "../models/student.wpx"   // explicit symbol binding (02 line 1078)
endpoint GET "/students" { … }                    // registration via the bare import in plugin.wpx
```

**Check:** plugin.wpx includes the endpoint file (registration ✓), endpoint file binds `Student` (✓), model compiled once (✓), no duplicate registration (idempotent ✓), no cycle (✓). **Pass.**

**4.2 Two-package example (`acme/student-core` + app):**

```toml
# app/wpx.toml
[dependencies]
"acme/student-core" = "^1.2"
```

```rust
// core/src/student.wpx  (package acme/student-core, slug "student-core")
pub model Student {                    // exported across packages (D-37)
    storage: table
    table: "students"
    id: int { primary }
    name: string { validate: required }
}
```

```rust
// app/src/endpoints/students.wpx
import { Student } from "acme/student-core/src/student.wpx"   // resolves inside the dependency
endpoint GET "/students" { permission: capability("edit_posts") … }
```

- Resolution: dependency source path resolves inside the vendored package (D-38); `Student` is `pub` (E-WPX245 satisfied); the emitted class is `Acme\StudentCore\Student` (D-41); its helpers are the **root artifact's** namespace — `StudentManager\WPX\Result`. **Pass.**
- Version conflict case: app also requires `"acme/other" = "^2"` which needs `acme/student-core ^2.0` → **E-WPX243**, no build (D-40).

**4.3 Failure matrix:**

| Case | Result |
|---|---|
| `import { Course } from "../models/student.wpx"` where no Course exists | E-WPX242 |
| `import "a.wpx"` where a imports b and b imports a | E-WPX240 |
| Two files each declare `model Student` | E-WPX241 |
| `wpx.toml` slug `student-manager`, header slug `student_manager` | E-WPX244 |
| Second `plugin { }` in an imported file | E-WPX246 |
| `requires.plugins` woocommerce, not active on the site | activation blocked, E-WPX247 message |

---

## 5. Constraint Audit (01 §7 step 3 — design-level; untested marked)

| Constraint | Check | Verdict |
|---|---|---|
| **C1 Safety** | resolution is explicit (no implicit visibility) · cycles rejected (no ambiguous init) · one version per build (no duplicated registration side effects) · missing runtime plugin blocks activation rather than half-working · allowlists are project-scoped and visible in the manifest | ✅ design / ⚠️ **untested** |
| **C2 Performance** | dependencies compile to plain namespaced PHP (no runtime loader beyond one generated autoload map) · no runtime package resolution · vendor autoload only for Composer libs (their own mechanism) · artifact contains one helper set, not one per dependency | ✅ design / ⚠️ **untested** |
| **C3 Power (never trapped)** | any file can step outside with `unsafe php` (03 §4.1) · Composer libraries vendored rather than replaced · `wpx.toml` allowlists unlock uncurated symbols without forking the compiler · dependencies' sources remain importable like local files (no API wall) | ✅ design / ⚠️ **untested** |
| **C4 Feasibility (veto)** | all rules are conventional build-tool work: a resolver over explicit imports, a lockfile, a version solver, a namespace rewriter — nothing requires a runtime | ✅ design / ⚠️ **untested** |

---

## 6. Traceability (01 §7)

| Construct / rule | Evidence | New? |
|---|---|---|
| Container + one `plugin { }` per project (D-34) | 03 D-5, §4.1 | ✅ evidenced (single-plugin rule stated) |
| Two import forms (D-36) | 03 §4.1 lines 453 + 459; 02 §4.9 line 1078 (all verified by grep/read) | reconciliation **new**, both forms evidenced |
| Explicit named import for cross-file symbols | 02 §4.9 line 1078 | ✅ evidenced |
| One namespace per plugin (D-42) | 02 §4.9 line 1073 "declarations join the enclosing plugin namespace" | ✅ evidenced |
| Plugin-private default / `pub` (D-37) | 04 D-24 (draft) + 02 §4.9 | ✅ evidenced |
| `wpx.toml` + project allowlists (D-35, D-45) | 03 §2.12 (wpx.toml, line 155) | schema **new** (flagged) |
| Composer vendoring (Level 3) | 01 §8 Level 3; 03 §4.7 | mechanism **new** (flagged) |
| Runtime WP plugin requirements (D-44) | WordPress reality (no plugin package manager) | **new** (flagged) |
| Lockfile/reproducibility (D-39) | project NFRs (NFR-01: no runtime engine) | **new** (flagged) |
| Helper namespace per artifact (D-41) | 03 §3.6a lines 329–334 | ✅ evidenced (extended to dependencies) |
| Build output layout (D-43) | 03 §7 generated-PHP comment (`wpx build`) | **new** (flagged) |
| Error codes 240–247 | free range after 03 (201/210–220) and 04 (230–236) | **new** |

---

## 7. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| Themes / mu-plugin container variants (02 OQ-4) | Phase 6 — 6.1 Project Structure |
| JS/TS asset pipeline, `edit` half, npm dependencies | Phase 8 (D-12) |
| CLI surface, flags, watch mode | Phase 9 |
| Field-level visibility modifiers | post-v0.1 (no driving example — same standard as 04 D-25) |
| Package publishing/registry, signing, private registries | post-v0.1 |
| Composer autoload internals; boundary typing of vendored classes | 2.5 Native Interoperability |
| Non-`pub` cross-package imports (E-WPX245 enforcement activation) | when package-in-package builds exist (v0.2+) |
| Nested catalogs / workspaces | post-v0.1 |

---

## 8. Acceptance Status (honest) + Citation Verification

| Criterion | Status |
|---|---|
| Both import forms reconciled (§3.2, §4.1) | ✅ |
| Visibility at plugin/package/field levels (§3.3) | ✅ |
| Three dependency kinds ruled (§3.4) | ✅ |
| Lockfile + reproducibility (§3.4, D-39) | ✅ |
| Error codes for every failure (§3.6) | ✅ |
| Walkthroughs pass (§4) | ✅ — including one v0.1-internal defect found and resolved in §4.1 (symbol binding rules) |
| Deferrals with destinations (§7) | ✅ |
| **Reviewed and approved by owner** | ❌ not yet |
| Milestone 2.4 marked complete | ❌ not until approval |

**Citations checked against governing docs:**

| Claim | Where checked | Result |
|---|---|---|
| Bare header import exists | 03 §4.1 line 453 (`import models.student`) | ✅ |
| Named relative import exists | 03 §4.1 line 459; 02 §4.9 line 1078 | ✅ |
| Extension-less variant exists (normalized) | 02 line 1047 (`from "models/student"`) | ✅ |
| One namespace per plugin | 02 §4.9 line 1073 | ✅ |
| `wpx.toml` exists for project allowlists | 03 §2.12 line 155 | ✅ |
| Helpers namespaced `<Slug>\WPX` per plugin | 03 §3.6a lines 329–334 | ✅ |
| Theme/mu-plugin deferral destination | 03 §8 (Phase 6 — 6.1) | ✅ |

---

*Next: 2.5 Native Interoperability (consumes D-38's Composer vendoring, D-33 whitelist adapters, `unsafe php` boundaries) → then Phase 2 complete → Phase 3 specification.*

*See also: [01](01-language-philosophy.md) · [02](02-syntax-exploration.md) · [03](03-syntax-design.md) · [04](04-type-system.md) · [../../PROGRESS.md](../../PROGRESS.md)*
