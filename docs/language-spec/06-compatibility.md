# WPX Language Specification — 3.6 Compatibility Rules

**Version:** 0.1 (Draft for Review)
**Phase:** 3 — Language Specification
**Status:** 🔨 Draft — awaiting review (Phase 3 drafts completed for later owner review; not approved)
**Base:** Style C (**Natural**) · **Governing docs:** `03-syntax-design.md` v0.3.3 (approved — header `requires`, lifecycle) · `05-packages-modules.md` v0.3 (approved — manifest, lockfile, runtime gates, registry versioning) · `06-native-interop.md` v0.2 (approved — generated registries per WP/PHP release) · **`01-formal-grammar.md` v0.2 (approved)** · **`02-semantics.md` v0.1 (approved — lifecycle §4.4)** · `03-type-rules.md` v0.1, `04-security-semantics.md` v0.1, `05-compilation-rules.md` v0.1 (drafts in review)

> **What this document is:** the **compatibility rules** of WPX v0.1 — the supported PHP/WordPress matrix (resolving pending decision **D-04**), how declared `requires` are checked, how the support window is maintained as upstream versions age, spec/compiler/versioning rules, backward-compatibility guarantees for user code, and schema/lockfile compatibility. External version facts were **checked against php.net and WordPress.org in December 2026** (§3); WPX's own claims remain untested until the Phase 10 matrix runs.
>
> **What it is not:** syntax/semantics/types/security/generation (**3.1–3.5**), the compiler's release process, or a promise about future WordPress/PHP versions beyond the maintenance policy in §5.

> **v0.1 draft note (decisions taken here, D-131…D-137):**
> 1. **Supported matrix:** PHP **8.2–8.5** × WordPress **≥ 6.4**, where a *pair* is supported only if WordPress core's own compatibility table marks that PHP version compatible with that WP version (D-131).
> 2. **Declared floors:** a project's `requires` must sit **inside** the matrix — PHP minimum below 8.2 or above 8.5, or WP minimum below 6.4, is **E-WPX267** (D-132). (This supersedes the approved examples' `php ">=8.1"` — PHP 8.1 reached end-of-life on 31 Dec 2025.)
> 3. **The window moves on a schedule:** the PHP floor follows the oldest branch still receiving upstream security fixes; PHP 8.2 (security support ends 31 Dec 2026) leaves the supported set at the first spec revision ≥ 3 months after its EOL (D-133).
> 4. **Versioning:** the *specification* versions by semver (additive minors, breaking majors; error codes never reused); the *compiler* versions independently but declares the spec it implements; generated plugins carry PHP/WP floors only — **no compiler-version lock-in at runtime** (D-134).
> 5. **User-code compatibility:** valid-under-N stays valid under N+1; deprecations warn for ≥ 1 minor before removal in a major (D-135).
> 6. **Data/tooling compatibility:** lockfiles record compiler + registry versions and migrate forward only; schema evolution on update stays deferred to Phase 6.4; multisite is unsupported in v0.1 (D-136).
> 7. **Honesty gate:** the matrix is *policy* until the Phase 10 test matrix (PHP branches × WP versions) actually passes — no "supported" claim is executed yet (D-137).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Define supported PHP/WordPress versions (D-04), the maintenance policy for that window, and the versioning/compatibility guarantees for the specification, user code, generated plugins, lockfiles, and schemas. |
| **Deliverables** | D-131…D-137 · external facts (§3) · supported matrix (§4) · window maintenance (§5) · declared-requirements checking (§6) · spec/compiler versioning (§7) · user-code compatibility + deprecation (§8) · data/lockfile compatibility (§9) · test obligation (§10) · traceability (§11) · deferrals (§12) · acceptance (§13) · Appendix A |
| **Dependencies** | ✅ 03 v0.3.3 · ✅ 05 v0.3 · ✅ 06 v0.2 · ✅ 3.1 v0.2 · ✅ 3.2 v0.1 · 🔨 3.3–3.5 v0.1 (drafts) · **external:** php.net supported-versions/EOL pages; WordPress.org requirements + core PHP-compatibility handbook (checked Dec 2026) · **produces:** Phase 4.3 diagnostics (E-WPX267), Phase 10 compatibility testing |
| **Acceptance criteria** | ① D-04 resolved with a concrete matrix ② every external version fact is sourced and dated ③ window movement is rule-based, not ad-hoc ④ versioning/compat guarantees are stated for spec, code, plugins, lockfiles, schemas ⑤ no claim exceeds what has been tested (nothing has) ⑥ citations by section ID; external sources named |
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

## 2. Decision Log — D-131 … D-137

| ID | Decision | Chosen | Where |
|----|----------|--------|-------|
| D-131 | Supported matrix (D-04) | **PHP 8.2–8.5, WordPress ≥ 6.4; a (WP, PHP) pair is supported iff WP core's compatibility table lists that PHP for that WP** | §4 |
| D-132 | Declared requirements | **header `requires` floors must lie inside the matrix (php ≥ 8.2 and ≤ 8.5-entry, wp ≥ 6.4); outside ⇒ E-WPX267** | §6 |
| D-133 | Window maintenance | **floor = oldest PHP branch with upstream security support; a branch exits ≥ 3 months after upstream EOL at a spec revision; new branches enter after WP compat + WPX matrix pass** | §5 |
| D-134 | Versioning | **spec semver (additive minor / breaking major, codes never reused); compiler semver declares its spec; generated plugins pin PHP/WP floors only** | §7 |
| D-135 | User-code compatibility | **valid-under-N ⇒ valid-under-N+1; deprecation warns ≥ 1 minor before major-removal** | §8 |
| D-136 | Data/tooling compatibility | **lockfiles migrate forward only (record compiler+registry versions); schema change on update deferred (6.4); multisite unsupported** | §9 |
| D-137 | Test obligation | **"supported" = policy + a green Phase 10 matrix; until then every cell is a target, marked untested** | §10 |

**Cost classification:** the matrix and pair rule (D-131/D-132) are **locked for v0.1** — generated headers/gates depend on them. The maintenance *rules* (D-133) are policy that binds future spec revisions. Versioning mechanics (D-134–D-136) are **formalization** of 05's lockfile/registry decisions.

---

## 3. External Facts (checked December 2026)

Sources: php.net *Supported Versions* / *End of Life* pages; WordPress.org *Requirements* page and the Make WordPress Core *PHP Compatibility and WordPress Versions* handbook table. Checked December 2026; facts below are as of that date and will age (§5 exists because of that).

**PHP branches** (2 years active support + 2 years security-only; each branch ends 31 Dec):

| Branch | Released | Security support until | Status (Dec 2026) |
|---|---|---|---|
| 8.1 | Nov 2021 | 31 Dec 2025 | **end-of-life** (last release 8.1.34) |
| 8.2 | 8 Dec 2022 | 31 Dec 2026 | security-only; EOL imminent |
| 8.3 | 23 Nov 2023 | 31 Dec 2027 | security-only |
| 8.4 | 21 Nov 2024 | 31 Dec 2028 | active until 31 Dec 2026, then security-only |
| 8.5 | 20 Nov 2025 | 31 Dec 2029 | active |
| 8.6 | 19 Nov 2026 | 31 Dec 2030 | active; **not yet in WP's compatibility table** (WP 7.2 beta targets it) |

**WordPress**: latest stable 7.1.x (7.1.5, Nov 2026); 7.2 in beta. WP.org *recommends* PHP 8.3+ (legacy floor 7.4 on EOL branches). WP core's compatibility table (✓ = compatible) relevant rows:

| WP | PHP 7.4 | 8.0 | 8.1 | 8.2 | 8.3 | 8.4 | 8.5 |
|---|---|---|---|---|---|---|---|
| 6.4 | ✓ | ✓ | ✓ | ✓ | ✓ | — | — |
| 6.5 | ✓ | ✓ | ✓ | ✓ | ✓ | — | — |
| 6.6 | ✓ | ✓ | ✓ | ✓ | ✓ | — | — |
| 6.7 | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| 6.8 | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| 6.9 | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| 7.0 / 7.1 | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |

(7.2 drops PHP 7.2/7.3 already at 7.0; its minimum is 7.4. PHP 8.6 has no column yet.)

---

## 4. The Supported Matrix (D-131)

**WPX v0.1 supports: PHP 8.2, 8.3, 8.4, 8.5 × WordPress ≥ 6.4, restricted to pairs WordPress core itself declares compatible** (§3 table). Concretely at v0.1 release:

- WP 6.4–6.6 run on PHP **8.2–8.3** (not 8.4/8.5 — core doesn't support those pairings).
- WP 6.7–6.8 run on PHP **8.2–8.4**.
- WP 6.9–7.1 run on PHP **8.2–8.5**.
- Newer WP (7.2+) joins when its compat row is published; PHP 8.6 joins only when WP lists it *and* §10's matrix passes for it.

Rationale: the floor is the oldest PHP branch that (a) still receives upstream security fixes and (b) WordPress supports — PHP 8.1 fails (a) as of Jan 2026 (EOL 31 Dec 2025), whatever the approved examples assumed in 2025. The WP floor 6.4 is the oldest WP line whose compat row includes only security-supported PHP branches at the top of its range and which 05 §3.6's gates were designed against (native `Requires Plugins:` needs ≥ 6.5, emitted conditionally — 3.5 §3).

A generated plugin's header declares its project's own floors (`Requires PHP:` / `Requires at least:`); **support** is a property of the *host pair*, and the runtime gates (05 §3.6, 3.5 §3) enforce the project floors, not this matrix. Running on a pair outside the matrix (e.g. WP 6.4 + PHP 8.4, or PHP 8.6 before adoption) is *unsupported* — it may work, WPX makes no claim.

## 5. Window Maintenance (D-133)

The matrix is maintained by rule at each specification revision:

- **Floor movement:** the PHP minimum is the oldest branch still within upstream security support *and* listed compatible by some supported WP. A branch **exits** at the first spec revision published ≥ 3 months after its upstream EOL (grace period for hosts to upgrade). First scheduled movement: **PHP 8.2 exits** (EOL 31 Dec 2026) → floor becomes 8.3 at the first revision on/after ~31 Mar 2027.
- **Ceiling movement:** a new PHP branch **enters** only when (i) WordPress's compat table lists it for a supported WP, and (ii) WPX's Phase 10 matrix passes on it (§10). PHP 8.6 is therefore *expected* to enter via WP 7.2+, but is not supported by declaration alone.
- **WordPress floor:** rises only when the oldest supported WP line leaves WordPress's own security support (§3 process: only the latest branch is security-supported upstream, older branches receive backported fixes for a time) — the WPX floor never names a WP line that WP itself has dropped from security maintenance.
- Every movement is a spec **minor** revision (§7) with a changelog entry; projects pinned below a new floor get E-WPX267 with an upgrade hint (§6), never a silent failure.

## 6. Declared Requirements Checking (D-132)

At build time the compiler checks the root header's `requires` (3.2 §4.4 required entries) against the matrix floor/ceiling:

| Declaration | Verdict |
|---|---|
| `php ">=8.2"` … `">=8.5"` (minimum inside the supported set) | ✅ |
| `php ">=8.1"` or lower, or `">=8.6"`+ (> tested ceiling at v0.1) | **E-WPX267** — declared PHP requirement outside the supported matrix |
| `wordpress ">=6.4"` or higher | ✅ (subject to §4 pair rule at runtime hosts) |
| `wordpress "<6.4"` | **E-WPX267** |

E-WPX267 is a **build error** (the project declares a host WPX v0.1 does not support; building anyway would generate a plugin whose own header lies about its floor). The runtime gates (05 §3.6) remain the enforcement at *install* time against the project's declared floors; this check is about the floors being *declarable* at all. (Appendix A.1.)

## 7. Versioning (D-134)

Three versioned artifacts, kept distinct:

| Artifact | Scheme | Rule |
|---|---|---|
| **Language Specification** (this document set, `WPX Language Specification v0.1` = Phase 3) | semver `major.minor` | minor = additive (new codes in free ranges, clarifications, matrix movements per §5); major = any breaking change to syntax/semantics/types/security/generation. **Error codes are never reused or redefined**; retired codes stay retired (precedent: E-WPX113, 3.1) |
| **Compiler / toolchain** | semver `major.minor.patch`, independent | each release declares the spec version it implements; patch = fixes only, minor = additive features within its spec major, major follows the spec major |
| **Registries** (wp/PHP symbols, core capabilities — 06) | versioned per upstream WP/PHP release, pinned by the lockfile | a compiler release names the registry versions it ships; projects pin via `wpx.lock` (05 §3.4) |

**Generated plugins pin no compiler version.** The header carries PHP/WP floors only (3.5 §3); a plugin built by WPX compiler 1.x runs without WPX present, and upgrading the *compiler* never requires touching deployed plugins. Rebuilding with a newer compiler re-targets the then-current matrix (§4) — that is the migration path (§8).

## 8. Backward Compatibility for User Code (D-135)

- **Additive guarantee:** a program valid under spec `N.(m)` remains valid — and keeps its meaning, error codes included — under `N.(m+1)`. New surface (if any) arrives only by reviewed decision in the owning milestone, per project process.
- **Breaking changes are major-only** and ship with a migration guide (what changed, the mechanical rewrite, new codes allocated). Known breaking-change shapes reserved for majors: constructor field reordering (04 §3.7), narrowing/coercion changes, serialization changes.
- **Deprecation:** a construct/feature slated for removal warns (its diagnostic code, where one exists) for **at least one minor release** before removal in the next major. Formatter canonicalization (e.g. `validate` spelling, 3.2 D-88) is never a breaking change and never a deprecation.
- **Warnings are not forever:** a warning introduced in a minor may become an error only in a major (with the deprecation window above), except `strict_capabilities`-style project opt-ins (3.4 §4.3).

## 9. Data and Tooling Compatibility (D-136)

- **Lockfiles** (`wpx.lock`, 05 §3.4) record: WPX spec version, compiler version, registry versions, and resolved dependency versions. A newer compiler **migrates** an older lockfile forward (and says so); an older compiler **refuses** a newer lockfile rather than guessing. Lockfile format changes are additive-within-major where possible.
- **Schemas:** activation runs idempotent `dbDelta` (3.5 §10.1); **plugin updates do not migrate schema** in v0.1 (03 §4.2; machinery is Phase 6.4). Consequence stated plainly: changing a model after launch is unsupported until 6.4 — the compatibility promise is "your tables survive updates untouched", not "your schema evolves". `drop_on_uninstall` (root header only, default `false`) governs teardown (3.2 §4.4).
- **Multisite:** unsupported in v0.1 (no network declaration is generated; behaviour on multisite installs is undefined and untested). Adoption requires a reviewed decision + matrix extension (§10), not a per-project flag.
- **Dependency pins** (`{path}` / `{git, tag}` from 05) are unchanged by this document; a dependency's own spec-major must match the root's (a library built for spec `N` is imported only by spec `N` roots — mismatch is a build error in the 05 §3.8 family).

## 10. The Test Obligation (D-137)

"Supported" in §4 is a **policy claim**, not a measurement. It becomes true cell-by-cell when the Phase 10 compatibility matrix — generated capstone + reference examples built and executed across {PHP 8.2…8.5} × {WP 6.4…latest-supported} — passes. Until then, §4's cells are *targets*, and every WPX document's "untested" markings (3.1–3.5 acceptance tables) stand. A cell that fails Phase 10 testing is **removed from §4's matrix at the next spec revision** (§5) rather than documented around.

---

## 11. Traceability

| Compatibility rule | Source |
|---|---|
| `requires` header entries; required header content | 03 §4.1; 3.2 §4.4 (E-WPX226) |
| `Requires Plugins:` threshold (WP ≥ 6.5); two runtime gates | 05 §3.6; 3.5 §3 |
| Lockfile contents/update discipline; dependency pins | 05 §§3.1/3.4 |
| Registries generated + versioned per WP/PHP release | 06 §3.4/§3.5; 03 D-13 |
| Core capability list versioned per supported WP | 03 D-13.1; 3.4 §4.2 |
| dbDelta-only schema story; updates don't migrate; drop-on-uninstall | 03 §4.2/§4.8; 3.2 §4.4 |
| Multisite deferred | 03 §4.2 |
| Formatter canonicalization is not breaking | 3.2 D-88 |
| Constructor reorder is breaking | 04 §3.7 |
| Matrix facts (PHP branches, WP compat table) | php.net + WordPress.org, checked Dec 2026 (§3) — **external, dated** |
| E-WPX267 | **D-132** (this document) |

---

## 12. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| Executing the §10 matrix (any cell actually tested) | Phase 10 (needs Phase 5 compiler first) |
| Registry contents per release | Phase 6 |
| Schema migration machinery + `updated_at` automation | Phase 6.4 |
| Multisite | post-v0.1, reviewed decision required |
| JS/TS target compatibility | Phase 8 |
| Spec-major upgrade guide for `v0.1 → v1.0` | at the 1.0 milestone (Phase 10) |
| Deprecation-warning presentation | Phase 4.3 diagnostics |

---

## 13. Acceptance Status (honest)

| Criterion | Status |
|---|---|
| D-04 resolved (concrete supported matrix) | ✅ |
| External facts sourced and dated (Dec 2026) | ✅ |
| Window maintenance rules (floor/ceiling/first scheduled move) | ✅ |
| Declared-requirements checking (E-WPX267) | ✅ |
| Spec/compiler/registry/lockfile versioning | ✅ |
| User-code compatibility + deprecation policy | ✅ |
| Schema/multisite stance | ✅ |
| Test obligation stated; no support claim overstated | ✅ |
| Cited by section ID; external sources named | ✅ |
| No new language surface | ✅ |
| Matrix executed on real WordPress/PHP | ❌ **untested** until Phase 10 — no compiler exists |
| Reviewed and approved by owner | ❌ not yet (owner reviewing Phase 3 later) |
| Milestone 3.6 marked complete | ❌ not until approval |

---

## Appendix A — Issues found in approved docs (recorded, resolved here)

1. **The approved header examples declare `php ">=8.1"`** (03 §4.1 and downstream). PHP 8.1 reached end-of-life 31 Dec 2025 (§3), so under §4/§6 those examples are now **below the supported floor** (E-WPX267). The floor decision (D-131) supersedes the example value; the *construct* (`requires: php "…"`) is unchanged. Flagged for the owner: if the v0.1 floor should stay 8.1, §4's security-support rationale must be answered explicitly.
2. **WordPress's own floor (PHP 7.4) is far below WPX's.** WP still *runs* on EOL PHP branches; WPX v0.1 deliberately does not claim them. A project needing PHP 7.4 hosts is out of matrix until/unless a future spec revision says otherwise (§5 only ever moves the floor *up* with EOL, and down never).
3. **PHP 8.6 vs WordPress:** 8.6 shipped 19 Nov 2026 but has no WP compat column yet (WP 7.2 beta targets it). §4 follows the table, not the calendar — support is earned per §5/§10, not assumed from a release date.
4. **05 §3.6's `Requires Plugins:` threshold (≥ 6.5)** sits above the WP floor (6.4) — intentional and preserved: WP 6.4 projects rely on the custom load gate alone (3.5 §3). No contradiction; recorded so a reviewer doesn't "fix" it into one.
5. **No WPX version exists yet to be compatible with.** §7–§9 are forward policy binding future revisions; the first *executed* compatibility claim of any kind arrives with Phase 5's first generated plugin (Phase 10 matrix thereafter).

---

*Phase 3 document set now complete as drafts: 3.1 ✅ approved · 3.2 ✅ approved · 3.3–3.6 🔨 drafted, in review. The WPX Language Specification v0.1 is reached only when 3.3–3.6 are approved (spec index rule).*
