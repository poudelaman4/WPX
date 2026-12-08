# WPX Language Design — 2.5 Native Interoperability

**Version:** 0.1 (Draft for Review)
**Phase:** 2 — Language Research & Design
**Status:** 🔨 Draft — awaiting review
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved — C3 floor, S-3) · `02-syntax-exploration.md` v0.5 (evidence — §4.1 `unsafe php`, §4.5 whitelist, Scenario 9) · `03-syntax-design.md` v0.3.2 (approved — §3.7 symbol tiers, §4.7 interop, §2.12 whitelists) · `04-type-system.md` v0.2 (approved — D-33 adapters/status, no `any`, no `float`) · `05-packages-modules.md` v0.2 (approved — Composer vendoring/rewriting, root-only deps)

> **What this document decides:** the exact boundary between checked WPX and native PHP — the four interop surfaces, the formal `unsafe php` contract, the **whitelist registry format** (signatures, adapters, verification status), **native class references and Composer namespace rewriting**, **WP object handling**, value-crossing rules, exception behavior, and error codes **E-WPX252–255**. It closes the last Phase 2 deferrals: 03 §8's "interop boundary typing + whitelist file formats" and 04 D-33's "format details".
>
> **What it changes in approved docs (Appendix A):** `unsafe php` "verbatim" gains **one narrow, named exception** (installed-Composer prefixes are rewritten) and a **class-qualification rule** (absolute `\FQCN`, else E-WPX255) — 02 Scenario 9's `new LegacyCalculator()` was wrong for namespaced output and is fixed; whitelist files renamed `.txt` → `.toml` (their content format was always deferred to this milestone); 03's interop deferral row is closed; 04's stale line citations are corrected.

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Make the native boundary **typed where it is claimed to be typed** (whitelist signatures + guards), **honest where it cannot be** (warnings, `verified`/`unverified`), and **never a trap** (C3: raw PHP anywhere, Composer classes reachable), while deciding the format that makes the whitelist maintainable per WP/PHP release. |
| **Deliverables** | Decisions D-49…D-60 · four-surface taxonomy · `unsafe php` contract · whitelist registry schema · adapter + guard semantics · Composer/native-class rules · value-crossing table · exception policy · capability matrix · error registry E-WPX252–255 · hand walkthroughs with generated PHP · Appendix A doc edits |
| **Dependencies** | ✅ 01 v0.3 · ✅ 02 v0.5 · ✅ 03 v0.3.2 · ✅ 04 v0.2 · ✅ 05 v0.2 · **produces:** Phase 3 grammar/compilation input · Phase 6.4 migration context · Phase 8 (JS interop, deferred) |
| **Acceptance criteria** | ① every claimed-typed boundary has a runtime guard or a warning ② whitelist format is concrete enough to generate from ③ all 04 D-33 fields present ④ Composer rewriting consistent with 05 and Level-3 escape preserved ⑤ object types resolved-or-deferred with a destination ⑥ walkthroughs compile by hand ⑦ error codes have real failure modes ⑧ doc edits listed |
| **Testing** | Hand walkthroughs (§4, generated PHP shown) · failure matrix (§4.7) · C3 floor check (§5) · traceability to evidence (§6) · review cycle |

---

## 1. Scope: Decides vs Defers

**Decides now:** interop surfaces (§3.1) · `unsafe php` contract (§3.2) · native class refs + rewriting (§3.3) · WP object policy (§3.4) · whitelist schema (§3.5) · adapters + guards (§3.6) · provenance/audit (§3.7) · Composer (§3.8) · value crossing (§3.9) · exceptions (§3.10) · error registry (§3.12)

**Defers:**

| Topic | Goes to |
|---|---|
| Typed WP object wrappers (`Post`, `User`, `Term`, `WP_Query`) | **Phase 6** — no driving example (03 v0.2 removed object types from params; verified line 624) |
| JS/TS/React interop, `edit` half | Phase 8 (D-12) |
| Whitelist generator tooling + CI wiring | Phase 3 (build spec), Phase 9 (CLI) |
| Auto-generating typed bindings for Composer classes | post-v0.1 (binding generators are a project unto themselves) |
| `mixed`/`array<string, mixed>` types | not planned — 04 deleted `any`; untypable APIs use `unsafe php` |
| Nested `unsafe php` | never (meaningless: the block is already PHP) |
| `eval`/dynamic-call policy beyond PHP's own | not a WPX concern — inside `unsafe`, PHP's rules apply |

---

## 2. Decision Log — D-49 … D-60

| ID | Decision | Chosen | Evidence |
|----|----------|--------|----------|
| D-49 | Interop surfaces | **four: typed whitelist · `unsafe php` · Composer-native · (JS deferred)** — no fifth, no ambient PHP | §3.1 |
| D-50 | `unsafe php` contract | **statement-only · one-way variable binding · return via `return` · declarations forbidden · legal anywhere incl. output (warned)** | §3.2 |
| D-51 | Native class refs | **absolute `\FQCN` required (E-WPX255) · installed-package prefixes rewritten · `WPX\*` alias rewritten · unknown names pass through** | §3.3 |
| D-52 | WP object types | **wrappers deferred to Phase 6 · objects never bind to WPX variables · IDs cross between blocks** | §3.4 |
| D-53 | Whitelist registry | **TOML · per-release · exact per-overload · no `mixed`/`float`/`callable`/object params · call-site default insertion** | §3.5 |
| D-54 | Adapters | **closed set: `none`, `false→null`, `wp_error→Result` · every crossing guarded by `is_*`** | §3.6 |
| D-55 | Provenance | **`verified` requires a recorded audit · CI existence-check per release · `unverified` → E-WPX211** | §3.7 |
| D-56 | Composer | **root-only deps · library `[native.requires]` must be satisfied by the root · vendored + namespace-rewritten · no generated bindings** | §3.8 |
| D-57 | Value crossing | **decimal/datetime/email → string · no `float` ever · list/map → PHP array · record → assoc array · `Result` → helper object** | §3.9 |
| D-58 | Exceptions | **propagate to WP; `transaction` rolls back then rethrows; no WPX `try`; convert inside the block** | §3.10 |
| D-59 | Capability matrix | **per-surface can/cannot table is the honest contract** | §3.11 |
| D-60 | Error codes | **252 unresolved native dep · 253 unchecked crossing (warn) · 254 invalid whitelist entry · 255 unqualified class (warn)** | §3.12 |

---

## 3. Specification

### 3.1 The four interop surfaces (D-49)

| Surface | Checked? | Use for | Cost |
|---|---|---|---|
| **Typed whitelist call** — `get_option("blogdescription")`, `strlen(s)` | ✅ signatures, adapters, guards | WP core + PHP built-ins with a **typable** signature | one `is_*` guard per crossing |
| **`unsafe php { … }`** | ❌ verbatim PHP; warned | anything not covered — legacy classes, `$wpdb`, `eval`-free dynamic code, untypable APIs | visible `unsafe` + warning |
| **Composer-native** — `\Vendor\Pkg\Class` inside `unsafe php` | ❌ (the class API is unknown to WPX) | third-party libraries | vendored + rewritten (05) |
| *(JS/TS — Phase 8)* | — | `edit` halves | — |

**Never exposed:** ambient PHP calls outside these surfaces (`header()`, `session_*`, `mysqli_*` — 03 §3.7 tier 3), `mixed`/`any` values, implicit object handles, macro/reflection metaprogramming. There is **no fifth "slightly unsafe" mode** — either the signature is known and checked, or the code is visibly `unsafe`.

### 3.2 The `unsafe php` contract (D-50) — formalizing 02 §4.1

| Rule | Statement |
|---|---|
| **Position** | A **statement**, one or more per function/hook/endpoint body. **Not** at module level (declaration-only modules — 05 D-47). Legal in any body, **including inside `template {}`** (C3: no position is off-limits) — there it bypasses auto-escaping and adds the output warning. |
| **Not an expression** | No `let x = unsafe php { … }`. Values leave through `return` or by computing into a bound variable's **new PHP local** (not written back — see next row). |
| **Binding in (WPX → PHP)** | Every WPX local in scope is bound as `$name`. No globals, no `$this`, nothing else implicit. |
| **Binding out (PHP → WPX)** | **None.** The block cannot assign to WPX variables; it returns. One-way binding keeps the dataflow readable (S-4) and prevents unchecked writes into typed state. |
| **Return** | `return <php expr>;` returns from the **enclosing WPX function**. The function's declared type is the contract; if the PHP value does not match at runtime, PHP's own coercion/TypeError applies — and the compile emits **E-WPX253** (warning). |
| **Declarations** | **Forbidden**: a block cannot introduce a WPX-visible function, type, model, or constant. It is code, not a declaration surface. |
| **Nesting** | `unsafe php` inside `unsafe php` does not exist — the block is already PHP. |
| **Diagnostics** | Every block: `WPX-WARNING: unverified native code (file:line)` in build output and a comment in generated code (02 §4.1) + **E-WPX253** when a value crosses into a declared type (or output position). |
| **Libraries** | Allowed, but every occurrence is listed in the build summary (05 §3.1). |

### 3.3 Native class references and rewriting (D-51)

**Class names must be absolute** — `\LegacyCalculator`, `\Symfony\Uid\Uuid`. Generated files are namespaced (`namespace StudentManager;`), and PHP **does not** fall back to the global namespace for class names (unlike functions/constants). A bare `new LegacyCalculator()` would resolve to `StudentManager\LegacyCalculator` and fail at runtime. Emitting **E-WPX255** (warning) catches this at build time. *(This was a real defect in 02 Scenario 9 / 03 §4.7 — fixed there, Appendix A.)*

**Two compiler-known rewrites inside `unsafe php`** (the only exceptions to "verbatim"):

| Written in WPX | Emitted in PHP | Why |
|---|---|---|
| `\Symfony\Uid\Uuid` where `Symfony\Uid` is an installed Composer package prefix | `\StudentManager\Vendor\Symfony\Uid\Uuid` | the build rewrites vendored namespaces so two plugins can vendor the same library (05 D-38); the author keeps writing the **real** library name |
| `WPX\Result`, `WPX\Decimal`, `WPX\Util` | `\StudentManager\WPX\Result`, … | the per-artifact helper namespace (03 §3.6a) — lets native code construct `Result`/`Decimal` without hardcoding the artifact slug |

Everything else is byte-identical. **Unknown class names pass through unchanged** — they may be loaded by another plugin or PHP itself; that is Level 3, and the compiler does not pretend to know them (S-3).

### 3.4 WP object types (D-52) — deferred, with a defined v0.1 rule

- **Typed wrappers (`Post`, `User`, `Term`) are deferred to Phase 6.** Basis: 03 v0.2 already removed WP object types from endpoint params ("scalars/typed WPX values only", verified line 624), and no approved example needs one — the same "no driving example → do not design it" standard used for inheritance (04 D-25).
- **Until then, object values never bind to WPX variables.** They exist **inside a single `unsafe php` block** (a local `$post`), and **IDs are what cross** blocks/functions: `int` post ID, `int` user ID, `int` term ID. WP's own APIs are ID-centric, so this costs nothing today.
- Consequently **object-returning functions are not whitelisted** in v0.1 (`get_post`, `get_user_by`, …). `get_post_type(int): string?` is — it returns a scalar.
- A library or app that must manipulate a `WP_Post` does it inside one block, or passes the ID and re-fetches.

### 3.5 Whitelist registry (D-53)

Two files in the compiler repo, **TOML**, versioned per release: `wp-core-symbols.toml`, `php-core-symbols.toml` (renamed from `.txt` — the format was deferred to this milestone, so the extension was never a decision).

```toml
# wp-core-symbols.toml (excerpt)
schema = 1

[[release]]
wp    = "6.5"

  [[release.function]]
  symbol  = "get_option"
  params  = ["string", { type = "string", default = "\"\"" }]
  returns = "string"
  adapter = "none"
  status  = "verified"
  audit   = "wp-6.5/get_option"
  since   = "2.0"

  [[release.function]]
  symbol  = "get_post_type"
  params  = ["int"]
  returns = "string"
  adapter = "false→null"          # return type becomes string?
  status  = "verified"
  audit   = "wp-6.5/get_post_type"
  since   = "3.1"

  [[release.function]]
  symbol  = "wp_delete_term"
  params  = ["int", "string", "int", "bool"]
  returns = "bool"
  adapter = "wp_error→Result"     # return type becomes Result<bool>
  status  = "verified"
  audit   = "wp-6.5/wp_delete_term"
  since   = "2.3"
```

| Field | Rule |
|---|---|
| `symbol` | exact PHP name; **never renamed** (02 §4.1: WP/PHP symbols keep their real names) |
| `params` | WPX types only: `string` `int` `bool` `decimal` `datetime` `email` `list<T>` `map<K,V>` · **trailing** params may carry a literal default · **`mixed`, `float`, `callable`, and object types are rejected** (E-WPX254) |
| `returns` | a WPX type; with `wp_error→Result` this is the **success** type |
| `adapter` | one of the three (§3.6) |
| `status` | `verified` or `unverified` (§3.7) |
| `audit` | required iff `verified`; must resolve to an audit record |
| `since` | minimum WP/PHP version — lets the registry serve several declared minimums |

- **Overloads are separate entries**, keyed by arity. `current_user_can(string): bool` and `current_user_can(string, int): bool` are two rows; a symbol/arity with no row is **not whitelisted**.
- **Optional defaults are filled at the call site by the compiler.** WPX cannot inject defaults into WP's function, so `get_option("blogdescription")` compiles to `get_option('blogdescription', '')` — the declared default, not WP's `false`, is what the type promises. This is how 03's approved `return get_option("blogdescription")` in a `: string` function stays **true** rather than accidentally relying on the option existing. The entry describes the **WPX-facing** contract; where WP's own parameter is `mixed` (its `$default`), the compiler always supplies the typed default, so `mixed` never reaches WPX.
- **Untypable APIs are omitted on purpose** — `wp_insert_post` takes `array<string, mixed>` and returns `int|WP_Error`; `get_option`'s array overload; anything with `callable`. They are reachable through `unsafe php` (§4.4 shows the manual `WP_Error → Result` pattern). This is the honest alternative to `any`.
- **Project allowlists** (`wpx.toml [allowlists]`, **root only** — 05 D-45) add **symbol names**, not signatures: an allowlisted unknown symbol is callable as **unverified** (E-WPX211), never silently typed.

### 3.6 Adapters and crossing guards (D-54)

**Closed set of three** — anything else (e.g. `0→null`, `""→null`, `array→list`) is not expressible; use `unsafe php`:

| Adapter | Entry return | Emitted check | WPX type |
|---|---|---|---|
| `none` | `T` | value guard only | `T` |
| `false→null` | `T` (`T\|false` in PHP) | `if ($r === false) return null;` then guard | `T?` |
| `wp_error→Result` | `T` (`T\|WP_Error`) | `if (is_wp_error($r)) return Result::failure(code, msg);` then guard | `Result<T>` |

**Every crossing is guarded** — the compiler emits `is_string` / `is_int` / `is_bool` / `is_array` / `is_null` on the returned value (declared type decides which). A mismatch **throws a native `TypeError` naming the symbol** — same category as 04's E-WPX236 (program error, loud, never silent garbage). This is what makes "checked at the boundary" a fact rather than a claim (S-3): the *static* signature is proven cheaply at runtime on every call, at the cost of one predicate.

**No float crossing exists** (04 D-18): a PHP built-in whose parameter is `float` (`number_format`, `round`) is **not whitelisted for decimal arguments**; decimals are strings (§3.9) and money never touches float.

### 3.7 Provenance: verified vs unverified (D-55)

- `verified` = the signature/adapter was checked against the WP/PHP reference and recorded in `audit` (e.g. `wp-6.5/get_option`, linking to the doc URL and the audit date).
- CI (Phase 3) asserts, per supported release: the symbol **exists** (`function_exists`) and its **required-arity** call is possible — a removed/renamed core function cannot quietly rot in the registry.
- `unverified` entries are legal and useful (new APIs land before an audit) but **every call site emits E-WPX211** — the approved mechanism (03 D-13.2, 04 D-33). The compiler never presents an unverified signature as proven.
- Registry changes are **reviewed PRs** (03 D-13.2); a malformed entry (missing adapter/audit, forbidden type) fails the registry build with **E-WPX254**.

### 3.8 Composer packages (D-56)

Inherits 05's decisions: root-only `[dependencies]`, `composer install --no-scripts --no-plugins`, **namespace rewriting** (`Symfony\Uid` → `<ArtifactSlug>\Vendor\Symfony\Uid`), `composer audit` recorded, and the documented global-function/constant risk.

Adds:

- **No generated bindings.** WPX does not synthesize typed wrappers for third-party classes (a binding generator is its own project). Use the class inside `unsafe php` (§4.6) or write a **normal WPX function** that wraps it (§4.6's `new_reference`) — the wrapper's signature is then subject to the normal type rules.
- **Libraries may *require* native packages without declaring them.** A library manifest lists `[native.requires] "symfony/uid" = "^6"`; the **root app** must resolve each into its own `[dependencies]`. Build checks every library's `[native.requires]` ⊆ root's resolved Composer set — unsatisfied = **E-WPX252**. (Vendoring stays artifact-level and root-owned, consistent with 05 D-45's allowlist rule.)
- **Unresolved declared dependency** (missing `vendor/`, lock mismatch, unsatisfied library requirement) = **E-WPX252** at build — never a runtime "class not found" surprise for a *declared* dependency.
- **Unknown classes inside `unsafe php` are not an error** — they may belong to another plugin; PHP's autoloader decides at runtime (§3.3).

### 3.9 Value crossing (D-57)

| WPX value | In PHP | Notes |
|---|---|---|
| `string` / `email` | `string` | email is a `string` refinement; no separate native type |
| `int` | `int` (64-bit) | overflow is PHP's own (64-bit platform assumption stated in 04 §3.1) |
| `bool` | `bool` | whitelisted `bool` returns are values, not failures (`current_user_can`) |
| `decimal(p,s)` | **`string`** | bcmath-compatible; **never `float`** — 02 §4.2, 04 D-18 |
| `datetime` | `string` (ISO-8601) | parsing/formatting stays in WPX or is explicitly done natively |
| `list<T>` / `map<K,V>` | PHP `array` | copy-on-write; value semantics preserved (04 §3.14) |
| record | PHP associative `array` | structural; key order is not part of the type |
| `Result<T>` | `<ArtifactSlug>\WPX\Result` object | the **same class** across packages (05 §3.5); `WPX\Result` shorthand inside `unsafe php` |
| WP object (`$post`, …) | PHP object | **confined to one block**; IDs cross (§3.4) |

No implicit conversions at the boundary: a `decimal` handed to native code is a string, and native code returning a number for a `decimal` position is accepted only if the guard for `string` passes — otherwise a loud `TypeError` (annotate/normalize in PHP).

### 3.10 Exceptions (D-58)

- A PHP exception thrown inside `unsafe php` **propagates to WordPress's handler** exactly like a normal plugin — documented boundary behavior (03 §2.3, S-3). WPX has no `try`/`catch` (04's error model is `Result`).
- Inside a generated **`transaction`**, the body's existing `try/catch` **rolls back and rethrows** (03 §3.6) — native exceptions cannot leave a transaction half-committed.
- To convert a native failure into WPX's error model, **write the try/catch inside the block and return a `Result`** (§4.4). This keeps the conversion visible at the exact line where it happens.
- A guard failure (§3.6) is a native `TypeError` — deliberately the same category: loud, attributable, never a wrong value.

### 3.11 Capability matrix (D-59) — the honest contract

| Capability | Whitelist | `unsafe php` | Composer-native |
|---|---|---|---|
| Call WP/PHP functions | ✅ typed, guarded | ✅ | — |
| Register WP surface (endpoints/hooks/blocks) | ✅ via constructs only | ✅ (but **libraries**: E-WPX250) | — |
| Use `WP_Post`/`WP_User` objects | ❌ (Phase 6 wrappers) | ✅ inside one block | ✅ |
| Return objects to WPX variables | — | ❌ (IDs instead) | ❌ |
| Third-party classes | ❌ | ✅ | ✅ (rewritten) |
| Typed method signatures | ✅ functions only | ❌ | ❌ |
| Guaranteed no crash | ✅ guard → `TypeError` | ❌ warned | ❌ warned |
| Money/decimals | ✅ string-backed | ✅ (author's responsibility) | ✅ |

### 3.12 Error registry (E-WPX252–255)

| Code | Meaning | When |
|---|---|---|
| **E-WPX252** | declared/required native (Composer) dependency unresolved — missing vendor, lock mismatch, or a library's `[native.requires]` not satisfied by the root | build |
| **E-WPX253** | unchecked native crossing — `unsafe php` returns into a declared WPX type, or a block appears in output position (**warning**) | compile |
| **E-WPX254** | invalid whitelist entry — schema, forbidden type (`mixed`/`float`/`callable`/object), missing adapter/audit for `verified` | build (registry CI) |
| **E-WPX255** | unqualified class reference inside `unsafe php` (hint: `\Fully\Qualified`) (**warning**) | compile |

Existing codes are reused, not duplicated: unknown symbol = **E-WPX211**; type errors at call sites = **E-WPX230**; `Result` unused = **E-WPX213**. 256+ remain free.

---

## 4. Hand Walkthroughs (generated PHP shown)

**4.1 Whitelisted calls from 03 §4.7** — `get_option`, `strlen`:

```rust
fn blog_tagline(): string {
    return get_option("blogdescription")        // verified entry; default filled at call site
}

fn char_count(text: string): int {
    return strlen(text)                         // PHP tier-2 built-in
}
```

```php
function blog_tagline(): string {
    $__r = \get_option('blogdescription', '');
    if (!\is_string($__r)) { throw new \TypeError('get_option: expected string'); }
    return $__r;
}
function char_count(string $text): int {
    return \strlen($text);
}
```

✅ Signature true (default inserted) · guard emitted · no `float` · no `unsafe`.

**4.2 Adapter `false→null`** — 04 §3.5's `get_post_type`:

```rust
fn kind_of(post_id: int): string? {
    return get_post_type(post_id)
}
```

```php
function kind_of(int $post_id): ?string {
    $__r = \get_post_type($post_id);
    if ($__r === false) { return null; }
    if (!\is_string($__r)) { throw new \TypeError('get_post_type: expected string'); }
    return $__r;
}
```

✅ `null` means failed lookup (04's guard trace holds) · `false` never leaks as a value.

**4.3 `unsafe php` from 02 Scenario 9** — with the qualification/rewrite rules:

```rust
fn legacy_bonus(amount: decimal): decimal {
    unsafe php {
        // WPX-WARNING: unverified native code (bonus.wpx:8:5) [E-WPX253]
        $legacy = new \LegacyCalculator();
        return $legacy->compute($amount);      // decimal → PHP string
    }
}
```

```php
function legacy_bonus(string $amount): string {
    // WPX-WARNING: unverified native code (bonus.wpx:8:5) [E-WPX253]
    $legacy = new \LegacyCalculator();
    return $legacy->compute($amount);          // unchecked crossing (declared decimal)
}
```

✅ Absolute class name · verbatim interior · one warning per boundary · no `$` outside the block (03 D-6).

**4.4 Untypable API by hand** — `wp_insert_post` (`array<string,mixed>` in, `int|WP_Error` out) is **not** whitelistable; the adapter is written visibly:

```rust
fn create_draft(title: string): Result<int> {
    unsafe php {
        $result = \wp_insert_post([
            "post_title"  => $title,
            "post_status" => "draft",
            "post_type"   => "post",
        ], true);
        if (\is_wp_error($result)) {
            return WPX\Result::failure(
                $result->get_error_code(),
                $result->get_error_message()
            );
        }
        return WPX\Result::success((int) $result);
    }
}
```

✅ `WP_Error` becomes `Result` at the exact line · `WPX\Result` rewrites to `StudentManager\WPX\Result` · E-WPX253 warns (unchecked). **This is why the registry may omit APIs**: the escape is typed at the *function* signature even though the interior is not.

**4.5 Whitelisted `wp_error→Result` adapter** — where the signature *is* typable:

```rust
fn delete_tag(term_id: int): Result<bool> {
    return wp_delete_term(term_id, "post_tag", 0, true)
}
```

```php
function delete_tag(int $term_id): \StudentManager\WPX\Result {
    $__r = \wp_delete_term($term_id, 'post_tag', 0, true);
    if (\is_wp_error($__r)) {
        return \StudentManager\WPX\Result::failure($__r->get_error_code(), $__r->get_error_message());
    }
    if (!\is_bool($__r)) { throw new \TypeError('wp_delete_term: expected bool'); }
    return \StudentManager\WPX\Result::success($__r);
}
```

✅ `Result<bool>` composes with 03's `?`/`match` · failure codes are WP's own strings (03's `failure(code, msg)` shape).

**4.6 Composer class + rewriting** — app slug `student-manager`:

```rust
fn new_reference(): string {
    unsafe php {
        return (string) \Symfony\Uid\Uuid::v4();     // author writes the real library name
    }
}
```

```php
function new_reference(): string {
    // WPX-WARNING: unverified native code … [E-WPX253]
    return (string) \StudentManager\Vendor\Symfony\Uid\Uuid::v4();   // rewritten
}
```

✅ Real name in source · rewritten at build · unknown classes untouched · second plugin builds `ShopManager\Vendor\…` with no fatal (05's vendoring rule).

**4.7 Failure matrix:**

| Case | Result |
|---|---|
| `get_option` called with `int` | E-WPX230 (signature mismatch) |
| unknown symbol called directly | E-WPX211 warning (+ registry hint) |
| new `mixed`-returning symbol added to registry | E-WPX254 (registry CI) |
| `new LegacyCalculator()` inside `unsafe php` | E-WPX255 warning (hint `\LegacyCalculator`) |
| `unsafe php` returns array where `string` declared | compiles; guard not applied inside block — E-WPX253 warning, then PHP `TypeError` at runtime (`function(): string` return) |
| whitelisted call returns array where `string` declared (e.g. `get_option` on an array option) | **guard throws** `TypeError('get_option: expected string')` — loud, not garbage |
| `let x = unsafe php { … }` | syntax error (statement only, §3.2) |
| `unsafe php` at module level | rejected: modules are declaration-only (05 D-47) — code must live in a function/hook/endpoint body |
| library declares `[native.requires] "symfony/uid"`, root doesn't | **E-WPX252** |
| `$result = get_post($id); $result->post_title` in WPX | object bindings don't exist (D-52) — use `unsafe php` or an ID |
| exception thrown by `LegacyCalculator` in a `transaction` | rollback, then rethrow (03 §3.6) |

---

## 5. Constraint Audit (01 §7 step 3 — design-level; untested marked)

| Constraint | Check | Verdict |
|---|---|---|
| **C1 Safety** | every claimed-typed crossing is **guarded** (S-3 made literal) · `false`-on-failure mapped explicitly (§3.6) · `WP_Error` never silently swallowed (`Result` or `unsafe`) · no `float` for money · no objects in WPX state · `unsafe` always visible+warned · unverified symbols warn (E-WPX211) · allowlists root-only | ✅ design / ⚠️ **untested** |
| **C2 Performance** | one `is_*` predicate per whitelisted crossing (negligible vs DB/HTTP) · no reflection, no runtime registry · `unsafe php` compiles to itself · rewriting is build-time | ✅ design / ⚠️ **untested** |
| **C3 Power (never trapped)** | `unsafe php` legal in **every** body incl. output · Composer classes reachable by real name · unknown classes pass through · untypable APIs always callable natively · allowlists extend symbols · **nothing requires rewriting the file** | ✅ design / ⚠️ **untested** |
| **C4 Feasibility** | data-driven whitelist + code templates; guards/adapters are mechanical; rewriting is existing Strauss technique; CI existence check is `function_exists` | ✅ design / ⚠️ **untested** |

---

## 6. Traceability (01 §7)

| Rule | Evidence | New? |
|---|---|---|
| Four surfaces / no ambient PHP | 02 §4.1 raw PHP; 03 §3.7 tiers; 02 Scenario 9 | taxonomy **new**, surfaces evidenced |
| `unsafe php` = verbatim, one-way binding, return crosses | 02 §4.1 (rules table, verified) | formalization (2 rules tightened: statement-only, no writes back) |
| `$` marks native territory | 03 §2.2/D-6 (line 106) | ✅ evidenced |
| Whitelist + maintainer + reviewed PRs | 02 §4.5; 03 §2.12; 03 D-13.2 | ✅ evidenced |
| Signature + adapter + `verified`/`unverified` | **04 D-33, §3.5** (approved) | ✅ evidenced; format **new** |
| No `any`, no `float` | 04 D-16/D-18 | ✅ evidenced |
| Composer vendored + namespace-rewritten | **05 D-38, §3.4–3.5** | ✅ evidenced (consumed) |
| Helpers per artifact (`WPX\Result`) | 03 §3.6a; 05 §3.5 | ✅ evidenced |
| Absolute class names | PHP name-resolution fact; **02's example was wrong** (flagged/fixed) | **new** (defect fix) |
| WP object wrappers deferred | 03 §4.3 "object types removed" (line 624) + 03 §8 | deferral **evidenced** |
| Exceptions propagate / transaction rethrows | 02 §4.1; 03 §2.3; 03 §3.6 | ✅ evidenced |
| Codes 252–255 | free after 2.4's 240–251 | **new** |

---

## 7. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| Typed WP object wrappers (`Post`, `User`, `Term`, `WP_Query`) | **Phase 6** (no driving example; IDs are the v0.1 interface) |
| JS/TS/React interop | Phase 8 (D-12) |
| Whitelist generator + CI wiring | Phase 3 (build), Phase 9 (CLI) |
| Typed bindings for Composer classes | post-v0.1 |
| `mixed`/`array<string,mixed>` typing | not planned (would reintroduce `any`) |
| Project-level *signature* overrides (vs symbol allowlisting) | post-v0.1 — allowlists add names only |
| Audit-failure → build-failure policy | post-v0.1 (v0.1: record + warn, 05 §7) |
| `callable` parameters in the whitelist | post-v0.1 — hooks/filters are constructs; callbacks go to `unsafe php` |
| Nested `unsafe php` | never |

---

## 8. Acceptance Status (honest) + Citation Verification

| Criterion | Status |
|---|---|
| Every claimed-typed boundary guarded or warned (§3.6, §3.2) | ✅ |
| Whitelist format concrete enough to generate from (§3.5) | ✅ |
| All 04 D-33 fields present (signature, adapter, status) | ✅ |
| Composer rules consistent with 05 + Level 3 preserved (§3.8) | ✅ |
| Object types resolved-or-deferred with destination (§3.4, §7) | ✅ |
| Walkthroughs compile by hand (§4, generated PHP) | ✅ — and **one real defect found**: unqualified `new LegacyCalculator()` cannot work in namespaced output (fixed in 02/03) |
| Error codes have real failure modes (§3.12) | ✅ |
| Doc edits listed (Appendix A) | ✅ |
| **Reviewed and approved by owner** | ❌ not yet |
| Milestone 2.5 marked complete | ❌ not until approval |

**Citations checked against governing docs this round:**

| Claim | Where checked | Result |
|---|---|---|
| Level 3 = native interop; always available | 01 §8 table (line 196) | ✅ |
| C3 floor wording | 01 §3 (line 91) | ✅ |
| S-3 = warnings at interop, never false guarantees | 01 §6 (line 161) | ✅ |
| `unsafe php` = verbatim + one-way binding + return rule | 02 §4.1 rules table | ✅ |
| Scenario 9's class reference (the defect) | 02 Scenario 9, 3 styles | ✅ (all 3 fixed) |
| Whitelist maintainer + `E-WPX211` + project allowlist | 02 §4.5 | ✅ |
| Symbol tiers (WP / PHP / everything-else) | 03 §3.7 table | ✅ |
| §4.7 interop example (`get_option`, `strlen`, `unsafe php`) | 03 §4.7 | ✅ |
| "Object types removed" → deferred | 03 §4.3 (line 624) | ✅ |
| D-33 + adapter examples | 04 D-33, §3.5 | ✅ |
| Composer vendoring/rewriting + root-only allowlists | 05 D-38, §3.4–3.5, D-45 | ✅ |

---

## Appendix A — Edits to approved/evidence docs (docs only; no new language surface)

| Doc | Change | Reason |
|---|---|---|
| 02 v0.4 → **v0.5** | version + append-only changelog note | bookkeeping |
| 02 §4.1 "Parsing" row | names the one rewrite exception (installed-Composer prefixes) + absolute-class rule | consistency with §3.3 |
| 02 §4.1 "Diagnostics" row | adds E-WPX253 | new code |
| 02 Scenario 9 (3 styles) | `new LegacyCalculator()` → `new \LegacyCalculator()` | **real defect**: namespaced output does not fall back to global for classes |
| 02 §4.5 | `wp-core-symbols.txt` → `.toml`; `[allowlist]` → `[allowlists]` (root-only) | rename + 05 D-45 |
| 03 v0.3.1 → **v0.3.2** | version + note | bookkeeping |
| 03 §2.12 / §3.7 | whitelist files `.txt` → `.toml` (format: 2.5 §3.5) | rename |
| 03 §4.7 / capstone | `new LegacyCalculator()` → `new \LegacyCalculator()` | same defect |
| 03 §8 | interop row closed (typing + format resolved); object wrappers → **Phase 6** | milestone completion |
| 04 v0.2 | stale 03 line citations corrected (601→**608**, 284→**287**, 416/418→**418/423** after v0.3.2's shift); governing-doc versions updated | honesty |

---

*Next: Phase 2 is **complete** on approval of 2.5 → **Phase 3 — Language Specification** (grammar, compilation rules, whitelist generator, build spec).*

*See also: [01](01-language-philosophy.md) · [02](02-syntax-exploration.md) · [03](03-syntax-design.md) · [04](04-type-system.md) · [05](05-packages-modules.md) · [../../PROGRESS.md](../../PROGRESS.md)*
