# WPX Language Design — 2.4 Module & Package System

**Version:** 0.3 (Approved)
**Phase:** 2 — Language Research & Design
**Status:** ✅ Approved — governing for package/module layout consumed by 2.5+
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved) · `02-syntax-exploration.md` v0.6 (evidence; one import spelling corrected) · `03-syntax-design.md` v0.3.3 (approved; import example normalized, `refresh()` added, whitelist files renamed, `get_option` narrowed) · `04-type-system.md` v0.3 (approved — visibility D-24, records D-31, ASCII adapters)

> **Post-approval edits (v0.3, 2.5 review):** `[allowlists]` no longer claims to add bare symbol names — it **requests a generated (unverified) signature** for a real core symbol, and an untypable symbol is **E-WPX254** with a `unsafe php` hint (2.5 D-53). The library rule is stated as **construct-level only**: `unsafe php` can still register surface, so library blocks are scanned against a known-registration list (**E-WPX258**, heuristic warning) — it is not a sandbox (2.5 §3.11). Line-number citations replaced by section IDs.

> **What changed in v0.2 (review items):**
> 1. **App vs library package kinds (D-34, D-48)** — libraries have **no** `plugin {}`/`header {}` and may contain only types, functions, models (`storage: table` only); **endpoints, hooks, filters, postTypes, blocks, admin pages are forbidden in libraries (E-WPX250)** — a dependency can never register public surface. Library model tables are lifecycle-owned by the **root app** (activation dbDelta covers the whole build graph; uninstall drops per the root's flag).
> 2. **WPX dependency sources pinned in v0.1 (D-38, D-40)** — `{ path = … }` or `{ git = …, tag = … }`; the lockfile pins a commit hash / integrity — there is nothing to pin with a registry that doesn't exist. Semver ranges/registry arrive together, post-v0.1.
> 3. **Import semantics made disjoint (D-36, D-42)** — **named imports never register side effects** (bare = include + register; named = include + bind); named-importing a file that declares registrable constructs emits **E-WPX248 (warning)**; a `.wpx` file unreachable from the entry graph emits **E-WPX249 (warning)** — a forgotten endpoint is never silently absent.
> 4. **Package-level imports with an alias (D-36)** — libraries have a public surface; `import { Student as CoreStudent } from "acme/student-core"` — no dependency-internal paths (forbidden, E-WPX242), no third path form. Three old spellings collapse to **canonical only**: local paths with `.wpx`, package IDs without.
> 5. **Collisions resolved and separated (D-37, D-41, D-46)** — the language namespace is **per package** (02 §4.9's "plugin namespace" = the package's table; one artifact may hold several packages); duplicate symbol within a package = **E-WPX241**; ambiguity across imports = E-WPX241 via alias-or-error; **artifact-global names** (tables, post-type slugs, block names, REST routes, admin menus) get their own check = **E-WPX251**.
> 6. **Composer vendoring hardened (D-38)** — vendored namespaces are **rewritten** (`<ArtifactSlug>\Vendor\…`, Strauss-style) so two plugins can vendor the same library without a fatal; Composer runs with `--no-scripts`; `composer audit` output is recorded in the build summary; the residual global-function risk is documented.
> 7. **Runtime requirements have a second gate (D-44)** — activation guard *and* a **`plugins_loaded` load-time check** that skips registration with an admin notice (deactivating WooCommerce later no longer fatals); the **WP 6.5+ native `Requires Plugins:` header** is emitted when the declared minimum allows (slugs only), with the custom guard kept for versions/older WP; plugin identity = slug (or explicit `dir/file.php`).
> 8. **E-WPX245 enforced now** — package-boundary imports require `pub` today (the §4.2 example needs it); the "latent" deferral row is gone.
> 9. **Smaller fixes** — allowlists are **root-manifest only** (dependencies cannot silence E-WPX211) and dependency `unsafe php` is **reported in the build output**; the cycle rationale is grounded (module-level initializers are **constant expressions only**, D-47) with the Student/Enrollment guidance; imports legal at file top and (in the entry) inside `plugin {}`, **registration order = import order, depth-first**; housekeeping done: typo `wp.toml`→`wpx.toml`, "zip"→artifact directory, one namespace rule (slug for **all** packages), formal slug normalization (incl. leading-digit and collision cases), `wpx.lock`↔`composer.lock` relation, `Util::same` located; leftover M-244 question removed; **02 and 03 examples edited** (Appendix A).
> 10. **Approved docs updated** — 03 → v0.3.1 (canonical import example, `refresh(): Result<void>` added — closing 04's flagged gap), 04 → approved status.

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Specify a package/module system supporting the approved multi-file pattern (02 §4.9, 03 §4.1), separating app vs library kinds, keeping dependency code from ever registering public surface, and stating dependency/version/lockfile rules precisely enough to build deterministically. |
| **Deliverables** | Decisions D-34…D-48 · manifest schema · import/visibility rules · dependency model + lockfile · namespace/build mapping · runtime-requirement gates · error registry E-WPX240–251 · walkthroughs · **Appendix A (edits to 02/03)** · deferrals |
| **Dependencies** | ✅ 01 v0.3 · ✅ 02 v0.4 (one import spelling corrected) · ✅ 03 v0.3.1 · ✅ 04 v0.2 (approved) · **produces:** 2.5 interop input, Phase 3 build spec, Phase 9 CLI |
| **Acceptance criteria** | ① app/library separation complete (contents, lifecycle, imports) ② import model coherent (no third form; disjoint registration; aliasing) ③ collision rules complete at symbol **and** artifact-global levels ④ dependency kinds/sources/lockfile defined ⑤ every failure mode coded ⑥ walkthroughs pass ⑦ deferrals honest ⑧ doc edits listed |
| **Testing** | Walkthroughs (§4): multi-file app, library+app with alias and pub enforcement, lifecycle ownership, failure matrix · traceability · review cycle |

---

## 1. Scope: Decides vs Defers

**Decides now:** package kinds + manifest (§3.1) · import syntax/resolution/registration (§3.2) · per-package namespaces + visibility + aliasing (§3.3) · dependency kinds, sources, Composer hardening, lockfile (§3.4) · namespaces, global-name collisions, build output (§3.5) · runtime requirement gates (§3.6) · module-level initializers (§3.7) · error registry (§3.8)

**Defers** (destinations in §7):

| Topic | Goes to |
|-------|---------|
| Registry, semver version ranges, publishing/signing | post-v0.1 (arrive together — D-40) |
| Themes / mu-plugin container variants (02 OQ-4) | Phase 6 — 6.1 |
| JS/TS assets, `edit` half, npm deps | Phase 8 (D-12) |
| CLI surface | Phase 9 |
| Field-level visibility modifiers | post-v0.1 (04 D-25 standard) |
| Audit-failure→build-failure policy | post-v0.1 (v0.1 records + warns) |
| Non-class Composer global side effects | documented risk (§3.4), not solvable generically |

---

## 2. Decision Log — D-34 … D-48

| ID | Decision | Chosen | Evidence |
|----|----------|--------|----------|
| D-34 | Package kinds | **app (one per artifact) vs library (no plugin/header/side-effects)** | §3.1 |
| D-35 | Manifest | **`wpx.toml` authority split; `kind`+`entry`; slug+version must equal header** | §3.1 |
| D-36 | Import syntax | **canonical only: local `"path.wpx"` · package ID · `as` alias · named never registers** | §3.2 |
| D-37 | Namespaces & visibility | **per-package symbol table · `pub` for package surface · fields follow type** | §3.3 |
| D-38 | Dependencies | **WPX path/git+tag · Composer vendored + namespace-rewritten + `--no-scripts` + audit recorded · WP plugins runtime** | §3.4 |
| D-39 | Reproducibility | **`wpx.lock` pins commits/integrity + records `composer.lock` hash; both committed** | §3.4 |
| D-40 | Versioning | **v0.1 = exact source pinning; semver+registry post-v0.1; E-WPX243 = lock/integrity mismatch now** | §3.4 |
| D-41 | PHP namespacing | **namespace = package slug (normalized), uniqueness enforced; helpers per artifact** | §3.5 |
| D-42 | Resolution | **explicit; cycles E-WPX240; dup symbol E-WPX241; unresolved E-WPX242; unreachable file E-WPX249 (warn)** | §3.2 |
| D-43 | Build output | **deterministic artifact directory; zip at package time; assets Phase 8** | §3.5 |
| D-44 | Runtime requirements | **activation guard + `plugins_loaded` skip + notice; WP 6.5 header; slug or `dir/file.php`** | §3.6 |
| D-45 | Allowlists | **root-manifest only; dependency `unsafe php` reported** | §3.1, §3.4 |
| D-46 | Artifact-global names | **tables/postTypes/blocks/REST routes/admin menus collision = E-WPX251** | §3.5 |
| D-47 | Module-level initializers | **constant expressions only** (declaration-only premise) | §3.7 |
| D-48 | Library lifecycle | **root app owns activation/migration/uninstall for all model tables in the build** | §3.1 |

---

## 3. Specification

### 3.1 Package kinds, manifest, lifecycle ownership (D-34, D-35, D-45, D-48)

**Two package kinds (D-34):**

| | **app** | **library** |
|---|---|---|
| Produces | one installable artifact (a plugin) | nothing — source consumed by an app |
| `plugin { }` | **exactly one** (E-WPX246 if 0 or >1) | **forbidden** (E-WPX250) |
| `header { }` | required | **forbidden** (E-WPX250) |
| Allowed constructs | everything (03 §4) | **types (`class`), functions, models (`storage: table` only)** |
| Forbidden constructs | — | **`endpoint`, `hook`, `filter`, `postType`, `admin_page`, `block`, `plugin`, `header`** — E-WPX250 |
| Lifecycle | owns activation/uninstall for **every** model in its dependency graph (D-48) | none — root app's generated hooks cover its tables |
| Imported by | nobody | apps, by package ID |

- **Why libraries may not register WordPress surface:** a dependency that declares an endpoint or hook publishes behavior on the *consumer's* site without the consumer's source showing it — that is hidden magic by 01 §4's definition and a security surprise (S-1). Libraries provide code; the app wires it. **This is a construct-level rule only** — `unsafe php` inside a library can still call `register_rest_route`/`add_action`; see the scan honesty note below and 2.5 §3.11.
- **Library models are `storage: table` only** — `storage: post_meta` requires a paired `postType` (03 §4.2), and `postType` is forbidden in libraries. The pairing rule and this rule agree by construction.
- **Lifecycle ownership (D-48):** the app's generated activation hook runs `dbDelta` for **all** models reachable from the build graph (app + libraries); uninstall drops those tables only when the **root's** `drop_on_uninstall: true`; migration remains the 03 §4.2 deferral (Phase 6.4) applied build-wide.
- **`unsafe php` in libraries is allowed** (Level 3 never trapped) but **every occurrence is reported in the build summary** (D-45). Because the construct-level rule (E-WPX250) cannot see inside a block, the build also **scans library `unsafe php` for a fixed list of registration entry points** (`register_rest_route`, `add_action`, `add_filter`, `register_post_type`, `register_block_type`, `add_menu_page`, `wp_schedule_event`, …) and reports each as **E-WPX258** (warning) — a heuristic, **not a sandbox**; aliases/`call_user_func` evade it (2.5 §3.11).

**Manifest (`wpx.toml`):**

```toml
[package]
kind    = "app"                 # app | library
name    = "Student Manager"
slug    = "student-manager"     # must equal header.slug     (E-WPX244, apps)
version = "0.1.0"               # must equal header.version  (E-WPX244, apps)
entry   = "plugin.wpx"          # app: file containing the single plugin { }
                                # library: its build entry (import order root)

[dependencies]
"acme/student-core" = { path = "../student-core" }            # WPX library (v0.1 source)
"acme/http"         = { git = "https://…/http", tag = "v1.4.0" }  # WPX library via git

"symfony/uid"       = { version = "^6.4" }                    # Composer package

[requires.plugins]
woocommerce = ">=8.0"           # runtime WP plugin (slug key; §3.6)

[allowlists]                    # ROOT APP ONLY (D-45) — requests a generated (unverified) signature
wp  = ["wp_strip_all_tags"]     # real core fn — its stub signature is emitted as unverified
php = ["mb_str_split"]          # real PHP fn — same

[build]
output = "dist"
```

- **Authority (D-35):** `header { }` remains WordPress-facing metadata and must equal the manifest for **slug** and **version** (E-WPX244). Libraries have no header to compare — their manifest is the only metadata.
- **Allowlists are root-only (D-45):** a dependency cannot silence `E-WPX211` for the consumer; its own symbol use is checked against the curated lists plus the root's allowlists. An allowlist entry **requests the symbol's generated signature** (from `wordpress-stubs`/reflection), emitted as **`unverified`** — it is not a names-only permission and grants no untyped call (there is no `any`). If the symbol is absent from the stubs (plugin-defined) or no typable signature can be produced, the call is **E-WPX254** with the hint *"use `unsafe php`"* (2.5 §3.5). Dependency `unsafe php` is reported (§3.4).
- Layout under the project root is free except `entry`; directories like `src/models/` are convention (02 §4.9), not requirement.

### 3.2 Imports and resolution (D-36, D-42)

**Canonical syntax — three legal forms, no others:**

| Form | Meaning |
|---|---|
| `import "models/student.wpx"` | include + **register** the file's side-effect constructs (endpoint/hook/filter/admin_page/block — apps only) |
| `import { Student, Course } from "models/student.wpx"` | include + **bind** the named symbols — **never registers** |
| `import { Student as CoreStudent } from "acme/student-core"` | include the library + bind from its **public surface**, with a local alias |

- **Local paths:** string literal, relative to the importing file, **`.wpx` extension required**. (Dotted `import models.student` and extension-less `"models/student"` are **withdrawn** — 03 and 02 examples were edited, Appendix A.)
- **Package IDs:** `owner/name`, no path, no quotes-around-path — resolution goes to the library's `entry`/public surface, **never into its internals**. Importing an internal path of a dependency (`"acme/student-core/src/x.wpx"`) = **E-WPX242** (hint: import by package ID).
- **Bare package import** (`import "acme/student-core"`) = **E-WPX242** (hint: libraries cannot register; use a named import).
- **Registration semantics are disjoint (D-36):** named imports bind only. Named-importing a file that declares registrable constructs emits **E-WPX248 (warning)**: *"file declares endpoints; import it without braces to register them."* (Bare + named on the same file is legal and idempotent; the file ships once.)
- **Unreachable files:** any `.wpx` in the project (excluding dependencies) not reachable from `entry` emits **E-WPX249 (warning)** — a forgotten endpoint is reported, not silently absent.
- **Import position:** at the top of any file; **in the app entry, inside `plugin { }`** (03 §4.1's shape). Both are accepted; the compiler normalizes to top-of-file internally. Imports are only legal before other declarations of a file (no mid-file imports).
- **Registration order = import order, depth-first** starting from `entry` (document order, first occurrence wins for idempotent includes). **Output file order is sorted separately** for determinism (§3.5) — ordering of side effects must not depend on file names.
- **Resolution rules (D-42):**
  1. Explicit imports only — a file sees its own declarations + its imports; no implicit same-directory visibility.
  2. Names resolve to **top-level declarations of the target** (local path) or the target library's **`pub` declarations** (package ID).
  3. Unknown file / symbol / package = **E-WPX242**. Symbol exists but is not `pub` at a package boundary = **E-WPX245** (enforced now — §3.3).
  4. Import **cycles** = **E-WPX240**. Rationale (§3.7): with declaration-only modules and constant-only initializers, cycles would be *safe*, but they still make resolution and reading order-dependent; banning now is the strict side, and relaxing later is additive.
  5. One symbol table **per package**: duplicate top-level name inside one package = **E-WPX241**; the same name in **different** packages is legal (different namespaces) until both are imported into one file without aliases → **E-WPX241 (ambiguous import)** with hint `as`.

### 3.3 Namespaces and visibility (D-37, D-46)

- **The language namespace is per package (v0.2 — resolves the v0.1 contradiction):** 02 §4.9's *"declarations join the enclosing plugin namespace"* means *the package's namespace* — an artifact may contain several packages (app + libraries), each with its own symbol table, and imports bridge them. Within one package: duplicates = E-WPX241.
- **`pub` (from 04 D-24):** plugin-private is the default **inside the app**; a library's non-`pub` declarations are **invisible to consumers** — importing one by name = **E-WPX245, enforced now** (§4.2 exercises it). The app's own declarations are all visible to its own files (04 D-24) and none are exported (no one imports the app).
- **Fields** follow their type's visibility; a `pub` model exposes field access in v0.1; no per-field modifiers (04 D-25 standard).
- **Aliasing** exists precisely because two packages may each define `Student` (§3.2) — `import { Student as CoreStudent }`.
- **Artifact-global names (D-46):** these are shared by the whole build regardless of package and are checked at build: model `table:` names, `postType` slugs, block `namespace/name`, REST namespaces/paths (derived from the root slug + endpoint paths), admin menu slugs. Any collision = **E-WPX251**. (Symbol collisions stay E-WPX241 — v0.1 conflated the two.)

### 3.4 Dependencies, Composer hardening, lockfile (D-38, D-39, D-40, D-45)

**Three kinds (D-38):**

| Kind | v0.1 declaration | Build action | Runtime |
|---|---|---|---|
| **WPX library** | `{ path = "…" }` or `{ git = "…", tag = "…" }` | fetch/lock, **compile into** the artifact under its own slug namespace; enforce library rules (E-WPX250) | none |
| **Composer package** | `{ version = "…" }` (Composer's own semver — see note) | `composer install --no-scripts --no-interaction --no-plugins`, **namespace-rewrite** (`<ArtifactSlug>\Vendor\…`), `composer audit` recorded | generated autoload map |
| **WordPress plugin** | `[requires.plugins] slug = ">=8.0"` | nothing compiled; requirement gates (§3.6) | activation + load-time checks |

- **WPX library sources are exactly pinned in v0.1 (D-40):** path (integrity hash in the lock) or git + tag (commit SHA in the lock). **Semver ranges are deferred until the registry exists** — a range with no registry has nothing to pin. When ranges arrive, E-WPX243 gains the version-conflict meaning.
- **Composer's semver note:** Composer packages already have a registry (Packagist) — `version` here uses Composer's resolution as-is; it is *not* WPX's registry.
- **Namespace rewriting (D-38 — the real WP problem):** two active plugins vendoring the same library would fatal on duplicate classes. The build therefore rewrites the vendored namespace: `Symfony\Uid` → `StudentManager\Vendor\Symfony\Uid` (Strauss-style prefixing), the same per-artifact reasoning as 03 §3.6a's helpers. **Residual risk documented:** global *functions/constants* exported by a Composer package cannot always be rewritten — the build reports any such globals it detects as a warning, and the dependency is then a documented risk (S-3: warned, not pretended away).
- **Scripts disabled:** `--no-scripts` is mandatory (never execute arbitrary package scripts during a build). `--no-plugins` likewise. `composer audit` output is stored in the build summary; vulnerabilities = **build warning** in v0.1 (fail-policy deferred, §7).
- **`wpx.lock` (D-39):** records each WPX dependency's resolved commit/integrity **and the hash of `composer.lock`**. Both lockfiles are committed; the build verifies `composer.lock` is unmodified relative to `wpx.lock` and that pinned sources still hash-match. Mismatch = **E-WPX243** (v0.1 meaning: *locked source changed*). Deterministic builds: same locks ⇒ same dependency set and stable output (sorted).

### 3.5 PHP namespaces, global names, build output (D-41, D-43, D-46)

**One namespace rule (v0.2 — no root-vs-vendor split):** every package's PHP namespace is **its own slug, normalized**:

| WPX package | slug | PHP namespace |
|---|---|---|
| app `Student Manager` | `student-manager` | `StudentManager\…` |
| library `acme/student-core` | `student-core` | `StudentCore\…` |

- Package IDs (`owner/name`) never appear in PHP namespaces; **slug is the single rule** (v0.1's `Acme\StudentCore` differed — fixed).
- **Slug normalization (formal):** slug = lowercase `[a-z0-9]` segments separated by `-`; normalize by splitting on `-`, capitalizing each segment, joining. A segment beginning with a digit gets prefix `N` (`1x` → `N1x`; the whole class name still starts with a letter). Two slugs in one build that normalize identically (`a-1` and `a1` → both `A1`) = **E-WPX241 (namespace collision)**. `student-manager` reproduces 03's locked `StudentManager\WPX\Result` exactly.
- **Vendored helpers:** `<RootSlug>\WPX\Result`, `…\Decimal`, `…\Util` (`Util::same` from 04 §3.14) — emitted **once per artifact**, referenced by all compiled packages (03 §3.6a preserved; `Result` composes across package boundaries because it is one class).
- **Artifact-global registry (D-46):** the build collects every global name (table names, postTypes, blocks, REST paths, admin menus) → duplicates = **E-WPX251**, showing both declaring files.

**Build output (D-43):** `dist/<slug>/` is the **artifact directory** (a zip for delivery is produced at package time, not during the build):

```text
dist/student-manager/
  student-manager.php        ← bootstrap: header comment (incl. Requires Plugins, §3.6), guards, autoload
  wpx/vendor/{Result,Decimal,Util}.php
  vendor/…                   ← namespace-rewritten Composer libs
  src/…                      ← compiled PHP per package file
  wpx/autoload.php           ← sorted, deterministic map
  assets/                    ← empty in v0.1 (Phase 8)
```

### 3.6 Runtime requirements — two gates (D-44)

| Gate | When | Behavior |
|---|---|---|
| **Activation** | `register_activation_hook` (generated) | requirement check **first**; missing/incompatible required plugin → **activation blocked** with message (E-WPX247); then `dbDelta` (03 §4.2) |
| **Load** | `plugins_loaded` | re-check; missing → **skip all registration** (endpoints, hooks, models, admin, blocks), show an **admin notice** naming the plugin/requirement; the site keeps working, the plugin is visibly inert rather than fatal |

- **Native header:** when the declared minimum is **WordPress ≥ 6.5**, the build emits the core **`Requires Plugins:`** header (slugs only); the custom guard remains for **version constraints** (core's header has none) and for older WP. Both mechanisms may coexist — core's is the fast path, ours is the precise one.
- **Identity:** the key is the plugin **slug** (directory name); a value may also be an explicit `dir/file.php`. Resolution scans active plugins' main files: directory basename == slug **or** path == the explicit value.
- **Honest claim (replacing v0.1's "never half-working"):** *the plugin never fatals on a missing requirement; it either refuses activation or runs with registration skipped and a visible admin notice.* (Deactivating WooCommerce after activation lands in the second state — defined behavior, not a crash.)

### 3.7 Module-level initializers (D-47)

- **Module level holds declarations only:** types, functions, models, and **`const`/`let` initializers that are constant expressions** (literals and pure intrinsics over literals — `const MAX_PAGE = 100`, `const TAX = decimal("0.07")`). **No function calls, no model access, no environment reads at module level.** All runtime work lives in functions/endpoints/hooks. This is what makes the "declaration-only modules" premise true (and makes include order irrelevant — the reason cycles *could* be safe).
- **Cycles remain banned (E-WPX240)** — the strict side; permitting them later is additive.
- **Mutual model references:** 03's pattern references related rows **by id** (`Enrollment` holds `student: int`, `course: int`), which creates no import edge. If two models ever need each other's *types*, put them in **one file** (documented guidance) — that is cheaper than a cycle.

### 3.8 Error registry (E-WPX240–251)

| Code | Meaning | When |
|---|---|---|
| E-WPX240 | circular import | compile |
| E-WPX241 | duplicate symbol in a package / ambiguous import / namespace collision | compile/build |
| E-WPX242 | unresolved import (file, symbol, package, or dependency-internal path) | compile |
| E-WPX243 | lock/integrity mismatch (v0.1); version conflict once the registry exists | build |
| E-WPX244 | `wpx.toml` ↔ `header { }` mismatch (slug/version) | build |
| E-WPX245 | non-`pub` import across a package boundary (**enforced now**) | compile |
| E-WPX246 | not exactly one `plugin { }` in an app | compile |
| **E-WPX247** | required runtime plugin missing/incompatible | runtime (activation) |
| **E-WPX248** | named import of a file that declares registrable constructs | **warning** |
| **E-WPX249** | `.wpx` file unreachable from the entry graph | **warning** |
| **E-WPX250** | library contains a forbidden construct (endpoint/hook/filter/postType/admin_page/block/plugin/header; `storage: post_meta`) — **construct-level only**; registrations inside `unsafe php` are flagged by E-WPX258 (2.5 §3.11) | compile |
| **E-WPX251** | artifact-global name collision (table, postType, block, REST path, admin menu) | build |

03's 201/210–220 and 04's 230–236 are unaffected; 237–239 remain free.

---

## 4. Hand Walkthroughs

**4.1 Multi-file app (02 §4.9 shape, canonical imports):**

```rust
// plugin.wpx (entry)
plugin StudentManager {
    header { name: "Student Manager", slug: "student-manager", version: "0.1.0", … }
    import "endpoints/students.wpx"   // bare → registers the endpoint(s)
    import "blocks/student_card.wpx"  // bare → registers the block
}

// endpoints/students.wpx
import { Student } from "../models/student.wpx"   // named → binds only (no registration)
endpoint GET "/students" { … }

// models/student.wpx
model Student { storage: table; … }               // reached via the named import
```

- Registration order: entry → endpoints → blocks (import order, depth-first) ✓ · model included once ✓ · endpoint file declares no registrable constructs of its own beyond the endpoint it *is* — bare-imported by the entry ✓ (if the entry had *named*-imported it, E-WPX248 would warn) · no file unreachable ✓.

**4.2 Library + app — `pub`, alias, and E-WPX245 today:**

```rust
// library student-core (kind = "library", slug "student-core")
// src/student.wpx
pub model Student { storage: table; table: "core_students"; id: int { primary }; name: string { validate: required } }
model StudentAudit { storage: table; table: "core_student_audit"; … }   // NOT pub

// app (slug "student-manager")
// src/models/student.wpx
model Student { storage: table; table: "students"; id: int { primary }; … }   // app's own Student

// src/endpoints/core.wpx
import { Student as CoreStudent } from "acme/student-core"   // alias — both names coexist
import { Student } from "../models/student.wpx"

endpoint GET "/core-students" { permission: capability("edit_posts") … CoreStudent.all() … }
```

- Alias resolves the "two packages each define Student" collision ✓ (E-WPX241 only if both imported **without** alias).
- `Student` is `pub` → E-WPX245 satisfied ✓. `import { StudentAudit } from "acme/student-core"` → **E-WPX245 now** (not pub) ✓ (v0.1 deferred this — refusal corrected).
- `import { Student } from "acme/student-core/src/student.wpx"` → **E-WPX242** (dependency internals are private) ✓.
- Library declares no endpoint/block/postType ✓ E-WPX250 clean. Lifecycle: app's activation `dbDelta`s `students` **and** `core_students`; uninstall drops both iff app's `drop_on_uninstall: true` ✓ (D-48).
- Global names: `students` vs `core_students` distinct ✓; if the library had used `students` too → **E-WPX251**.

**4.3 Failure matrix:**

| Case | Result |
|---|---|
| `import models.student` (dotted) or `"models/student"` (no ext) | syntax error — canonical forms only (§3.2) |
| `import "acme/student-core"` (bare package) | E-WPX242 (libraries can't register) |
| Two files in one package declare `model Student` | E-WPX241 |
| Named import of a file declaring endpoints | **E-WPX248 warning** (+ no registration — must be bare-imported) |
| `src/legacy.wpx` never imported | **E-WPX249 warning** |
| Library declares `endpoint`/`hook`/`postType`/`block` | E-WPX250 |
| Library model uses `storage: post_meta` | E-WPX250 (needs `postType`, forbidden) |
| Library table `students` = app table `students` | E-WPX251 |
| `a.wpx` ↔ `b.wpx` import cycle | E-WPX240 |
| `wpx.lock` git commit ≠ resolved commit | E-WPX243 |
| Manifest slug ≠ header slug | E-WPX244 |
| WooCommerce missing at activation / deactivated later | activation blocked (E-WPX247) / registration skipped + notice (§3.6) |

---

## 5. Constraint Audit (01 §7 step 3 — design-level; untested marked)

| Constraint | Check | Verdict |
|---|---|---|
| **C1 Safety** | libraries cannot register surface (E-WPX250) — dependencies can't publish endpoints on your site · explicit imports, no implicit visibility · unreachable files warned · Composer scripts disabled, audit recorded, namespaces rewritten · missing runtime deps never fatal (skip + notice) · allowlists root-only | ✅ design / ⚠️ **untested** |
| **C2 Performance** | dependencies compile to plain namespaced PHP; one autoload map; one helper set per artifact; no runtime package resolution | ✅ design / ⚠️ **untested** |
| **C3 Power (never trapped)** | dependency internals are private by design, but escape hatches remain: `unsafe php` is available everywhere (reported in build output inside libraries), Composer libraries are vendored rather than replaced, and every library publishes a `pub` API · root-only allowlists extend the curated symbol lists | ✅ design / ⚠️ **untested** |
| **C4 Feasibility** | resolver over explicit imports, lockfile, namespace rewriter (existing Strauss technique), global-name registry — all conventional build work | ✅ design / ⚠️ **untested** |

---

## 6. Traceability (01 §7)

| Rule | Evidence | New? |
|---|---|---|
| App/library split (D-34) | 03 D-5 single-container rule (only implies one app); no prior evidence of library packages | **new** (flagged) |
| Both import forms → canonical only (D-36) | 03 §4.1, 02 §4.9 — **edited to canonical** (Appendix A) | normalization **new**, forms evidenced |
| Named import binds symbols | 02 §4.9 | ✅ evidenced |
| Package-ID import + alias | none — replaces leaked internal paths | **new** (flagged) |
| Per-package namespace | 02 §4.9 ("plugin namespace") reinterpreted per package | clarification (flagged) |
| `pub` boundary (D-37) | 04 D-24 (approved) | ✅ evidenced |
| `wpx.toml`, allowlists | 03 §2.12 | schema **new** |
| Helper names per artifact (D-41) | 03 §3.6a | ✅ evidenced |
| Composer rewrite + `--no-scripts` + audit | WP plugin reality; 03 §3.6a reasoning | **new** (flagged) |
| Runtime gates + WP 6.5 header (D-44) | WordPress 6.5 `Requires Plugins`; WP has no plugin package manager | **new** (flagged) |
| Lockfile (D-39) | NFR-01/04 context; reproducibility | **new** (flagged) |
| Constant-only module init (D-47) | module declaration premise implicit in 02/03 | **new** (flagged) |
| Error codes 240–251 | free after 03 (201/210–220), 04 (230–236) | **new** |

---

## 7. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| Registry + semver ranges + publishing/signing (arrive together, D-40) | post-v0.1 |
| Themes / mu-plugin container variants (02 OQ-4) | Phase 6 — 6.1 |
| JS/TS assets, `edit`, npm deps | Phase 8 (D-12) |
| CLI surface | Phase 9 |
| Field-level visibility | post-v0.1 (04 D-25 standard) |
| Audit-failure → build-failure policy | post-v0.1 (v0.1: record + warn) |
| Composer global functions/constants rewriting where impossible | documented risk §3.4 |
| Non-`pub` cross-package import enforcement drags (none — enforced now) | — |
| Nested catalogs/workspaces | post-v0.1 |

---

## 8. Acceptance Status (honest) + Verification

| Criterion | Status |
|---|---|
| App/library separation complete (contents, lifecycle, imports) | ✅ |
| Import model coherent (canonical only, disjoint registration, alias) | ✅ |
| Collisions at symbol **and** artifact-global levels | ✅ |
| Dependency kinds/sources/lockfile defined | ✅ |
| Every failure mode coded (240–251) | ✅ |
| Walkthroughs pass (§4: multi-file, library+app, failure matrix) | ✅ |
| Deferrals honest; doc edits listed (Appendix A) | ✅ |
| **Reviewed and approved by owner** | ✅ approved (Dec 2026) |
| Milestone 2.4 marked complete | ✅ |

**Citations checked for this round (reviewer request):**

| Claim | Check | Result |
|---|---|---|
| 03 §8: theme/mu-plugin deferral destination (Phase 6 — 6.1) | 03 §8 read | ✅ |
| 03 §3.6a: helpers namespaced `<Slug>\WPX\…` per plugin | 03 §3.6a read | ✅ |
| 02 §4.9: the extension-less import this doc normalized | 02 §4.9 read (now the canonical `"../models/student.wpx"` after Appendix A) | ✅ |
| 03 §4.1 both import forms | 03 §4.1 | ✅ |
| 02 §4.9 one namespace per plugin | 02 §4.9 | ✅ |

---

## Appendix A — Edits to approved docs (docs only, no language features added)

| Doc | Change | Reason |
|---|---|---|
| 02 §4.9 | `import { Student } from "models/student"` → `"../models/student.wpx"` | single canonical import spelling |
| 03 §4.1 | `import models.student` → `import "models/student.wpx"` | same |
| 03 §3.5 persistence table | added `instance.refresh(): Result<void>` | closes the gap flagged by 04 §4.4 |
| 03 header/§9 | v0.3.1, approved status, post-approval note | bookkeeping |
| 04 header/§8 | v0.2 approved status; §4.4 note updated (gap closed) | bookkeeping |

---

*Next: 2.5 Native Interoperability (consumes Composer vendoring/rewriting, D-33 whitelist adapters, `unsafe php` boundaries) → Phase 2 complete → Phase 3.*

*See also: [01](01-language-philosophy.md) · [02](02-syntax-exploration.md) · [03](03-syntax-design.md) · [04](04-type-system.md) · [../../PROGRESS.md](../../PROGRESS.md)*
