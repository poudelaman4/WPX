# WPX Language Specification — 3.6 Compatibility Rules

**Version:** 0.1 (Draft for Review)
**Phase:** 3 — Language Specification
**Status:** 🔨 Draft — awaiting review (Phase 3 drafts completed for later owner review; not approved)
**Base:** Style C (**Natural**) · **Governing docs:** `03-syntax-design.md` v0.3.3 (approved — header `requires`, lifecycle) · `05-packages-modules.md` v0.3 (approved — manifest, lockfile, runtime gates, registry versioning) · `06-native-interop.md` v0.2 (approved — generated registries per WP/PHP release) · **`01-formal-grammar.md` v0.3 (approved)** · **`02-semantics.md` v0.1 (approved — lifecycle §4.4; Appendix B errata)** · `03-type-rules.md` v0.1, `04-security-semantics.md` v0.1, `05-compilation-rules.md` v0.1 (drafts in review)

> **What this document is:** the **compatibility rules** of WPX v0.1 — the supported PHP/WordPress matrix (resolving pending decision **D-04**), how declared `requires` are checked, how the support window is maintained as upstream versions age, spec/compiler/versioning rules, backward-compatibility guarantees for user code, and schema/lockfile compatibility. External version facts were **checked against php.net and WordPress.org in December 2026** (§3); WPX's own claims remain untested until the Phase 10 matrix runs.
>
> **What it is not:** syntax/semantics/types/security/generation (**3.1–3.5**), the compiler's release process, or a promise about future WordPress/PHP versions beyond the maintenance policy in §5.

> **v0.1 draft note (decisions taken here, D-131…D-137, plus Phase 3 review fixes D-169/D-170):**
> 1. **Supported matrix:** PHP **8.3–8.5** × WordPress **≥ 6.5**, where a *pair* is supported only if WordPress core's own compatibility table marks that PHP version compatible with that WP version (D-131, D-169).
> 2. **Declared floors and E-WPX267 severity:** a project's `requires` must not go **below the generated code's technical minimum** (PHP 8.3, WP 6.5) — that is **E-WPX267 error**. Declaring a floor *above the tested ceiling* (PHP > 8.5, WP > 7.2) is **E-WPX267 warning** (untested), and a floor at/above the technical minimum but below a later support-window floor is also a **warning** (D-132, D-169). This supersedes the approved examples' `php ">=8.1"`.
> 3. **The window moves at spec majors:** the PHP floor follows the oldest branch still receiving upstream security fixes, and raising it (or the WP floor) is a **breaking change = spec major**, because it invalidates projects that were previously valid (D-133, D-169).
> 4. **Versioning:** the *specification* versions by semver; new **error** diagnostics only in majors, new **warnings** may appear in minors (with a deprecation path before they become errors); error codes never reused; 0.x may still break with a changelog (D-134, D-169). The *compiler* versions independently but declares the spec it implements; generated plugins carry PHP/WP floors only — **no compiler-version lock-in at runtime**.
> 5. **User-code compatibility:** valid-under-N stays valid under same-major N+1; breaking changes (including floor raises) are major-only with a migration guide (D-135).
> 6. **Data/tooling compatibility:** lockfiles record compiler + registry versions and migrate forward only; schema evolution on update stays deferred to Phase 6.4; multisite is unsupported in v0.1 — generated bootstrap **refuses activation** with a clear notice rather than running undefined (D-136, D-170).
> 7. **Honesty gate:** the matrix is *policy* until the Phase 10 test matrix (PHP branches × WP versions) actually passes — no "supported" claim is executed yet (D-137).
> 8. **WP 7.2 is the current tested WP ceiling** (released 8 Dec 2026; supports PHP 8.1–8.6). PHP 8.6 is *not* in the WPX matrix yet: it awaits a Phase 10 pass, not just WordPress's table (D-170, §5).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Define supported PHP/WordPress versions (D-04), the maintenance policy for that window, and the versioning/compatibility guarantees for the specification, user code, generated plugins, lockfiles, and schemas. |
| **Deliverables** | D-131…D-137 + D-169/D-170 · external facts (§3) · supported matrix (§4) · window maintenance (§5) · declared-requirements checking and E-WPX267 severities (§6) · spec/compiler versioning (§7) · user-code compatibility + deprecation (§8) · data/lockfile/multisite compatibility (§9) · test obligation (§10) · traceability (§11) · deferrals (§12) · acceptance (§13) · Appendix A |
| **Dependencies** | ✅ 03 v0.3.3 · ✅ 05 v0.3 · ✅ 06 v0.2 · ✅ 3.1 v0.3 · ✅ 3.2 v0.1 · 🔨 3.3–3.5 v0.1 (drafts) · **external:** php.net supported-versions/EOL pages; WordPress.org requirements + core PHP-compatibility handbook (checked Dec 2026) · **produces:** Phase 4.3 diagnostics (E-WPX267), Phase 10 compatibility testing |
| **Acceptance criteria** | ① D-04 resolved with a concrete matrix ② every external version fact is sourced and dated ③ window movement is rule-based, not ad-hoc, and floor raises are majors ④ versioning/compat guarantees are stated for spec, code, plugins, lockfiles, schemas ⑤ E-WPX267 severity distinguishes known-broken from untested ⑥ no claim exceeds what has been tested (nothing has) ⑦ citations by section ID; external sources named |
| **Testing** | External facts verified by **direct lookup** (§3, Dec 2026). WPX's matrix itself is **untested** — no compiler, plugin, or WP install exists until Phases 5/7/10. |

---

## 1. Scope: Decides vs Defers

**Decides now:** the v0.1 supported matrix and its pair rule (§4) · window maintenance/expiry rules (§5) · declared-`requires` checking incl. E-WPX267 (§6) · spec/compiler/registry/lockfile versioning (§7) · backward-compatibility guarantees and deprecation policy (§8) · schema/multisite compatibility stance (§9) · the test obligation behind any "supported" claim (§10).

**Defers:**

| Topic | Goes to |
|---|---|
| The actual test matrix execution (PHP × WP grid) | Phase 10 (policy here, §10) |
| Registry *contents* per WP/PHP release | Phase 6 (06 §3.5 process) |
| Schema migration machinery | Phase 6.4 |
| Multisite support | post-v0.1 (only after a reviewed decision) |
| JS/TS target compatibility | Phase 8 (D-12) |
| Compiler release cadence/process | Phase 4/9 |

---

## 2. Decision Log — D-131 … D-137, D-169, D-170

| ID | Decision | Chosen | Where |
|----|----------|--------|-------|
| D-131 | Supported matrix (D-04) | **PHP 8.3–8.5, WordPress ≥ 6.5; a (WP, PHP) pair is supported iff WP core's compatibility table lists that PHP for that WP** (D-169 raises the floor from the v0.1 draft's 8.2/6.4) | §4 |
| D-132 | Declared requirements | **below the generated code's technical minimum (PHP 8.3, WP 6.5) ⇒ E-WPX267 error; above the tested ceiling or below a later support-window floor ⇒ E-WPX267 warning** | §6 |
| D-133 | Window maintenance | **floor = oldest PHP branch with upstream security support; a floor raise is a spec major (breaking); a branch exits ≥ 3 months after upstream EOL; new branches enter after WP compat + WPX matrix pass** | §5 |
| D-134 | Versioning | **spec semver (new errors majors-only, new warnings may be minors, 0.x may break with changelog); compiler semver declares its spec; generated plugins pin PHP/WP floors only** | §7 |
| D-135 | User-code compatibility | **valid-under-N ⇒ valid within same major; deprecation warns ≥ 1 minor before major-removal; floor raises are majors** | §8 |
| D-136 | Data/tooling compatibility | **lockfiles migrate forward only (record compiler+registry versions); schema change on update deferred (6.4); multisite unsupported and activation-refusing** | §9 |
| D-137 | Test obligation | **"supported" = policy + a green Phase 10 matrix; until then every cell is a target, marked untested** | §10 |
| D-169 | Floors and E-WPX267 severity | **matrix floor PHP 8.3 / WP 6.5 (exactly the supported intersection); E-WPX267 is an error only below the generated code's technical minimum, a warning above the tested ceiling or below a moved support-window floor; floor raises are spec majors** | §4–§7 |
| D-170 | Current upstream facts + multisite | **WP 7.2 (8 Dec 2026) is the tested WP ceiling and supports PHP 8.6; PHP 8.6 stays out of the matrix pending a Phase 10 pass; `Requires Plugins:` is always emitted (floor ≥ 6.5); multisite activation is refused with a notice** | §3–§5, §9, §11 |

**Cost classification:** the matrix and pair rule (D-131/D-132) are **locked for v0.1** — generated headers/gates depend on them. The maintenance *rules* (D-133) are policy that binds future spec revisions. Versioning mechanics (D-134–D-136) are **formalization** of 05's lockfile/registry decisions.

---

## 3. External Facts (checked December 2026)

Sources: php.net *Supported Versions* / *End of Life* pages; WordPress.org *Requirements* page and the Make WordPress Core *PHP Compatibility and WordPress Versions* handbook table. Checked December 2026; facts below are as of that date and will age (§5 exists because of that).

**PHP branches** (2 years active support + 2 years security-only; each branch ends 31 Dec):

| Branch | Released | Security support until | Status (Dec 2026) |
|---|---|---|---|
| 8.1 | Nov 2021 | 31 Dec 2025 | **end-of-life** (last release 8.1.34) |
| 8.2 | 8 Dec 2022 | 31 Dec 2026 | security-only; **EOL at the end of Dec 2026** (weeks away) |
| 8.3 | 23 Nov 2023 | 31 Dec 2027 | security-only — **WPX floor** (WordPress.org's recommended minimum) |
| 8.4 | 21 Nov 2024 | 31 Dec 2028 | security-only (active support ended 31 Dec 2026) |
| 8.5 | 20 Nov 2025 | 31 Dec 2029 | active |
| 8.6 | 19 Nov 2026 | 31 Dec 2030 | active; **supported by WP 7.2 but not yet in the WPX matrix** (awaits Phase 10, §5/§10) |

**WordPress**: latest stable **7.2, released 8 Dec 2026** (7.1.5, 18 Nov 2026, was the prior release). WP 7.2 supports PHP **8.1–8.6**; WP.org *recommends* PHP 8.3+ (legacy floor 7.4 on EOL branches). WP core's compatibility table (✓ = compatible); columns below 8.1 are omitted, with 7.4/8.1 shown only to anchor the WP minimum:

| WP | PHP 7.4 | 8.1 | 8.2 | 8.3 | 8.4 | 8.5 | 8.6 |
|---|---|---|---|---|---|---|---|
| 6.5 | ✓ | ✓ | ✓ | ✓ | — | — | — |
| 6.6 | ✓ | ✓ | ✓ | ✓ | — | — | — |
| 6.7 | ✓ | ✓ | ✓ | ✓ | ✓ | — | — |
| 6.8 | ✓ | ✓ | ✓ | ✓ | ✓ | — | — |
| 6.9 | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| 7.0 / 7.1 | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| 7.2 | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |

(7.2 dropped PHP 7.2/7.3 already at 7.0; its minimum is 7.4. WP 7.2's PHP 8.6 column is new; WPX does not adopt 8.6 until §10 passes.)

**The supported set is the rectangle PHP 8.3–8.5 × WP ≥ 6.5 restricted by the pair rule**: WP 6.5–6.6 only with PHP 8.3; 6.7–6.8 with 8.3–8.4; 6.9+ with 8.3–8.5. PHP 8.2 appears in every row but is excluded on EOL grounds (§4); PHP 8.6 is excluded pending a matrix pass (WP 7.2 lists it).

---

## 4. The Supported Matrix (D-131, D-169)

**WPX v0.1 supports: PHP 8.3, 8.4, 8.5 × WordPress ≥ 6.5, restricted to pairs WordPress core itself declares compatible** (§3 table). This is exactly the intersection of (a) PHP branches still in security support on the v0.1 timeframe and (b) the PHP versions each WP line lists as compatible. Concretely at v0.1 release:

- WP 6.5–6.6 run on PHP **8.3** (core does not list 8.4/8.5 for those lines).
- WP 6.7–6.8 run on PHP **8.3–8.4**.
- WP 6.9–7.2 run on PHP **8.3–8.5**.
- PHP **8.6** is *not* supported yet even though WP 7.2 lists it: it enters only when §10's matrix passes for it (§5).
- WP **> 7.2** is untested (a warning, not an error — §6); newer WP joins the matrix at a later revision when its compat row is published and tested.

**Why these floors.** The PHP floor is **8.3** — the oldest branch that is both in upstream security support for the whole v0.1 window and WordPress.org's recommended minimum; PHP 8.2 reaches EOL on **31 Dec 2026**, weeks after this revision, so anchoring v0.1 there would expire immediately. The WP floor is **6.5** — the oldest WP line whose compatibility rows cover PHP 8.3 and which natively supports `Requires Plugins:` (so the generated header is always honest). The earlier draft's 8.2/6.4 rectangle was the supported set *as of late 2026*; the owner's review chose the durable floor (D-169), trading a few weeks of 8.2 coverage for a window that does not need a major to fix.

A generated plugin's header declares its project's own floors (`Requires PHP:` / `Requires at least:`); **support** is a property of the *host pair*, and the runtime gates (05 §3.6, 3.5 §3) enforce the project floors, not this matrix. Running on a pair outside the matrix (e.g. WP 6.5 + PHP 8.4, or PHP 8.6 before adoption) is *unsupported* — it may work, WPX makes no claim.

**`Requires Plugins:` is unconditional.** Because the WP floor is 6.5 and that header requires WP 6.5, every generated plugin emits it; there is no dual path or "only if ≥ 6.5" conditional (3.5 §3; D-170). A project that declares a *higher* WP floor still gets the same header.

## 5. Window Maintenance (D-133, D-169)

The matrix is maintained by rule at each specification revision:

- **Floor movement:** the PHP minimum is the oldest branch still within upstream security support *and* listed compatible by some supported WP. A branch **exits** at the first spec revision published ≥ 3 months after its upstream EOL (grace period for hosts to upgrade). First scheduled movement: **PHP 8.3 exits** (EOL 31 Dec 2027) → floor becomes 8.4 at the first revision on/after ~31 Mar 2028. The v0.1 floor is 8.3 (§4); PHP 8.2 is already excluded because its EOL (31 Dec 2026) falls within the v0.1 window.
- **Floor raises are spec majors.** Removing a runtime from the supported set makes previously-valid projects (`requires: php ">=8.3"`) invalid; that is a breaking change and ships only in a **major** (§7), with a migration note. (The earlier draft said "minor"; corrected by D-169 — a floor raise cannot be additive.)
- **Ceiling movement:** a new PHP branch **enters** only when (i) WordPress's compat table lists it for a supported WP, and (ii) WPX's Phase 10 matrix passes on it (§10). PHP 8.6 satisfies (i) via WP 7.2 but not yet (ii); it stays a **target**, not a supported branch. A ceiling *addition* is additive (minor) — nothing previously valid stops working.
- **WordPress floor:** rises only in a spec **major** (same reasoning), and only when the oldest supported WP line leaves WordPress's own security support — the WPX floor never names a WP line that WP itself has dropped from security maintenance.
- Every movement is recorded with a changelog entry; projects pinned below a raised floor get E-WPX267 with an upgrade hint (§6), never a silent failure.

**Diagnostic compatibility:** a spec **minor** may introduce new *warnings* (including E-WPX267 appearing where it was silent), but a **new error severity is a major**. In 0.x, breaking changes are still permitted but must be called out in the changelog and bump the minor (`0.1 → 0.2` may break; `1.0` onward follows the strict rule).

## 6. Declared Requirements Checking (D-132, D-169)

At build time the compiler checks the root header's `requires` (3.2 §4.4 required entries) against the **technical minimum** of the generated code (PHP 8.3, WordPress 6.5) and the **tested ceiling** (PHP 8.5, WordPress 7.2). Severity is graded — the build fails only when the declaration would claim support on a runtime the generated code cannot run on:

| Declaration | Verdict |
|---|---|
| `php ">=8.3"` … `">=8.5"` (within the matrix) | ✅ |
| `php ">=8.2"` or lower | **E-WPX267 error** — below the generated code's technical minimum; the build targets PHP 8.3 as its baseline and will not claim a plugin runs on 8.2 |
| `php ">=8.6"` or higher (above the tested ceiling) | **E-WPX267 warning** — untested, likely fine, but no claim; the build proceeds |
| `wordpress ">=6.5"` … `">=7.2"` | ✅ |
| `wordpress "<6.5"` | **E-WPX267 error** — below the technical minimum (and below `Requires Plugins:` support) |
| `wordpress ">=7.3"` (above the tested ceiling) | **E-WPX267 warning** — untested; build proceeds |

A project that declares a floor *below a later support-window floor* (e.g. after a future major raises the floor to 8.4, a project still declaring `php ">=8.3"`) also gets a **warning**, not an error: the code still runs on 8.3, but 8.3 is out of the supported window and the project should move. This is why the check has two reference points — the generated code's minimum (correctness) and the spec's support window (policy). Only the first is an error.

E-WPX267's **error** form means the project declares a host WPX v0.1 cannot run on; building anyway would generate a plugin whose own header lies about its floor. The **warning** form records an untested/unsupported-but-plausible host and appears in the build summary (S-3/S-4). The runtime gates (05 §3.6) remain the enforcement at *install* time against the project's declared floors; this check is about the floors being *declarable* at all. (Appendix A.1; 3.5 §3.)

## 7. Versioning (D-134, D-169)

Three versioned artifacts, kept distinct:

| Artifact | Scheme | Rule |
|---|---|---|
| **Language Specification** (this document set, `WPX Language Specification v0.1` = Phase 3) | semver `major.minor` | minor = additive (new **warnings** in free ranges, clarifications, ceiling additions per §5); major = any breaking change to syntax/semantics/types/security/generation **or a floor raise** (§5) **or a new error severity**. **Error codes are never reused or redefined**; retired codes stay retired (precedent: E-WPX113, 3.1). In **0.x**, breaking changes are allowed in a minor bump but must be in the changelog; from 1.0 the strict rule applies |
| **Compiler / toolchain** | semver `major.minor.patch`, independent | each release declares the spec version it implements; patch = fixes only, minor = additive features within its spec major, major follows the spec major |
| **Registries** (wp/PHP symbols, core capabilities — 06) | versioned per upstream WP/PHP release, pinned by the lockfile | a compiler release names the registry versions it ships; projects pin via `wpx.lock` (05 §3.4) |

**Generated plugins pin no compiler version.** The header carries PHP/WP floors only (3.5 §3); a plugin built by WPX compiler 1.x runs without WPX present, and upgrading the *compiler* never requires touching deployed plugins. Rebuilding with a newer compiler re-targets the then-current matrix (§4) — that is the migration path (§8).

## 8. Backward Compatibility for User Code (D-135, D-169)

- **Additive guarantee:** a program valid under spec `N.(m)` remains valid — and keeps its meaning, error codes included — under `N.(m+1)`. New *warnings* may appear in a minor (they do not reject a previously valid program); new *errors* arrive only in a major. New surface (if any) arrives only by reviewed decision in the owning milestone, per project process.
- **Breaking changes are major-only** and ship with a migration guide (what changed, the mechanical rewrite, new codes allocated). Breaking shapes include: constructor field reordering (04 §3.7), narrowing/coercion changes, serialization changes, **and any supported-floor raise** (§5 — a project declared valid under the old floor is no longer valid under the new one).
- **Deprecation:** a construct/feature slated for removal warns (its diagnostic code, where one exists) for **at least one minor release** before removal in the next major. Formatter canonicalization (e.g. `validate` spelling, 3.2 D-88) is never a breaking change and never a deprecation.
- **Warnings are not forever:** a warning introduced in a minor may become an error only in a major (with the deprecation window above), except `strict_capabilities`-style project opt-ins (3.4 §4.3) which are errors only when the project asks for them.
- **0.x caveat:** before 1.0 the guarantees above are best-effort; a 0.x minor may break, with the changelog naming the break and the migration. No stability is promised beyond what the changelog states.

## 9. Data and Tooling Compatibility (D-136, D-170)

- **Lockfiles** (`wpx.lock`, 05 §3.4) record: WPX spec version, compiler version, registry versions, and resolved dependency versions. A newer compiler **migrates** an older lockfile forward (and says so); an older compiler **refuses** a newer lockfile rather than guessing. Lockfile format changes are additive-within-major where possible.
- **Schemas:** activation runs idempotent `dbDelta` (3.5 §10.1); **plugin updates do not migrate schema** in v0.1 (03 §4.2; machinery is Phase 6.4). Consequence stated plainly: changing a model after launch is unsupported until 6.4 — the compatibility promise is "your tables survive updates untouched", not "your schema evolves". `drop_on_uninstall` (root header only, default `false`) governs teardown (3.2 §4.4).
- **Multisite:** unsupported in v0.1. Generated code does not declare network activation, and the generated **bootstrap refuses activation on a multisite install** with a clear notice (it detects `is_multisite()`, does not register anything, and shows "WPX v0.1 does not support multisite" — 3.5 §3) rather than running with undefined behaviour. Adoption requires a reviewed decision + matrix extension (§10), not a per-project flag.
- **Dependency pins** (`{path}` / `{git, tag}` from 05) are unchanged by this document; a dependency's own spec-major must match the root's (a library built for spec `N` is imported only by spec `N` roots — mismatch is a build error in the 05 §3.8 family).

## 10. The Test Obligation (D-137, D-170)

"Supported" in §4 is a **policy claim**, not a measurement. It becomes true cell-by-cell when the Phase 10 compatibility matrix — generated capstone + reference examples built and executed across **{PHP 8.3, 8.4, 8.5} × {WP 6.5 … 7.2}**, restricted to pairs WP core lists compatible — passes. Until then, §4's cells are *targets*, and every WPX document's "untested" markings (3.1–3.5 acceptance tables) stand. A cell that fails Phase 10 testing is **removed from §4's matrix at the next spec revision** (§5) rather than documented around; a cell that passes is marked green here (none have).

A separate, much weaker check *was* performed for Phase 3 review: **every PHP function/class and WordPress function the specification names was looked up in the PHP 8.3.37 binary and the WordPress 7.2 source** (§10.1). That proves the names are spelled correctly and exist in the target versions; it proves nothing about behaviour. It is recorded so the distinction between "the symbol exists" and "the generated code works" is explicit.

### 10.1 Verification performed (Phase 3 review, Dec 2026)

**Symbol existence — repeatable.** `tools/verify-symbols.ps1` curates every PHP/WordPress symbol named in 3.1–3.6 (functions, constants, classes/interfaces, WP classes, `WP_Error`/`WP_REST_Request`/`wpdb` methods, `wpdb::$insert_id`) and checks each against the PHP binary's own tables and the WordPress source tree. Run from the repo root:

```powershell
powershell -ExecutionPolicy Bypass -File tools/verify-symbols.ps1
```

Recorded result on **PHP 8.3.37** and **WordPress 7.2** (8 Dec 2026): **65 checks, 0 failures** — every curated PHP function (`trim`, `strip_tags`, `strlen`, `mb_strlen`, `mb_substr`, `mb_strtolower`, `mb_strtoupper`, `filter_var`, `intdiv`, `max`, `min`, `count`, `floor`, `error_log`, `is_scalar`, `is_array`, `is_string`), constant (`FILTER_VALIDATE_EMAIL`), class (`RuntimeException`, `TypeError`, `DivisionByZeroError`, `Error`, `Exception`, `Throwable`, `DateTimeImmutable`), WP function (25, including the rejected `check_admin_referer`/`check_ajax_referer`), WP class (`WP_Error`, `WP_REST_Request`, `wpdb`), and WP method/property exists. The script exits non-zero on any miss, so the check is reproducible rather than asserted.

What this establishes: **the names exist and are spelled correctly in the declared targets** (so the matrix's inner cells are not naming errors). What it does **not** establish: that the functions are called correctly, that the generated PHP compiles, or that a plugin runs. Those remain Phase 5/10 obligations.

**Citation spot-checks — four, verified independently against the cited text (not the citing document):**

| Citation in a draft | Checked against | Finding |
|---|---|---|
| 3.3 §11.6 / 3.5 §8 → **3.2 §8.3(ii)** ("`?` is legal in an endpoint body") | 3.2 §8.3 | ✅ §8.3 states `?` is legal in (i) a `Result<T>` function and (ii) an endpoint body; everywhere else E-WPX220. The endpoint `?` in 3.3 §17.5 is therefore legal. |
| 3.5 §8 step 1 / §14 → **3.2 §10.3** ("path parameters bind immutable `string`, percent-decoded by WP") | 3.2 §10.3 | ✅ §10.3 binds an immutable `string` local, states WP percent-decodes before WPX sees it, and requires explicit `int(id)` conversion. 3.5's `get_url_params()` + `(string)` + `int(...)` generation matches. |
| 3.5 §3 → **3.2 §4.3** ("registrations run depth-first in import order, declaration order within a file") | 3.2 §4.3 | ✅ §4.3 lists depth-first import order, declaration order, "output file order must not infer registration order." 3.5's WP-action mapping preserves exactly this within each action. |
| 3.4 §9.2 / 3.5 §11 → **3.1 v0.3 §5.5** ("block grammar accepts `permission_entry`") | 3.1 §5.5 + §7.1.13 | ✅ `block_item` includes `permission_entry` (`permission: public` or `capability(...)`); the accepted block example declares `permission: public`. The policy (E-WPX201 when absent) is 3.4 §9.2, not the grammar. |

No citation was adjusted as a result; the four sampled claims match their sources (three into 3.2, one into 3.1). Sampling four is a spot-check, **not** a proof that every citation in 3.3–3.6 is correct.

---

## 11. Traceability

| Compatibility rule | Source |
|---|---|
| `requires` header entries; required header content | 03 §4.1; 3.2 §4.4 (E-WPX226) |
| `Requires Plugins:` always emitted (WP floor ≥ 6.5); two runtime gates | 05 §3.6; 3.5 §3; **D-118/D-170** |
| Lockfile contents/update discipline; dependency pins | 05 §§3.1/3.4 |
| Registries generated + versioned per WP/PHP release | 06 §3.4/§3.5; 03 D-13 |
| Core capability list versioned per supported WP | 03 D-13.1; 3.4 §4.2 |
| dbDelta-only schema story; updates don't migrate; drop-on-uninstall | 03 §4.2/§4.8; 3.2 §4.4 |
| Multisite deferred; activation refused with a notice | 03 §4.2; 3.5 §3 (**D-170**) |
| Formatter canonicalization is not breaking | 3.2 D-88 |
| Constructor reorder is breaking | 04 §3.7 |
| Matrix facts (PHP branches, WP 7.2 compat table) | php.net + WordPress.org, checked Dec 2026 (§3) — **external, dated** |
| Supported matrix 8.3–8.5 × WP ≥ 6.5 | **D-131/D-169** (this document) |
| E-WPX267 severity split | **D-132/D-169** (this document) |
| Floor raises are majors; new errors majors-only | **D-133/D-134/D-169** (this document) |
| Symbol-existence script + citation spot-checks | `tools/verify-symbols.ps1`; §10.1 |

---

## 12. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| Executing the §10 matrix (any cell actually tested) | Phase 10 (needs Phase 5 compiler first) |
| PHP 8.6 adoption (WP 7.2 already lists it) | next spec revision after a Phase 10 pass (§5) |
| WordPress > 7.2 adoption | next spec revision after its compat row + Phase 10 |
| Registry contents per release | Phase 6 |
| Schema migration machinery + `updated_at` automation | Phase 6.4 |
| Multisite (activation is refused in v0.1) | post-v0.1, reviewed decision required |
| JS/TS target compatibility | Phase 8 |
| Spec-major upgrade guide for `v0.1 → v1.0` | at the 1.0 milestone (Phase 10) |
| Deprecation-warning presentation | Phase 4.3 diagnostics |
| Full citation audit (only four spot-checked) | Phase 4.3 / owner review |

---

## 13. Acceptance Status (honest)

| Criterion | Status |
|---|---|
| D-04 resolved (concrete supported matrix, 8.3–8.5 × WP ≥ 6.5) | ✅ |
| External facts sourced and dated (Dec 2026, incl. WP 7.2) | ✅ |
| Window maintenance rules (floor/ceiling/first move; floor raises are majors) | ✅ |
| Declared-requirements checking (E-WPX267 error/warning split) | ✅ |
| Spec/compiler/registry/lockfile versioning (minor warnings vs major errors) | ✅ |
| User-code compatibility + deprecation policy | ✅ |
| Schema/multisite stance (activation refused with a notice) | ✅ |
| Test obligation stated; no support claim overstated | ✅ |
| Symbol existence checked by a repeatable script (65/65) | ✅ (existence only) |
| Three citations spot-checked against 3.1/3.2 | ✅ (four sampled: 3 into 3.2, 1 into 3.1; not a full audit) |
| Cited by section ID; external sources named | ✅ |
| No new language surface | ✅ |
| Matrix executed on real WordPress/PHP | ❌ **untested** until Phase 10 — no compiler exists |
| Reviewed and approved by owner | ❌ not yet (owner reviewing Phase 3 later) |
| Milestone 3.6 marked complete | ❌ not until approval |

---

## Appendix A — Issues found in approved docs (recorded, resolved here)

1. **The approved header examples declare `php ">=8.1"`** (03 §4.1 and downstream). PHP 8.1 is end-of-life (31 Dec 2025) and below the technical minimum; under §6 those examples are **E-WPX267 error**. The floor decision (D-131/D-169) supersedes the example value; the *construct* (`requires: php "…"`) is unchanged. This is a deliberate breaking change from the illustrative examples, recorded here for the owner.
2. **WordPress's own floor (PHP 7.4) is far below WPX's.** WP still *runs* on EOL PHP branches; WPX v0.1 deliberately does not claim them. A project needing PHP 7.4 hosts is out of matrix; §5 only ever moves the floor *up* with EOL. The earlier draft's 8.2 floor was also dropped because 8.2 leaves security support on 31 Dec 2026, weeks after this revision — anchoring v0.1 there would be stale on arrival (D-169).
3. **PHP 8.6 vs WordPress:** 8.6 shipped 19 Nov 2026 and WP 7.2 (8 Dec 2026) lists it, but WPX has not run its Phase 10 matrix on it. §4/§5 follow *tested* support, not a release date or another project's table; 8.6 is a target until a matrix pass.
4. **`Requires Plugins:` is now unconditional.** The v0.1 draft emitted it only when the WP minimum was ≥ 6.5, a dual path that existed because the WP floor was 6.4. With the floor at 6.5 (§4) the header is always legal and always emitted; the custom load gate remains for the project's *own* declared floors, not the matrix. This removes a conditional from 3.5 §3 (D-170).
5. **E-WPX267 had one severity; it needed two.** A single "outside the matrix ⇒ error" rule would have rejected a project that declares `php ">=8.6"` or `wordpress ">=7.3"` — untested but not known-broken. D-169 splits: **below the technical minimum = error** (the generated code cannot run), **above the tested ceiling or below a moved support-window floor = warning**. The build still records the warning.
6. **Floor raises were called "minor" in the v0.1 draft.** That contradicted §8's own additive guarantee: a project valid under `php ">=8.3"` stops being valid when the floor becomes 8.4, which is breaking. D-169 makes floor raises **majors**. New *warnings* may still appear in minors; new *error* severities may not.
7. **Multisite was "undefined"; now it is refused.** Undefined behaviour on a multisite install is worse than a clear refusal. §9 + 3.5 §3 generate an activation-time `is_multisite()` check that deactivates with a notice. This is a generation behaviour, not a language surface.
8. **A garbled sentence was found and replaced.** The v0.1 draft's WP-floor rationale ("the oldest WP line whose compat row includes only security-supported PHP branches at the top of its range") did not parse or follow from §3; §4 now states the rationale plainly (oldest WP line covering PHP 8.3 and native `Requires Plugins:`).
9. **No WPX version exists yet to be compatible with.** §7–§9 are forward policy binding future revisions; the first *executed* compatibility claim of any kind arrives with Phase 5's first generated plugin (Phase 10 matrix thereafter).
10. **Verification is existence, not behaviour.** The 65/65 symbol check and four citation spot-checks (§10.1) are the only executed checks in this milestone. They do not compile or run generated code, and four citations are not a full audit; both limits are stated where the results are recorded.

---

*Phase 3 set: 3.1 ✅ approved (v0.3 block-permission amendment) · 3.2 ✅ approved (Appendix B errata) · 3.3–3.6 🔨 drafted, review fixes applied (D-156…D-170), **awaiting owner approval**. The WPX Language Specification v0.1 is reached only when 3.3–3.6 are approved (spec index rule).*
