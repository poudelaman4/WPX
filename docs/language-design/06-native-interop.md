# WPX Language Design — 2.5 Native Interoperability

**Version:** 0.2 (Approved)
**Phase:** 2 — Language Research & Design
**Status:** ✅ Approved — governing for native interop consumed by Phase 3+
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved — C3 floor, S-3) · `02-syntax-exploration.md` v0.6 (evidence — `unsafe php`, whitelist, Scenario 9) · `03-syntax-design.md` v0.3.3 (approved — symbol tiers, interop, whitelists) · `04-type-system.md` v0.3 (approved — D-33 adapters/status, no `any`, refined types) · `05-packages-modules.md` v0.3 (approved — Composer vendoring/rewriting, allowlists)

> **What changed in v0.2 (review items):**
> 1. **No hand-written registry.** Entries are **generated from real data** (`php-stubs/wordpress-stubs` or reflection against a real install), **start `unverified`**, and are promoted only by a recorded human audit. **Hard rule: every entry that appears in the docs is checked against WordPress** — this round's checks are shown with results, and the bad `wp_delete_term` entry is **withdrawn** (core: `wp_delete_term( int, string, array|string = [] ): bool|int|WP_Error`; the `0` sentinel for the default term makes it untypable).
> 2. **Guard failure is not fatal.** Guards exist **only on nullable entries** and a mismatch yields **`null`**; non-nullable entries are asserted total by audit and are not guarded — no `TypeError` from a guard can reach production. Data-dependent functions (`get_option` → `mixed`) are narrowed to **`string?`** and 03's example now uses `?? ""`.
> 3. **Refined types never cross the whitelist.** Params and returns are **primitives only**; `email`/`decimal`/`datetime` are parsed/formatted in WPX. `datetime` is **UTC internally**, stored/transported at the boundary as WP's `Y-m-d H:i:s` (not ISO-8601), with explicit conversion at WP's local-time columns.
> 4. **`declare(strict_types=1)` decided:** emitted in every generated file; `unsafe php` inherits it (a documented behavior change at native call sites).
> 5. **`unsafe php` edges closed:** `return` inside a `transaction` or `template {}` = **E-WPX256** (the compiler owns that control flow); output position = **E-WPX257**; body scanning (braces in strings/heredocs) is a **Phase 3.1 lexer** obligation.
> 6. **Rewriting is token-based**, never textual; class names only inside strings or built at runtime are not rewritten; `WPX\*` is an explicit exemption from the absolute-name rule.
> 7. **Allowlists are typed again:** they request a **generated signature** (unverified, root-only) rather than bare names; untypable symbols are callable only in `unsafe php` — 05's example is corrected.
> 8. **Library protection is stated honestly:** E-WPX250 is **construct-level**; `unsafe php` can still register surface, so library blocks are scanned against a known-registration list (**E-WPX258, warning, heuristic**) — not a sandbox.
> 9. **Housekeeping:** three active surfaces (+ JS deferred) · ASCII adapter names (`false_to_null`, `wp_error_to_result`) · one versioning scheme (per-release files, no `since`) · codes 252–258 each with one meaning · section citations only, no line numbers.

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Make the native boundary **typed where it claims to be** (generated signatures + nullable guards), **honest where it cannot be** (unverified status, warnings), and **never a trap** (raw PHP anywhere, Composer reachable), with a registry pipeline that cannot be hand-faked. |
| **Deliverables** | D-49…D-61 · three-surface taxonomy · `unsafe php` contract · registry generation + schema · adapter/guard semantics · strict-types policy · Composer/native-class rules · value + timezone crossing · capability matrix (honest) · E-WPX252–258 · walkthroughs with generated PHP · Appendix A |
| **Dependencies** | ✅ 01 v0.3 · ✅ 02 v0.6 · ✅ 03 v0.3.3 · ✅ 04 v0.3 · ✅ 05 v0.3 · **produces:** Phase 3 grammar/compilation + whitelist generator · Phase 6.4 · Phase 8 (JS) |
| **Acceptance criteria** | ① every registry entry cited in the docs is **checked** against WP/PHP (or explicitly narrowed) ② guard failures cannot crash production ③ every refined-type rule stated ④ strict-types decided ⑤ `unsafe php` control-flow edges defined ⑥ rewriting limits stated ⑦ allowlists typed ⑧ library rule stated honestly ⑨ codes single-meaning ⑩ section-based citations |
| **Testing** | Hand walkthroughs (§4, generated PHP) · **signatures re-checked against developer.wordpress.org this round** (§8) · failure matrix · C3 floor check · review cycle |

---

## 1. Scope: Decides vs Defers

**Decides now:** three surfaces (§3.1) · `unsafe php` contract + control-flow edges (§3.2) · native class refs/rewriting (§3.3) · WP objects (§3.4) · registry generation/schema (§3.5) · adapters + guards (§3.6) · provenance (§3.7) · Composer (§3.8) · value & timezone crossing (§3.9) · strict types + exceptions (§3.10) · library reality (§3.11) · codes (§3.12)

**Defers:**

| Topic | Goes to |
|---|---|
| Typed WP object wrappers (`Post`, `User`, `Term`, `WP_Query`) | **Phase 6** (no driving example; 03 §4.3 removed object params) |
| JS/TS/React interop (the deferred fourth surface) | Phase 8 (D-12) |
| Whitelist generator implementation, CI wiring, registry build | **Phase 3** |
| `unsafe php` body scanning (strings/heredocs/braces) | **Phase 3.1 grammar** |
| Datetime conversion helper names (`to_local`/`to_utc`) | Phase 3 (API surface; semantics decided here) |
| Typed bindings for Composer classes | post-v0.1 |
| `mixed` / arrays-of-unknown | not planned (04 deleted `any`) |
| Audit-failure → build-failure policy | post-v0.1 (v0.1 records + warns) |

---

## 2. Decision Log — D-49 … D-61

| ID | Decision | Chosen | Where |
|----|----------|--------|-------|
| D-49 | Interop surfaces | **three active (typed whitelist · `unsafe php` · Composer-native) + JS deferred** | §3.1 |
| D-50 | `unsafe php` contract | **statement-only · one-way binding · declarations forbidden · `return` banned in `transaction`/`template` (E-WPX256) · output = E-WPX257** | §3.2 |
| D-51 | Native classes | **absolute `\FQCN` (E-WPX255) · `WPX\*` exempt · token-based rewriting · strings not rewritten** | §3.3 |
| D-52 | WP objects | **wrappers → Phase 6 · objects never bind to WPX vars · IDs cross** | §3.4 |
| D-53 | Registry | **generated from stubs/reflection · one file per release · primitives only · overloads by arity · defaults only when they match WP · no `since`** | §3.5 |
| D-54 | Adapters | **`none` · `false_to_null` · `wp_error_to_result` (ASCII) · guards only on nullable returns; mismatch → `null`** | §3.6 |
| D-55 | Provenance | **generated = `unverified` · `verified` needs a recorded audit · CI existence check · docs entries must be checked (hard rule)** | §3.7 |
| D-56 | Composer | **root-only deps · library `[native.requires]` satisfied by root · vendored + rewritten · no generated bindings** | §3.8 |
| D-57 | Values & time | **primitives at the whitelist · decimal → string · datetime = UTC (`Y-m-d H:i:s`) · no implicit local conversion** | §3.9 |
| D-58 | strict types | **`declare(strict_types=1)` in generated files; `unsafe php` inherits it** | §3.10 |
| D-59 | Exceptions | **propagate to WP · transaction rolls back then rethrows · no WPX `try` · convert inside the block** | §3.10 |
| D-60 | Capability matrix | **per-surface can/cannot table is the contract; library rule is construct-level** | §3.11 |
| D-61 | Error codes | **252 unresolved dep · 253 unchecked crossing · 254 invalid registry entry · 255 unqualified class · 256 return in owned flow · 257 output-position block · 258 library registration scan** | §3.12 |

---

## 3. Specification

### 3.1 The three active surfaces (D-49)

| Surface | Checked? | Use for | Cost |
|---|---|---|---|
| **Typed whitelist call** — `get_option(…)`, `strlen(s)` | ✅ signature + adapter + nullable guard | WP/PHP functions with a **typable** signature | one `is_*` check on nullable returns |
| **`unsafe php { … }`** | ❌ verbatim PHP; warned | anything else — legacy classes, `$wpdb`, untypable APIs | visible `unsafe` + warnings |
| **Composer-native** — `\Vendor\Pkg\Class` inside `unsafe php` | ❌ (API unknown to WPX) | third-party libraries | vendored + rewritten (05) |
| *JS/TS — Phase 8* | — | `edit` halves | — |

**Never exposed:** ambient PHP outside these surfaces (03 §3.7 tier 3), `mixed`/`any`, implicit object handles. There is no "slightly unsafe" mode: a signature is known and checked, or the code is visibly `unsafe`.

### 3.2 The `unsafe php` contract (D-50)

| Rule | Statement |
|---|---|
| **Position** | A statement inside a function/hook/endpoint body. Not at module level (declaration-only modules — 05 D-47). Legal in any body; inside `template {}` it is **E-WPX257** (bypasses auto-escaping) but still compiles (C3). |
| **Not an expression** | No `let x = unsafe php { … }`; values leave via `return`. |
| **Binding in** | Every WPX local in scope becomes `$name`. Nothing else implicit. |
| **Binding out** | **None** — the block cannot write back into typed WPX state. |
| **Return** | Returns from the enclosing function; the declared type is the contract. Crossing a declared type = **E-WPX253** warning (unchecked). |
| **`return` in owned control flow** | **Forbidden** inside a `transaction` (would skip the generated commit/rollback tuple — 03 §3.6) **and** inside `template {}` (would exit mid-render). = **E-WPX256**. Emit values by assigning a PHP local and returning after the construct, or by canceling the render before the template. |
| **Declarations** | Forbidden: no WPX-visible function/type/model/constant from inside a block. |
| **Nesting** | Does not exist (the block is already PHP). |
| **Parsing** | **Phase 3.1 lexer obligation:** find the closing brace by PHP lexical state (strings, comments, heredocs, nowdocs), never by counting raw `}`. |
| **Diagnostics** | Block exists → `WPX-WARNING: unverified native code (file:line)` (02 §4.1). Value crosses a declared type → **E-WPX253**. Output position → **E-WPX257**. |

### 3.3 Native class references and rewriting (D-51)

**Class names must be absolute** (`\LegacyCalculator`) — generated files are namespaced and PHP does **not** fall back to global for class names. Bare → **E-WPX255** warning. *(02 Scenario 9 / 03 §4.7 had this defect; fixed.)*

**Two compiler-known rewrites** (the only exceptions to verbatim):

| Written | Emitted | Why |
|---|---|---|
| `\Symfony\Uid\Uuid` when `Symfony\Uid` is an installed package prefix | `\StudentManager\Vendor\Symfony\Uid\Uuid` | vendored namespaces are prefixed per artifact (05 D-38) |
| `WPX\Result` / `WPX\Decimal` / `WPX\Util` | `\StudentManager\WPX\Result` / … | per-artifact helpers (03 §3.6a). **Exempt from the leading `\` rule** — it is a compiler alias, not a PHP class name. |

- **Rewriting operates on PHP tokens, not text.** It matches `T_NAME_FULLY_QUALIFIED` tokens (including `Foo::class` when the class name is a token). Class names that exist **only inside strings** or are built dynamically at runtime (`$class = "Symfony\\…"; new $class;`) are **not** rewritten — documented, not silently mis-handled.
- Unknown class names pass through unchanged (another plugin, or PHP itself).

### 3.4 WP object types (D-52) — deferred, rule defined

- Typed wrappers (`Post`, `User`, `Term`) → **Phase 6**. Basis: 03 §4.3 removed object types from endpoint params ("scalars/typed WPX values only") and no approved example needs one — the same "no driving example" standard as inheritance (04 D-25).
- Objects **never bind to WPX variables**; they live inside one `unsafe php` block, and **IDs** (`int`) cross between blocks/functions.
- Object-returning functions (`get_post`, `get_user_by`) are **not whitelisted** in v0.1; scalar-returning ones (`get_post_type`) are.

### 3.5 The whitelist registry (D-53)

**Generation, not authorship (D-55/D-53).** The registry is produced from **real data** — `php-stubs/wordpress-stubs` or reflection over a real WP install — never typed by hand as a first step:

1. generator emits candidates for every function/overload it can type;
2. every candidate lands as `status = "unverified"`;
3. a **human audit** promotes an entry to `verified` with a recorded reference;
4. **hard rule: every entry that appears in the documentation is checked against WordPress** — if the check disagrees, the example is wrong, not the core.

**One file per release** (`registry/wp-6.5.toml`, `registry/php-8.2.toml`) — the filename is the version; there is no `since`/`until` field.

```toml
# registry/php-8.2.toml (excerpt — every entry below was checked; §8)
[[function]]
symbol  = "strlen"
params  = ["string"]
returns = "int"
adapter = "none"
status  = "verified"
audit   = "php-8.2/strlen"

# registry/wp-6.5.toml (excerpt)
[[function]]
symbol  = "get_post_type"
params      = ["int"]                   # the WP_Post overload is not exposed
returns     = "string?"                # string|false → string?
adapter     = "false_to_null"
status      = "verified"
audit       = "wp-6.5/get_post_type"

[[function]]
symbol        = "get_option"
params        = ["string"]             # only the option name is exposed; $default is mixed → not exposed
returns       = "string?"
adapter       = "none"
narrowed_from = "mixed"                # manual narrowing — must be nullable
status        = "verified"
audit         = "wp-6.5/get_option"

[[function]]
symbol  = "wp_create_user"
params  = ["string", "string", { type = "string", default = "\"\"" }]
returns = "int"                        # success type only
adapter = "wp_error_to_result"         # Result<int>
status  = "verified"
audit   = "wp-6.5/wp_create_user"
```

| Field | Rule |
|---|---|
| `symbol` | exact PHP name; never renamed (02 §4.1) |
| `params` | **primitive WPX types only** (`string` `int` `bool`); trailing params may carry a literal default; `mixed`/`float`/`callable`/object/refined types are rejected (**E-WPX254**) |
| `returns` | **primitive** (`string` `int` `bool`), optionally nullable (`string?`); with `wp_error_to_result` this is the success type |
| `adapter` | `none` · `false_to_null` · `wp_error_to_result` |
| `narrowed_from` | required when a human narrowed an untypable stub return (`mixed`); the entry **must be nullable** |
| `status` | `verified` / `unverified` |
| `audit` | required iff `verified`; must resolve to a check record |
| `overloads` | separate rows, keyed by arity |

- **Why `get_option` is `string?` and exposes one parameter:** core returns `mixed` — arrays, scalars, objects; `pre_option_*` / `option_*` filters can change the type. A plain `string` would be a false guarantee. The narrowed entry accepts **`string` only**, and the guard turns anything else into `null`. Its second parameter (`mixed $default = false`) is **not exposed**: inventing a WPX default would silently change the missing-option behavior, and no WPX type can describe `mixed`. 03's example accordingly becomes `get_option("blogdescription") ?? ""`. **`verified` here covers the exposed `string?` contract and guard, never a claim that the stored value is always a string.**
- **Optional defaults are filled only when they match WP's own default** (e.g. `wp_create_user(..., $email = '')`). Where WP's default is untypable and supplying a WPX default would change behavior, the entry **omits that parameter and narrows the return instead** (`get_option`). WPX never rewrites WP semantics behind a typed call.
- **Untypable APIs are omitted on purpose**: `wp_insert_post` (`array<string,mixed>` in, `int|WP_Error` out), `wp_delete_term` (below), anything taking `callable`. They remain reachable via `unsafe php` (§4.4).
- **`wp_delete_term` is the worked rejection** (checked this round): core is `wp_delete_term( int $term, string $taxonomy, array|string $args = array() ): bool|int|WP_Error` — three params, and **`0` means "attempted to delete the default term"**. No primitive return type can represent `true | false | 0 | WP_Error` truthfully, so **it is not whitelisted**; call it in `unsafe php`.
- **Project allowlists (05 `[allowlists]`, root only) request generated signatures:** `wp = ["wp_strip_all_tags"]` asks the build to emit that symbol's stub signature as an `unverified` entry and **silence E-WPX211 for this project**. If the symbol is not in the stubs (plugin-defined code) or no typable signature can be produced, the call is **E-WPX254** with the hint *"use `unsafe php`"*. An allowlist never grants an untyped call — there is no `any` to grant.

### 3.6 Adapters and guards (D-54)

**Three adapters, ASCII names:**

| Adapter | Entry return in PHP | WPX result |
|---|---|---|
| `none` | `T` | `T` (or `T?` if declared nullable, guarded) |
| `false_to_null` | `T\|false` | `T?` — `false` → `null` |
| `wp_error_to_result` | `T\|WP_Error` | `Result<T>` — `WP_Error` → `failure(code, message)` |

**Guard policy — no fatal guards:**

- A guard is emitted **only for entries declared nullable** (`T?`, including `false_to_null`). On mismatch the call evaluates to **`null`** — one `is_*` check, never a thrown `TypeError`.
- Non-nullable entries (`strlen(): int`, `current_user_can(): bool`) are **asserted total by the audit** and are **not guarded**. A wrong non-nullable entry is a registry defect caught by review/CI (E-WPX254 class), not a runtime policy.
- `wp_error_to_result` checks `is_wp_error` first, then guards the success value; a `WP_Error` **never** becomes `null` — it becomes a typed failure.
- **No float** anywhere (04 D-18); no refined types (§3.9).
- Cost: one predicate per nullable crossing — negligible against the DB/HTTP work these calls do.

### 3.7 Provenance (D-55)

- **Generated = `unverified`.** No generator output is ever `verified` by default.
- **`verified` requires** a recorded audit: reference URL or stub commit, the checked signature, and the date. For a **narrowed** entry (`narrowed_from = "mixed"`), the audit covers the **exposed nullable signature + guard semantics**, not a claim that the runtime value is always that type. CI asserts the symbol **exists** in each supported release and that the arity is callable (`function_exists` + reflection where available).
- **`unverified` entries** are legal but every call site emits **E-WPX211** (03 D-13.2, 04 D-33) — the compiler never presents an unverified signature as proven.
- **Docs check (hard rule):** any entry cited in a design document is verified against WordPress/PHP before the document ships. This round's checks and the withdrawn entry are in §8.
- Registry changes are reviewed PRs; malformed entries fail with **E-WPX254**.

### 3.8 Composer (D-56)

Inherits 05: root-only `[dependencies]`, `composer install --no-scripts --no-plugins`, **namespace rewriting** per artifact, `composer audit` recorded, global-function/constant risk documented.

Adds:

- **No generated bindings** — a Composer class is used inside `unsafe php`, optionally wrapped by an ordinary WPX function (§4.6).
- **Libraries declare `[native.requires]`; the root satisfies it.** Build checks each library requirement is resolved by the root's Composer set; unsatisfied = **E-WPX252**.
- **Unresolved declared dependency** (missing vendor, lock mismatch) = **E-WPX252** at build.
- **Unknown classes inside `unsafe php` are not errors** — another plugin may load them at runtime.

### 3.9 Values and time (D-57)

| WPX | In PHP | Notes |
|---|---|---|
| `string` | `string` | includes `email` (validated in WPX) |
| `int` | `int` (64-bit) | platform assumption stated in 04 |
| `bool` | `bool` | failures are separate (`false_to_null`) |
| `decimal(p,s)` | **`string`** | bcmath-compatible; never `float` |
| `datetime` | **`string` — UTC `Y-m-d H:i:s`** | see below |
| `list<T>`/`map<K,V>` | PHP `array` | copy-on-write |
| record | PHP associative `array` | structural, key order irrelevant |
| `Result<T>` | `<ArtifactSlug>\WPX\Result` | one class across packages (05) |
| WP object | PHP object | confined to one block; IDs cross |

**Timezone decision:** WPX `datetime` is **UTC internally**. The **canonical boundary form is a UTC `Y-m-d H:i:s` string** — WordPress's own format, not ISO-8601 (correcting v0.1). `datetime(string)` also accepts ISO-8601 input with an explicit offset and normalizes it to UTC (04 §3.5, §3.10). WordPress stores local time (`post_date`) and GMT (`post_date_gmt`) in **separate columns**; the compiler performs **no** implicit local↔UTC conversion, because guessing the column would be hidden magic. Apps convert explicitly; conversion helper names are a Phase 3 API decision, the semantics are fixed here.

**Refined types never cross the whitelist:** `decimal`, `datetime`, and `email` are produced by WPX parsing/validation after the value arrives as a primitive. A native function cannot "return a decimal" — it returns a string, and WPX decides whether it parses.

### 3.10 strict types and exceptions (D-58, D-59)

**`declare(strict_types=1);` is emitted in every generated PHP file.** Consequences, stated once:

- A whitelisted call passing a `decimal` (a PHP string) to a `string` parameter is fine; passing a `float` to `string` would throw — the **float-for-money leak cannot happen silently**.
- **`unsafe php` inherits strict mode.** Calls made inside the block are checked against the callee's parameter types (`strlen(5)` throws; `strlen((string) 5)` works). This is a real difference from a typical plugin file and is documented at the block. PHP's *internal* coercions inside expressions are unaffected (`"5" + 1` still works).
- The alternative — strict mode off — silently coerces floats to strings at exactly the boundary this milestone exists to protect, so it was rejected.

**Exceptions:** propagate to WordPress as normal plugin behavior (03 §2.3, S-3). Inside `transaction`, the generated `try/catch` **rolls back and rethrows** (03 §3.6). WPX has no `try`; to convert a native failure, write the `try/catch` **inside** the block and return a `Result` (§4.4). `return` inside a block in transactional/template flow is **E-WPX256**.

### 3.11 Library reality and the capability matrix (D-60)

- **E-WPX250 (05) is construct-level only.** A library cannot *declare* `endpoint`/`hook`/`filter`/`postType`/`block`/`admin_page`, but it **can** call `register_rest_route`, `add_action`, etc. inside `unsafe php`.
- **Therefore:** the build **scans library `unsafe php`** for a fixed list of known registration/action entry points (`register_rest_route`, `add_action`, `add_filter`, `register_post_type`, `register_block_type`, `add_menu_page`, `wp_schedule_event`, …) and reports each as **E-WPX258 (warning)** in the build summary and in the consumer's build.
- **This is a heuristic, not a sandbox.** Aliases, `call_user_func`, and string-built calls evade it. The docs, the capability matrix, and E-WPX250's wording must not claim more. A library author who wants code review to pass writes registrations in the app.
- Banning `unsafe php` in libraries was rejected: it would violate C3 for library authors and force copy-paste between packages.

**Capability matrix — the honest contract** (what each surface actually guarantees):

| Capability | Typed whitelist | `unsafe php` | Composer-native |
|---|---|---|---|
| Call WP/PHP functions | ✅ typed signature + nullable guard | ✅ (checked only by PHP at runtime) | — |
| Register WP surface (endpoints/hooks/blocks) | ✅ via constructs only | ✅ — **including from a library** (E-WPX258 warns) | — |
| Use WP objects (`WP_Post`, `WP_User`) | ❌ (wrappers: Phase 6) | ✅ confined to one block | ✅ |
| Return objects to WPX variables | — | ❌ (IDs cross) | ❌ |
| Third-party classes | ❌ | ✅ | ✅ (rewritten) |
| Compile-time type proof | ✅ (registry audit) | ❌ warned | ❌ warned |
| Prevent a silent wrong value | ✅ nullable mismatch → `null` | ❌ author's responsibility | ❌ author's responsibility |
| Keep a library from registering surface | ✅ construct-level (E-WPX250) | ❌ **heuristic scan only** (E-WPX258) | ✅ no API key to WP |
| Money/decimals | ✅ string-backed, no float | ✅ author's responsibility | ✅ |

### 3.12 Error registry (E-WPX252–258)

| Code | One meaning | When |
|---|---|---|
| **E-WPX252** | declared/required native (Composer) dependency unresolved | build |
| **E-WPX253** | unchecked native crossing — `unsafe php` returns into a declared WPX type (**warning**) | compile |
| **E-WPX254** | invalid registry/allowlist entry — schema, forbidden type, missing audit, untypable allowlisted symbol | build |
| **E-WPX255** | unqualified class reference inside `unsafe php` (**warning**) | compile |
| **E-WPX256** | `return` inside `unsafe php` in a `transaction` or `template` (compiler-owned flow) | compile |
| **E-WPX257** | `unsafe php` in output position — bypasses auto-escaping (**warning**) | compile |
| **E-WPX258** | library `unsafe php` references a known registration entry point (**warning, heuristic**) | build |

Unknown symbol = E-WPX211; call-site type errors = E-WPX230; unused `Result` = E-WPX213. 259+ free.

---

## 4. Hand Walkthroughs (generated PHP shown)

**4.1 Primitive entry + narrowed, guarded entry** (03 §4.7, updated):

```rust
fn blog_tagline(): string {
    return get_option("blogdescription") ?? ""   // entry is string? — data-dependent
}
fn char_count(text: string): int {
    return strlen(text)                          // total entry, no guard
}
```

```php
declare(strict_types=1);
function blog_tagline(): string {
    $__r = \get_option('blogdescription');
    $__r = \is_string($__r) ? $__r : null;   // nullable guard
    return $__r ?? '';
}
function char_count(string $text): int {
    return \strlen($text);                   // no guard — audit asserts int
}
```

✅ A different option type yields `""`, not a fatal · no `float` · 03's example is true rather than lucky.

**4.2 `false_to_null`** (04 §3.5's `get_post_type`):

```rust
fn kind_of(post_id: int): string? {
    return get_post_type(post_id)
}
```

```php
function kind_of(int $post_id): ?string {
    $__r = \get_post_type($post_id);
    if ($__r === false) { return null; }
    return \is_string($__r) ? $__r : null;       // guard → null, never throws
}
```

**4.3 `unsafe php`** (02 Scenario 9, fixed):

```rust
fn legacy_bonus(amount: decimal): decimal {
    unsafe php {
        // WPX-WARNING: unverified native code (bonus.wpx:8:5) [E-WPX253]
        $legacy = new \LegacyCalculator();
        return $legacy->compute($amount);       // decimal → PHP string
    }
}
```

```php
declare(strict_types=1);
function legacy_bonus(string $amount): string {
    // WPX-WARNING: unverified native code (bonus.wpx:8:5) [E-WPX253]
    $legacy = new \LegacyCalculator();
    return $legacy->compute($amount);           // strict mode applies to calls here
}
```

**4.4 Untypable API by hand** (`wp_insert_post` — `array<string,mixed>` in, `int|WP_Error` out):

```rust
fn create_draft(title: string): Result<int> {
    unsafe php {
        $result = \wp_insert_post([
            "post_title"  => $title,
            "post_status" => "draft",
            "post_type"   => "post",
        ], true);
        if (\is_wp_error($result)) {
            return WPX\Result::failure($result->get_error_code(), $result->get_error_message());
        }
        return WPX\Result::success((int) $result);
    }
}
```

✅ `WP_Error` becomes `Result` at the visible line · `WPX\Result` rewrites to `StudentManager\WPX\Result` · E-WPX253 warns.

**4.5 `wp_error_to_result` (verified entry)** — `wp_create_user`:

```rust
fn register_user(name: string, pass: string, mail: string): Result<int> {
    return wp_create_user(name, pass, mail)
}
```

```php
function register_user(string $name, string $pass, string $mail): \StudentManager\WPX\Result {
    $__r = \wp_create_user($name, $pass, $mail);
    if (\is_wp_error($__r)) {
        return \StudentManager\WPX\Result::failure($__r->get_error_code(), $__r->get_error_message());
    }
    return \StudentManager\WPX\Result::success($__r);   // audit asserts int
}
```

Checked: `wp_create_user( string $username, string $password, string $email = '' ): int|WP_Error` — no hidden sentinel, success type is `int`.

**4.6 Composer + token rewriting** (app slug `student-manager`):

```rust
fn new_reference(): string {
    unsafe php {
        return (string) \Symfony\Uid\Uuid::v4();
    }
}
```

```php
return (string) \StudentManager\Vendor\Symfony\Uid\Uuid::v4();   // token rewrite
```

A class name built into a string (`$c = "Symfony\\Uid\\Uuid"; new $c;`) is **not** rewritten — documented.

**4.7 Failure matrix:**

| Case | Result |
|---|---|
| `get_option` returns an array (filter changed it) | `null` → `?? ""`; **no crash** |
| `get_post_type` returns `false` | `null` (adapter) |
| non-nullable entry turns out wrong | registry defect (review + CI); no guard by design |
| `wp_delete_term` used as a typed call | not whitelisted — compile says use `unsafe php` (or E-WPX211 if allowlisted then rejected) |
| `unsafe php` returns array where `string` declared | E-WPX253 warning; PHP return-type `TypeError` (loud, from PHP itself) |
| `return` inside `unsafe php` in `transaction` | **E-WPX256** |
| `return` inside `unsafe php` in `template {}` | **E-WPX256** |
| `unsafe php` in template, no return | compiles; **E-WPX257** warning |
| `let x = unsafe php { … }` | syntax error (statement only) |
| `unsafe php` at module level | rejected (05 D-47) |
| `new LegacyCalculator()` inside a block | E-WPX255 warning |
| library's `unsafe php` calls `register_rest_route` | **E-WPX258** warning (heuristic) |
| library declares `[native.requires]`, root lacks it | **E-WPX252** |
| allowlist `acme_plugin_fn` (not in stubs) | **E-WPX254**, hint `unsafe php` |
| exception inside a `transaction` block | rollback, then rethrow |

---

## 5. Constraint Audit (01 §7 step 3 — design-level; untested marked)

| Constraint | Check | Verdict |
|---|---|---|
| **C1 Safety** | false guarantees removed (`get_option` is `string?`) · guard mismatch → `null`, **never a fatal** · strict types stops silent float→string money leaks · failure values adapted explicitly · no objects in WPX state · `unsafe` visible+warned · unverified warns · allowlists root-only · **library rule stated as construct-level** | ✅ design / ⚠️ **untested** |
| **C2 Performance** | guards only on nullable returns (one predicate) · no reflection at runtime · registry is data · rewriting build-time | ✅ design / ⚠️ **untested** |
| **C3 Power (never trapped)** | `unsafe php` in every body incl. output (warned) · Composer classes by real name · unknown classes pass through · untypable APIs always callable · allowlists generate real signatures · nothing requires rewriting the file | ✅ design / ⚠️ **untested** |
| **C4 Feasibility** | data-driven registry, mechanical guards, existing Strauss-style rewrite, `function_exists` CI | ✅ design / ⚠️ **untested** |

---

## 6. Traceability (01 §7)

| Rule | Evidence | New? |
|---|---|---|
| Three surfaces, no ambient PHP | 02 §4.1; 03 §3.7 tiers; 02 Scenario 9 | taxonomy **new**, surfaces evidenced |
| `unsafe php` verbatim + one-way binding | 02 §4.1 rules table | formalization (2 tightenings: statement-only, no writes back) |
| `$` marks native territory | 03 D-6 | ✅ evidenced |
| Whitelist + maintainer + reviewed PRs | 02 §4.5; 03 D-13.2 | ✅ evidenced |
| Signature + adapter + status | 04 D-33, §3.5 | ✅ evidenced; format **new** |
| No `any`, no `float`, refined types | 04 D-16/D-18/D-21 | ✅ evidenced |
| Composer vendored + rewritten | 05 D-38, §3.4–3.5 | ✅ evidenced |
| Helpers per artifact | 03 §3.6a; 05 §3.5 | ✅ evidenced |
| Absolute class names | PHP name-resolution fact; 02's example was wrong | **new (defect fix)** |
| WP object wrappers deferred | 03 §4.3 + §8 | deferral **evidenced** |
| Exceptions propagate; txn rethrows | 02 §4.1; 03 §2.3, §3.6 | ✅ evidenced |
| Codes 252–258 | free after 2.4's 240–251 | **new** |

---

## 7. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| Typed WP object wrappers | **Phase 6** (IDs are the v0.1 interface) |
| JS/TS/React interop | Phase 8 (D-12) |
| Registry generator + CI + `function_exists` checks | **Phase 3** |
| PHP-body lexical scanning (braces in strings/heredocs) | **Phase 3.1 grammar** |
| Datetime conversion helper names | Phase 3 (semantics fixed here) |
| Typed Composer bindings | post-v0.1 |
| `mixed` typing | not planned |
| Library registration scanning beyond the fixed list | post-v0.1 (heuristic, E-WPX258) |
| Audit-failure → build-failure policy | post-v0.1 (record + warn) |
| `callable` whitelist params | post-v0.1 (hooks/filters are constructs) |

---

## 8. Acceptance Status (honest) + Verification

| Criterion | Status |
|---|---|
| Every doc entry cited is checked against WP/PHP or explicitly narrowed (§3.7, §8 table) | ✅ |
| Guard failures cannot crash production (§3.6) | ✅ |
| Refined-type rule stated (§3.9) | ✅ |
| strict types decided (§3.10) | ✅ |
| `unsafe php` control-flow edges defined (§3.2) | ✅ |
| Rewriting limits stated (§3.3) | ✅ |
| Allowlists typed (§3.5) | ✅ |
| Library rule honest (§3.11) | ✅ |
| Codes single-meaning (§3.12) | ✅ |
| Section-based citations only (§6, this section) | ✅ |
| **Reviewed and approved by owner** | ✅ approved (Dec 2026) |
| Milestone 2.5 marked complete | ✅ |

**Entries cited in this document — checked against WordPress/PHP this round:**

| Entry | Checked signature (source) | Result |
|---|---|---|
| `get_option` | `( string $option, mixed $default_value = false ): mixed` — developer.wordpress.org/reference/functions/get_option/ | ⚠️ **not string** — narrowed to `string?`, `narrowed_from = "mixed"`, guarded to `null` |
| `get_post_type` | `( int\|WP_Post\|null $post = null ): string\|false` — …/get_post_type/ | ✅ `string?` via `false_to_null`; `int` overload only |
| `wp_create_user` | `( string $username, string $password, string $email = '' ): int\|WP_Error` — …/wp_create_user/ | ✅ `Result<int>` |
| `wp_delete_term` | `( int $term, string $taxonomy, array\|string $args = array() ): bool\|int\|WP_Error`, `0` = default term — …/wp_delete_term/ | ❌ **withdrawn** — untypable; docs example removed |
| `strlen` | PHP: `( string $string ): int` | ✅ total |
| `current_user_can` | `( string $capability, mixed $args ): bool` (source is variadic) — …/current_user_can/ | ✅ one-arg overload only |

---

## Appendix A — Edits to approved/evidence docs (docs only; no new language surface)

| Doc | Change | Reason |
|---|---|---|
| 02 → **v0.6** | Scenario 9's three `get_option(...)` returns now `?? ""`; §4.1 adds strict-types + E-WPX256/E-WPX257 rows | truthful type (`string?`); new codes |
| 03 → **v0.3.3** | §4.7 `get_option(...) ?? ""`; post-approval note | same |
| 04 → **v0.3** | §3.5 adapter names → `false_to_null` / `wp_error_to_result`; guard policy (non-fatal); generated registry; `datetime` parsing/boundary reconciliation; line-number citations → section IDs | ASCII format (D-54); timezone truth (D-57); fragile citations |
| 05 → **v0.3** | `[allowlists]` description → generated unverified signatures (not names-only) + real core example symbols; library bullet → construct-level + E-WPX258 scan | D-53/D-60 truthfulness |
| 06 | this rewrite | review fixes |

---

*Next: Phase 2 completes on approval → Phase 3 — Language Specification (grammar incl. PHP-body lexing, compilation rules, registry generator, build spec).*

*See also: [01](01-language-philosophy.md) · [02](02-syntax-exploration.md) · [03](03-syntax-design.md) · [04](04-type-system.md) · [05](05-packages-modules.md) · [../../PROGRESS.md](../../PROGRESS.md)*
