# WPX Language Specification — 3.5 Compilation Rules

**Version:** 0.1 (Approved)
**Phase:** 3 — Language Specification
**Status:** ✅ Approved (v0.1 approved by owner as drafted)
**Base:** Style C (**Natural**) · **Governing docs:** `03-syntax-design.md` v0.3.3 (approved — §3.6 locking Result/`?`/transaction/decimal compilation) · `04-type-system.md` v0.3 (approved — scale rules, equality helper) · `05-packages-modules.md` v0.3 (approved — namespaces, build output, gates) · `06-native-interop.md` v0.2 (approved — guard/adapter generation shapes, `unsafe php` rewriting) · **`01-formal-grammar.md` v0.3 (approved — block `permission` production)** · **`02-semantics.md` v0.1 (approved — exit tables, pipeline; Appendix B errata)** · `03-type-rules.md` v0.1 (approved) · `04-security-semantics.md` v0.1 (approved — checks whose mechanics are fixed here)

> **What this document is:** the **normative compilation rules** of WPX v0.1 — how every construct lowers to PHP: artifact layout and bootstrap, registration generation, function/class/model shapes, the four vendored helpers (`Result`, `Decimal`, `Util`, `Query`), `?` and `transaction` expansion, decimal/int arithmetic generation (including overflow and division-by-zero), conversion generation, endpoint pipeline generation and status mapping, response serialization, query-descriptor and SQL generation, model persistence (tables and post_meta), template/admin/block generation, hook/filter/postType registration, and whitelist/`unsafe php` generation.
>
> **What it is not:** meanings (**3.2**), type rules (**3.3**), security policy (**3.4** — this document implements its checks, it does not choose them), supported versions (**3.6**). Round-trip fidelity to WPX source text is **not** required; behavioural equivalence to §§3.2–3.4 plus the shapes below is.

> **v0.1 draft note (decisions taken here, D-117…D-130; Phase 3 review fixes D-161…D-168):**
> 1. **Layout follows 05 §3.5 exactly**; registrations execute from a generated sequence file in import order — *not* autoload/file order (D-117).
> 2. **Header comment + two runtime gates** (activation/load) generate as 05 §3.6 specifies. Because the WP floor is now **6.5**, core's `Requires Plugins:` is always emitted (no dual path); activation **refuses on multisite** with a clear notice (3.6 §9) (D-118, D-170).
> 3. **A runtime `Query` descriptor is the fourth vendored helper** alongside `Result`/`Decimal`/`Util`; every query site builds/extends it, and evaluation calls the model's `fetch`/`count`. CRUD still lowers inline (D-119, D-163).
> 4. **`?`/`transaction` expand as 03 §3.6(b)/(c)**, with the non-`Result` transaction context rethrowing after rollback (3.2 §8.4) (D-120).
> 5. **Decimal ops call the vendored `Decimal` with the static scale**; `int` ops are native PHP (overflow follows PHP promotion to float — a documented leak, failing loudly at typed boundaries); runtime ÷0 throws the E-WPX236 `\DivisionByZeroError`. Inside a `transaction`, that program error rolls back and **rethrows** (it is a `\Error`, not a `\Exception`) (D-121, D-162).
> 6. **Conversions generate explicit parse code**; literal arguments fold at compile time to embedded literals (D-122).
> 7. **Endpoints generate** a `permission_callback` + a handler implementing the 3.2 §10.2 pipeline verbatim. Success is **200**; a `failure`/`WP_Error` is mapped by code to **400/403/404/500** (not a blanket 500), and CSRF verification is non-dying (3.4 §5) (D-123, D-161).
> 8. **Serialization** is fixed field-by-field (decimal→string at carried scale, datetime→UTC `Y-m-d H:i:s`, selected-fields-only for records); the pagination envelope carries `total` (3.3 §11.5) (D-124).
> 9. **Query SQL is built through the `Query` descriptor with bound parameters**, schema-only identifiers, and a **primary-key tie-breaker**; nullable predicates use `IS NULL`/`IS NOT NULL`; `post_meta` models have no query/lock surface (E-WPX268) (D-125, D-163).
> 10. **Persistence generation** covers DDL type mapping (nullable columns included), prepared CRUD, `post_meta` mapping, failure codes `validation_failed`/`db_error`/`not_found`/`transaction_failed`, a documented `save()` stale-write hazard, and the uninstall rule for post-meta content (D-126, D-164).
> 11. **Templates generate string concatenation** with the 3.4 escaping calls per context; `raw()` passes through; void HTML elements render without a closing tag; `bool` is not renderable (3.3 §14.3) (D-127).
> 12. **Registrations attach to WordPress lifecycle actions:** REST → `rest_api_init`, post types/blocks → `init` (priority 9), admin pages → `admin_menu` (priority 9); declared hooks/filters register at load, priority 10, declared arity. A hook/filter type mismatch is **non-fatal** (action skipped; filter returns its first argument) (D-128, D-165, D-166).
> 13. **`unsafe php` passes through verbatim** with its warning comment. Unqualified class names are **left unchanged and warned (E-WPX255)** — they are not rewritten into the WPX namespace (06 §3.3); whitelist calls generate guard/adapter code per 06 (D-129, D-168).
> 14. **Every generated file** declares `strict_types=1`, carries `// wpx:` source comments (S-4), and omits the closing `?>`; WPX identifiers that are PHP reserved words are mangled and case-insensitive PHP collisions are rejected (D-130, D-167).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Define the WPX→PHP lowering completely enough that two independent implementations generate behaviourally identical plugins, formalizing 03 §3.6 and 06 §4's shapes against 3.2's exit/pipeline tables and 3.4's checks. |
| **Deliverables** | D-117…D-130 + D-161…D-168 · layout/bootstrap/gates (§3) · naming/types (§4) · functions/classes (§5) · helpers + `?`/transaction (§6) · arithmetic/conversions (§7) · endpoints + serialization (§8) · query SQL (§9) · persistence (§10) · templates/admin/blocks (§11) · hooks/filters/postTypes (§12) · whitelist/`unsafe php` (§13) · worked sketches (§14) · traceability (§15) · deferrals (§16) · acceptance (§17) · Appendix A |
| **Dependencies** | ✅ 03 v0.3.3 · ✅ 04 v0.3 · ✅ 05 v0.3 · ✅ 06 v0.2 · ✅ 3.1 v0.3 · ✅ 3.2 v0.1 · 🔨 3.3/3.4 v0.1 (drafts) · **produces:** Phase 5 compiler (5.5 code generation), Phase 4.2 WPIR lowering targets |
| **Acceptance criteria** | ① every construct in 3.1 §5 has a lowering ② 3.2's exit/pipeline tables and 3.4's check matrix are implemented step-for-step ③ generated code is deterministic (sorted output, stable ordering in SQL) ④ no runtime helper beyond the four vendored classes (`Result`, `Decimal`, `Util`, `Query`) ⑤ PHP snippets are illustrative of shape, with the *behavioural* requirements normative ⑥ citations by section ID only ⑦ no new WPX surface |
| **Testing** | **Inspection only** — no compiler exists. Snippets are hand-written shapes following 03 §3.6/06 §4; claims are **untested** until Phase 5 generates real output and Phase 7/10 execute it on WordPress. Divergence between a snippet and a rule is a defect in the snippet. |

---

## 1. Scope: Decides vs Defers

**Decides now:** artifact layout and bootstrap sequence (§3) · header/gate generation incl. multisite refusal (§3) · PHP naming/type mapping and identifier mangling (§4) · fn/class lowering (§5) · the four helpers (`Result`/`Decimal`/`Util`/`Query`) and `?`/transaction expansion (§6) · arithmetic, overflow, ÷0, and conversion generation incl. `slice` bounds (§7) · endpoint handler generation, status mapping, error payloads (§8) · serialization shapes (§8) · query-descriptor generation, SQL, null predicates, ordering determinism, `post_meta` boundaries (§9) · DDL mapping (nullability) and CRUD generation for tables and post_meta, failure codes, `save()` hazard, uninstall (§10) · template/admin/block generation incl. attribute guards and block permission (§11) · hook/filter/postType registration incl. WP action mapping and non-fatal mismatch policy (§12) · whitelist guard/adapter and `unsafe php` pass-through generation (§13).

**Defers:**

| Topic | Goes to |
|---|---|
| WPIR shape, compiler passes, incremental builds, caching | Phase 4.1/4.2, 5.1 |
| Diagnostic formatting, source maps | Phase 4.3 |
| Gutenberg `edit` (JS/TS) generation | Phase 8 (D-12) |
| Schema migration on update (`dbDelta` evolution) | Phase 6.4 (3.2 §4.4) |
| Automatic `updated_at` maintenance | Phase 6.4 (3.2 D-84: `auto` is create-time only in v0.1; generation must not rewrite `auto` fields on `save()`) |
| Secondary indexes / index declaration | Phase 6.4 (v0.1 emits none; `string`→`longtext` is not indexable without a prefix) |
| Optimistic concurrency / `save()` version checks | Phase 6.4 (v0.1 documents the stale-overwrite hazard, §10.2) |
| `post_meta` bulk/uninstall semantics beyond §10.2 | Phase 6.4 |
| Query-result caching, pagination cursors | post-v0.1 |
| Performance budgets/benchmarks for generated code | Phase 7 |

---

## 2. Decision Log — D-117 … D-130, D-161 … D-168

| ID | Decision | Chosen | Where |
|----|----------|--------|-------|
| D-117 | Artifact layout & registration sequence | **05 §3.5 layout verbatim; generated registration functions attach to WP lifecycle actions in import order (depth-first), independent of sorted autoload order** | §3 |
| D-118 | Header & gates | **header comment from `header{}` (+ `Requires Plugins:` always, WP floor 6.5); activation gate refuses on multisite, load gate skips+notices (05 §3.6)** | §3 |
| D-119 | Runtime helpers | **`Result`/`Decimal`/`Util`/`Query` are vendored; query sites build the descriptor and evaluation calls `Model::fetch`/`count`; CRUD lowers inline** | §4/§6/§9/§10 |
| D-120 | `?`/`transaction` expansion | **closure-wrapped transaction with commit/rollback outcome tuple (03 §3.6c); non-`Result` context rethrows after rollback** | §6 |
| D-121 | Arithmetic generation | **decimal via `Decimal` helper with static scale; int native; ÷0 ⇒ `DivisionByZeroError("WPX236: …")`; overflow = PHP promotion (documented)** | §7 |
| D-122 | Conversion generation | **explicit parse snippets; literal args folded at compile time; range-checked `int`** | §7 |
| D-123 | Endpoint generation | **`register_rest_route` + permission callback + inline pipeline; 200 on success; `WP_Error` status mapped by code (400/403/404/500)** | §8 |
| D-124 | Serialization | **field-wise boundary conversion, declaration/select key order, decimal/datetime string forms, envelope `total`** | §8 |
| D-125 | Query SQL | **`Query` descriptor + `$wpdb->prepare`; `%d/%s` by field type; PK tie-breaker; `IS NULL`/`IS NOT NULL`; default PK ordering** | §9 |
| D-126 | Persistence | **DDL mapping incl. nullability; prepared CRUD; post_meta via WP meta API; failure codes `validation_failed`/`db_error`/`not_found`/`transaction_failed`** | §10 |
| D-127 | Template generation | **concatenation buffer; per-context esc_* calls; void elements unclosed; `table of`→`foreach`; no `bool` output** | §11 |
| D-128 | Registrations | **WP action mapping (`rest_api_init`, `init` 9, `admin_menu` 9); hooks/filters priority 10, accepted-args = declared arity; block permission + attribute schema; postType args passthrough** | §11/§12 |
| D-129 | Native generation | **verbatim `unsafe php` + warning comment; unqualified class names left unchanged (E-WPX255); guard/adapter snippets per 06 §4** | §13 |
| D-130 | File hygiene | **`strict_types=1` everywhere, `// wpx: file:line` comments, no closing `?>`; identifier mangling for PHP reserved words** | §4 |
| D-161 | HTTP status mapping | **`validation_failed`→400, `permission`/CSRF→403, `not_found`→404, `db_error`/`transaction_failed`→500, any other user code→400; success 200** | §8 |
| D-162 | Transaction exceptions | **`\Error` (incl. the E-WPX236 division error) rolls back and rethrows; `\Exception` rolls back, is logged, and becomes a generic `failure("transaction_failed", …)` in a `Result`/endpoint context — in a non-`Result` context it is rethrown after logging (no message leak)** | §6/§7 |
| D-163 | Query representation & `post_meta` | **runtime `Query` descriptor; `post_meta` model query/chain/lock is E-WPX268 (compile)** | §9/§10 |
| D-164 | Column/row edges | **nullable columns use SQL `NULL` and predicates emit `IS NULL`/`IS NOT NULL`; documented `save()` stale-overwrite hazard and post-meta uninstall rule** | §9/§10 |
| D-165 | WP registration actions | **REST→`rest_api_init`; post types+blocks→`init` priority 9; admin pages→`admin_menu` priority 9 (before user code at 10)** | §3/§11/§12 |
| D-166 | Hook/filter mismatch | **non-fatal: an action callback logs and skips; a filter logs and returns its first argument unchanged (never a fatal `TypeError`)** | §12 |
| D-167 | Identifier mangling | **PHP reserved words get a `__wpx` suffix; WPX names equal under ASCII case-folding within one PHP namespace are E-WPX251; `$__wpx_params` is positional** | §4/§9 |
| D-168 | `unsafe php` names | **unqualified class names are left verbatim and warned E-WPX255 (not rewritten to the current namespace); `\`/`WPX\` names untouched** | §13 |

**Cost classification:** inline-vs-helper lowering (D-119), the transaction expansion (D-120), serialization/status choices (D-123/D-124), SQL determinism (D-125), and the DDL mapping (D-126) are **locked** — they determine the generated plugin's behaviour and DB footprint. Snippet-level details (variable names, comment placement beyond S-4) are **illustrative**; the behaviours named around them are normative.

---

## 3. Artifact Layout, Bootstrap, Gates (D-117, D-118, D-170)

Layout (05 §3.5, normative here): `dist/<slug>/` containing `<slug>.php` (bootstrap: header comment, guards, autoload require, registrations require), `wpx/vendor/{Result,Decimal,Util,Query}.php` (once per artifact, `<RootSlug>\WPX\…`), `vendor/…` (namespace-rewritten Composer libs), `src/…` (compiled PHP per package file), `wpx/autoload.php` (sorted deterministic class map), `assets/` (empty in v0.1).

**Registration sequence and WP lifecycle (D-117, D-165).** Files are *loaded* via the sorted autoload map, but registration is **attached** to the WordPress action where the API is legal, and the attached callback runs when WordPress fires it. Within each callback, constructs run in **import order, depth-first, declaration order within a file** (3.2 §4.3). File-load order must never be used to infer registration order (05 §3.2).

| Construct | WordPress action (priority) |
|---|---|
| REST routes (`endpoint`) | `rest_api_init` |
| Post types (`postType`) | `init`, priority **9** |
| Taxonomies (`taxonomy`, D-172) | `init`, priority **9** (same callback, registered after post types) |
| Blocks (`block`) | `init`, priority **9** (same callback as post types, post types registered first) |
| Admin pages (`admin_page`) | `admin_menu`, priority **9** |
| WPX `hook` / `filter` declarations | registered at plugin load (the `add_action`/`add_filter` calls themselves), priority 10 (or a declared leading `priority:` line, D-171), declared arity |
| Activation / uninstall | `register_activation_hook` / `register_uninstall_hook` |

Priority 9 on `init`/`admin_menu` ensures WPX's generated registrations run before the conventional user-code priority 10, so a theme/plugin filter attached at 10 sees them. (3.2 §4.3's "at load" is the semantic *side-effect* order; this table is the mechanical mapping — recorded as erratum 3.2 Appendix B.)

**Header comment** (from the root `header{}`, 3.2 §4.4): plugin name, version, `Requires PHP:`, `Requires at least:`, and `Requires Plugins:` (slugs from `[requires.plugins]`, 05 §3.6). Because the supported WordPress floor is **6.5** (3.6 §4), the header line is always available; there is no conditional dual path (D-118, D-170).

**Gates** (05 §3.6, generated): at **activation**, the requirement check runs first — missing/incompatible ⇒ activation blocked with a message (E-WPX247), then the **multisite refusal** (`is_multisite()` ⇒ deactivate the plugin / `wp_die` with a clear "WPX v0.1 does not support multisite" notice; 3.6 §9), then `dbDelta` (§10). At **load** (`plugins_loaded`), a failed check skips *all* registrations and shows an admin notice (vanilla load; the site keeps working). Deactivation is a no-op; uninstall reads `drop_on_uninstall` from the root header (3.2 §4.4) and follows §10.2's post-meta rule.

---

## 4. Naming, Type Mapping, File Hygiene (D-119, D-130, D-167)

Namespaces are per-package slug-normalized (05 §3.5: `student-manager` → `StudentManager\…`; digit-leading segments get an `N` prefix). WPX declarations map as: class/model `Foo` → PHP class `Foo` in its package namespace; `fn bar` → PHP function `bar()` in the package namespace; methods → instance methods. Registration glue references them fully-qualified.

**Identifier mangling and PHP name rules (D-167).** PHP's function/class/method names are **case-insensitive**, and a PHP **reserved word** cannot be a function/class name. Generation therefore:

1. **Mangles reserved words:** a WPX identifier that is a PHP reserved word (case-insensitive; list shipped per target PHP branch, 06 §3.5) is emitted with a `__wpx` suffix — `list` → `list__wpx`, `print` → `print__wpx`, `match` → `match__wpx`. References in generated code use the mangled name; the user's source is unchanged. (Property/method names that PHP allows verbatim may be left, but the suffix is applied uniformly for determinism.)
2. **Rejects case-insensitive collisions:** two WPX declarations in the same PHP namespace whose emitted names are equal under ASCII case-folding (`is_Full` vs `is_full`) would collide in PHP; this is **E-WPX251** at compile (05 §3.3; artifact-global collision), never a silent merge or an unpredictable autoload winner.
3. **Never emits compiler temporaries that collide:** all temporaries use `$__wpx…`; the mangling above applies only to user-declared names.

| WPX type | PHP type | Notes |
|---|---|---|
| `int` | `int` | |
| `string`, `email`, `datetime` | `string` | datetime values are UTC `Y-m-d H:i:s` strings (06 §3.9) |
| `bool` | `bool` | (database/meta boundaries convert, §10) |
| `decimal`, `decimal(p,s)` | `string` | canonical decimal string at the value's scale; `p` not enforced in PHP (§10 DDL only) |
| `list<T>`, `map<K,V>`, records | `array` | records/maps are associative arrays; lists are sequential |
| `T?` | `?T` (nullable) | `null` is PHP `null` |
| `Result<T>` | `<RootSlug>\WPX\Result` | one class per artifact (05 §3.5) |
| `Query<T>` | `<RootSlug>\WPX\Query` | one descriptor class per artifact; carries model class + SQL fragments + bound params + row-projection metadata (§9) |
| instances | the generated class | §5 |
| `void` | `void` (returns) | §5 |

Every generated file starts `declare(strict_types=1);` (06 §3.10), carries `// wpx: <file>:<line>` comments mapping constructs to source (S-4), and has **no closing `?>`**. Generated variable names for compiler temporaries use a `$__wpx` prefix to avoid colliding with snapshot-bound `unsafe php` locals.

---

## 5. Functions and Classes (D-119)

- `fn name(params): Ret { … }` → a namespaced PHP function with typed parameters/return per §4; omitted return ⇒ `: void`. Bodies lower statement-by-statement per §6–§7 and 3.2's evaluation order (left-to-right, once — generation must not reorder side-effecting expressions).
- `class` → a PHP class: `let` fields become typed public properties, `const` fields become `public readonly` typed properties (set in the generated constructor), methods become instance methods with `self` → `$this`. The constructor takes fields positionally in declaration order; trailing defaulted fields are optional parameters carrying their default expressions (§10.2 of 3.3); required-after-optional is rejected earlier (E-WPX260).
- Business methods on models generate identically (instance methods on the model class, §10).
- Value semantics for `list`/`map`/records come free from PHP arrays (copy-on-write, 3.2 §6.4): generation assigns arrays directly; `push` → `$arr[] = …` (own copy), map set → `$arr[$k] = …`. Structural `==` on arrays lowers to `Util::same($a, $b)` (04 §3.14), never PHP `==`/`===` directly.

---

## 6. `Result`, `?`, `transaction` (D-120, D-162, D-163)

The **four** vendored helpers are emitted once per artifact under `<RootSlug>\WPX\`:

- **`Result`** (03 §3.6a shape): final class, `success(mixed)` / `failure(string $code, string $message)` wrapping `WP_Error`, `is_ok()`, `value()`, `error()`. `success()` builds `Result<void>` (value `null`).
- **`Decimal`**: static string-math — `add/sub/mul/div(string,string,int $scale): string`, comparisons `lt/lte/gt/gte/eq/neq(string,string): bool`, `from_int`, `parse(string): ?string` (canonicalizes or `null`), `round(string,int): string` (half-up). Uses bcmath when the extension is present, else the vendored pure-PHP fallback (03 D-10); never float.
- **`Util::same(mixed,mixed): bool`**: structural equality for arrays (order-sensitive lists, key-based maps), numeric for decimal strings, strict elsewhere (04 §3.14).
- **`Query`** (immutable descriptor, D-163): holds the model class name, the accumulated SQL fragments (`where` conditions, `order` keys, `select` list, `limit`/`page`), the bound-parameter array, and the row-projection metadata. Its methods (`where/select/order/page/limit`) return a **new** descriptor (so a stored `Query<T>` is a value and re-evaluates independently, 3.2 §9.4); the model class supplies `fetch(Query): array` and `count(Query): int`. The descriptor never interpolates values into SQL — values remain bound parameters (3.4 §10).

**`?` expansion** (03 §3.6b, per site):

```php
$__wpx_r = <expr>;                       // Result
if (!$__wpx_r->is_ok()) { return $__wpx_r; }   // or the §6 transaction outcome when inside one
$x = $__wpx_r->value();
```

**`transaction` expansion** (03 §3.6c, adapted to 3.2 §8.4's table and D-162): `$wpdb->query("START TRANSACTION")`, the body as a closure returning `['commit', $end]` / `['rollback', $failure]` on *every* exit (WPX `return`, `?` propagation, normal fall-through). The catch is **split by class**:

```php
} catch (\Error $e) {                              // program errors: TypeError, DivisionByZeroError (E-WPX236), …
    return ['rollback', ['rethrow', $e]];           // rollback, then rethrow unchanged
} catch (\Exception $e) {                           // environmental/user exceptions (e.g. unsafe php)
    \error_log('WPX transaction failed: ' . $e->getMessage());
    return ['rollback', Result::failure("transaction_failed", "The transaction could not be completed.")];
}
```

Then `COMMIT` on commit; on rollback issue `ROLLBACK` and either **rethrow** the carried `\Error` (non-`Result` context, or the general program-error rule), **rethrow** a logged `\Exception` when the enclosing body is non-`Result`/non-endpoint (3.2 §8.4; 06 §3.10), or return the carried `failure`. A `\Throwable` that is neither `\Error` nor `\Exception` (only possible from exotic native code) is treated as `\Error`: rollback + rethrow. **No `$e->getMessage()` ever reaches the client** (no path/SQL leakage); the generic message is fixed. E-WPX236 (division by zero) is a `\Error` and therefore rethrows even inside a `Result`-returning transaction (3.3 §16.1). Nested transactions are E-WPX219 (compile).

---

## 7. Arithmetic and Conversions (D-121, D-122)

- **Decimal operators** → `Decimal::add($a, $b, <scale>)` etc. with the *static* scale from 3.3 §8.2 (from operand types; where a bare decimal flows, the operand's carried scale is read at runtime — the helper receives the computed scale). Int operands widen via `Decimal::from_int` first. Comparisons → `Decimal::lt/...`; equality numeric (scale-insensitive).
- **Int operators** → native PHP `+ - *`. **Overflow follows PHP**: an overflowing int operation promotes to `float`; at any typed boundary (typed return/property/parameter under `strict_types`) that fails loudly with a `TypeError` — never a silent wrap. This leak is documented, not hidden (Appendix A.2).
- **Division**: int `/` → `intdiv`-equivalent truncation with a generated zero check first; decimal `/` → `Decimal::div` with a zero check. Runtime zero (either) throws `\DivisionByZeroError("WPX236: division by zero")` (the checker rejects literal zero at compile time, E-WPX232). In a REST handler outside a transaction the exception escapes to WordPress ⇒ 500; in hooks/render it aborts the callback (3.3 §8.3). **Inside a `transaction` it is an `\Error`, so §6's `\Error` branch rolls back and rethrows** (it is never converted to `transaction_failed`, D-162).
- **Conversions** (3.3 §9): `int(s)` ⇒ regex `^[+-]?\d+$` + range check against `PHP_INT_MIN/MAX` (out of range ⇒ `null`) then cast; `decimal(s)` ⇒ `Decimal::parse`; `datetime(s)` ⇒ `DateTimeImmutable` parse of ISO-8601-with-offset or `Y-m-d H:i:s`, normalized to UTC string; `email(s)` ⇒ `filter_var($s, FILTER_VALIDATE_EMAIL) !== false`. Literal arguments are **folded at compile time** to the parsed literal (or E-WPX261). `string(v)` ⇒ cast for `int`, carried-scale string for `decimal`, UTC string for `datetime`, identity otherwise.
- **`string.slice(start, end)`** ⇒ `mb_substr` over code points with indices **clamped** to `[0, length]`; `start ≥ end` after clamping ⇒ `""`. `length()` ⇒ `mb_strlen` (code points).
- **Sanitizer stages** (for §8): `trim`→`trim`, `strip_tags`→`strip_tags`, `lower`→`mb_strtolower`, `upper`→`mb_strtoupper`, `text`→`sanitize_text_field`.

---

## 8. Endpoints and Serialization (D-123, D-124, D-160, D-161)

Each `endpoint` generates: `register_rest_route('<slug>/<api>', '<path>', [ 'methods' => …, 'callback' => <fn>, 'permission_callback' => <fn> ])` inside its registration function (§3), with `{name}` placeholders converted to WP route regexes matching one non-empty segment (3.2 §10.3; exact regex shape is an implementation detail as long as the match semantics hold).

The **permission callback** returns `true` for `permission: public`, else `current_user_can('<cap>')`. The **handler** implements 3.2 §10.2's pipeline inline, in order:

1. bind path parameters from **`$request->get_url_params()`** (not `get_param` — WordPress's `get_parameter_order()` is JSON → POST → GET → URL → defaults, so a query-string value would shadow a path placeholder; `get_url_params()` is the route-bound map). WP has percent-decoded them; bind each as an immutable `string` (3.2 §10.3);
2. `csrf` verification per 3.4 §5 using **side-effect-free** `wp_verify_nonce($nonce, action)` (nonce read from the request, never `$_REQUEST`); failure ⇒ `WP_Error('csrf_failed', …, ['status' => 403])`. `core` ⇒ comment only. **Never** `check_admin_referer`/`check_ajax_referer` (they `wp_die`, D-160);
3. `params` binding: `$request->get_param(name)` converted per declared type (the §7 conversion snippets; absent ⇒ default/`null`/400, malformed ⇒ 400 — 3.2 §10.4 table); `paginate` locals clamped (`page ≥ 1`; `1 ≤ per_page ≤ max`, default `N` — 3.2 §10.5);
4. `sanitize` stages applied to the raw string values (non-scalar request values read as `""` for sanitize/validate purposes);
5. `validate` collect-all: per field, `required`/`string(min,max)` via `mb_strlen`, `email` via `FILTER_VALIDATE_EMAIL`; any error ⇒ `WP_Error('validation_failed', 'Validation failed.', ['status' => 400, 'fields' => $errors])` with messages `"{field} is required."`, `"{field} must be between {min} and {max} characters."`, `"{field} must be a valid email address."`;
6. the body statements; `?` failures and a returned `failure(...)` reach the boundary as `WP_Error($code, $message)`; the HTTP status is chosen by the **mapping below**, not a blanket 500;
7. **boundary**: `Result` success ⇒ the value; a `Query` ⇒ evaluated (§9) with the envelope record when `paginate:` is declared; anything else ⇒ the value; no return ⇒ empty 200. Success status is **200** uniformly in v0.1.

**Failure → HTTP status (D-161).** `failure(code, msg)` becomes `WP_Error($code, $msg)`; the REST response status is the mapped value (an explicit `['status']` on a `WP_Error` wins):

| Code | Status |
|---|---|
| `validation_failed` | **400** |
| `permission` / CSRF failures (raised by the pipeline, not by `failure`) | **403** |
| `not_found` | **404** |
| `db_error`, `transaction_failed` | **500** |
| any other user-declared failure code | **400** (client-visible failure default; a code that is a server fault should be renamed, not defaulted to 5xx) |

**Serialization** (§8 boundary): model instances → associative arrays of the fields *present* (all fields, or the `select`ed subset for records) in declaration/select order; `decimal` → its string at carried scale; `datetime` → UTC `Y-m-d H:i:s`; `email`/`string`/`int`/`bool` native; `list`/`map`/records → PHP arrays (WP REST JSON-encodes); the envelope → `{ items, page, per_page, total }` where `total` is `Model::count(query-without-limit)` (the unpaginated row count, 3.3 §11.5). `input(name)` generates `$request->get_param(name)` scalar-guarded to `string?` (3.3 §5.1). Note: `bool` is a valid *JSON* field but is **not** a valid template output (3.3 §14.3); serialization and rendering are different boundaries.

---

## 9. Query Descriptor and SQL Generation (D-125, D-163)

A query chain does **not** lower to loose inline SQL strings. `Type.all()` constructs a `<RootSlug>\WPX\Query` descriptor (D-163) carrying the model class, accumulated `where` conditions, `order` keys, `select` projection, and `limit`/`page`; each chain method returns a new descriptor. At an evaluation position (3.2 §9.4) the generated call is `Model::fetch($query)` (list) or `Model::count($query)` (scalar); `Model` builds the SQL from the descriptor's schema-validated parts. Values stay in a **positional** `$__wpx_params` array (the descriptor's `params` is a `list`, not an assoc map) and are spread into `$wpdb->prepare($sql, ...$__wpx_params)` (D-167).

- **Predicates**: a field comparison renders `` `field` <op> <placeholder> ``; op map `==`→`=`, `!=`→`<>`, `< <= > >=` identity. `&&`/`||` join with `AND`/`OR`, parenthesized as grouped. Placeholders: `%d` for `int`/`bool` (bool as 1/0) fields, `%s` for `string`/`email`/`decimal`/`datetime`. Identifiers are backtick-quoted **from the schema only** (3.4 §10).
- **Null predicates (D-164)**: `where(field == null)` compiles to `` `field` IS NULL `` and `where(field != null)` to `` `field` IS NOT NULL `` — **never** `= NULL`/`<> NULL` (which are always unknown in SQL). No bound parameter is emitted for a null comparison. A null value for a *non-nullable* field is a type error (3.3 §4), so the null forms exist only for `T?` fields.
- **Multiple `where`** → `AND` in call order. **`order`** → `ORDER BY `field` ASC|DESC` in call order (direction from the enum only), then the **primary key `ASC` tie-breaker appended always**; with no `order`, `ORDER BY pk ASC` is emitted whenever the query is evaluated — ordering is therefore always deterministic (stable pagination).
- **`page(p, n)`** → `LIMIT <n> OFFSET <(p−1)×n>` with both clamped (`p ≥ 1`, `n ≥ 1`) at generation-site runtime code; **`limit(n)`** → `LIMIT max(n, 0)`. The clamped integers are bound as `%d` parameters too (never string-interpolated).
- Execution via `$wpdb->get_results($wpdb->prepare($sql, ...$__wpx_params), ARRAY_A)` (or `get_var`/`get_row` for single-row forms in §10), hydrating rows to model instances or records per §8/§10. The `count` companion runs `SELECT COUNT(*) …` with the same `where` and **no** `limit`/`page`, for the envelope's `total`. Evaluation happens **exactly** at the 3.2 §9.4 positions; a stored `Query` re-executes per evaluation (no caching).

**`post_meta` models have no query surface (D-163).** `T.all()`, any `Query<T>` chain, and `T.lock(id)` on a `storage: post_meta` model are **E-WPX268** at compile: a post-meta "row" is a post plus arbitrary meta, and WPX v0.1 does not generate a safe SQL join/filter over `wp_postmeta` (and there is no row to `SELECT … FOR UPDATE` in a meaningful sense). `find`/`find_or_fail`/`create`/`save`/`refresh` remain available (§10.2). This prevents a silent, injection-prone or subtly-wrong query path.

---

## 10. Model Persistence (D-126, D-164)

### 10.1 Schema (activation)

For each `storage: table` model in the build graph (3.2 §4.4), activation runs `dbDelta` with a `CREATE TABLE` built from the field mapping (`$wpdb->prefix` + declared table name):

| WPX field type | MySQL column (non-nullable field) |
|---|---|
| `int` (primary) | `bigint(20) unsigned NOT NULL AUTO_INCREMENT` (+ `PRIMARY KEY`) |
| `int` | `bigint(20) NOT NULL` |
| `string` | `longtext NOT NULL` |
| `email` | `varchar(254) NOT NULL` |
| `bool` | `tinyint(1) NOT NULL` |
| `decimal(p, s)` | `decimal(p,s) NOT NULL` |
| bare `decimal` | `decimal(20, 6) NOT NULL` (v0.1 storage default; carried scale still governs PHP-side values) |
| `datetime` | `datetime NOT NULL` (UTC strings) |

**Nullability (D-164).** A field declared `T?` emits the same column type **without `NOT NULL`** (`int?` → `bigint(20) NULL`, `string?` → `longtext NULL`, …); the primary key is always `NOT NULL`. This is what makes `IS NULL`/`IS NOT NULL` predicates meaningful and lets a nullable field be omitted from `create` (3.3 §11.3). `$wpdb` binds a PHP `null` to SQL `NULL`.

**Indexability limitation.** The base spec declares **no secondary indexes**; only the primary key is indexed. `string` maps to `longtext`, which MySQL cannot index without a prefix length, so a `WHERE string_field = …` is a table scan. **Amended by the Phase 6 addendum (D-173):** single-column `index`/`unique` field options declare secondary indexes (LONGTEXT fields use a 191-char prefix; `unique` on `string`/`email`, either flag on `post_meta`, and either flag on a `primary` field are E-WPX270).

**`post_meta` models** create no table: rows are posts of the linked `postType` with fields as meta (keys = field names).

### 10.2 Operations (generated per model, inline `$wpdb` prepared statements)

All writes first re-check field `validate` constraints (3.4 §10): failure ⇒ `Result::failure('validation_failed', "{field} is invalid.")` (first failing field, declaration order) and **no SQL runs**.

| Operation | Generation |
|---|---|
| `find(id)` | `SELECT … WHERE pk = %d` prepared; missing ⇒ `null`; hydrate (bool cast from tinyint, rest as-is) |
| `find_or_fail(id)` | as `find`; missing ⇒ `failure('not_found', "{Model} not found.")` |
| `create(record)` | assemble per 3.2 §9.3.1 (record → defaults → `auto`; an omitted nullable field with no default/auto is filled `null`, 3.3 §11.3); validate; `INSERT` prepared; primary = `$wpdb->insert_id`; return the hydrated instance. DB error ⇒ `failure('db_error', 'Database write failed.')` |
| `instance.save()` | validate; `UPDATE` all non-primary fields `WHERE pk = %d` (binding the *current* field values); `false` ⇒ `db_error` failure; 0 affected rows ⇒ **success** (idempotent, Appendix A.3). `auto` fields are **not** rewritten (3.2 D-84). **Stale-overwrite hazard (D-164):** `save()` writes *every* non-primary field from the in-memory instance, so it is last-writer-wins — a concurrent update to a field the caller did not touch is silently overwritten. v0.1 has no optimistic version check; a caller needing conditional updates must re-`find`/`refresh` under `lock` (a transaction) or write a targeted `unsafe php` update. Recorded, not hidden. |
| `Type.lock(id)` | `SELECT … WHERE pk = %d FOR UPDATE` (inside the caller's transaction); missing ⇒ `not_found` failure. **Forbidden on `post_meta` models** (E-WPX268, §9) |
| `refresh` (both forms, 3.3 §13.1) | re-`SELECT` by id (instance form writes back into the same instance); missing ⇒ `not_found` failure |

**Failure status:** the `failure` codes above are mapped to HTTP status by §8's table (`not_found`→404, `db_error`/`transaction_failed`→500, `validation_failed`→400); a `Result::failure` raised *inside* a `transaction` from a `\Exception` uses `transaction_failed` and the generic message (§6).

**`post_meta` mapping:** `create` ⇒ `wp_insert_post` (post type = linked slug) then `update_post_meta` per field (bool as `1`/`0`, decimal/datetime as strings); `find` ⇒ `get_post` + `get_post_meta` assembly (missing post ⇒ `null`); `save` ⇒ meta updates by post id; the primary identity is the post ID. A post whose type differs from the linked `postType` does not match (⇒ `null`/`not_found`). There is **no query/lock** surface for `post_meta` (E-WPX268, §9). **Uninstall (D-164):** `drop_on_uninstall` governs *table* models (their tables are dropped). `post_meta` models' posts and meta are **not deleted** by uninstall in v0.1 — they are WordPress content and deleting them is destructive/ambiguous (which posts? authored elsewhere?). Uninstalling stops the plugin; the content remains. A future reviewed option may add explicit content deletion (Phase 6.4).

---

## 11. Templates, Admin Pages, Blocks (D-127, D-128, D-158)

**Templates** generate a string buffer (`$__wpx_out .= …`) evaluated in document order (3.2 §12.3):

- output expressions by context (3.4 §8.1): text ⇒ `esc_html(stringval)`, URL attribute ⇒ `esc_attr(esc_url(stringval))`, other attributes ⇒ `esc_attr(stringval)`; `link(x)` ⇒ `esc_url(x)` as text; `raw(x)` ⇒ the value verbatim; `escape.*` wrappers (§8.2 of 3.4) ⇒ the corresponding WP call. `string(val)` covers `int`/`decimal`/`datetime`/`email`/`string`; a `bool` output is E-WPX230 (3.3 §14.3) and is **not** generated.
- elements ⇒ `<tag attr="…">children</tag>`; attributes in source order, names literal; **void elements** (`area base br col embed hr img input link meta param source track wbr`) render `<tag …>` with no closing tag and no children.
- `table of expr as r` ⇒ evaluate `expr` once to a PHP array; the paired `columns` block ⇒ `foreach` per row with `$r` bound; nested content per row.
- `null` rendered in output position ⇒ empty string (§8.2 of 3.4).

**Admin pages** generate `add_menu_page(page_title, menu_title, capability, slug, callback, icon, position)` (capability from the required `permission`, 3.4 §9.1); the callback re-checks `current_user_can` (403/`wp_die` on failure) then echoes the `content` template buffer.

**Blocks** generate `register_block_type('<ns>/<name>', [ 'title' …, 'attributes' => <schema>, 'render_callback' => <fn> ])`. The attribute schema maps WPX types to WP block types (`int`→`integer`, `decimal`/`datetime`/`email`/`string`→`string`, `bool`→`boolean`, `list`→`array`, `map`/record→`object`) with declared defaults. The render callback first enforces the required **`permission`** (3.4 §9.2): `public` ⇒ no check; `capability("…")` ⇒ `current_user_can('…')` before rendering, failure ⇒ `""` (R5). It then applies the **3.4 §9.2 attribute guard** (exact JSON-type check; default fallback; abort `""` when required-and-absent), then runs `render(attributes)` typed as the synthesized record; its return string is echoed by WP.

---

## 12. Hooks, Filters, Post Types (D-128, D-165, D-166)

- `postType "slug" { … }` ⇒ `register_post_type('slug', [ 'label' …, 'public' …, 'show_ui' …, 'supports' …, 'show_in_rest' …, 'rest_base' … ])` with only the declared entries, attached to `init` priority 9 (§3).
- `taxonomy "slug" { for: ["<post-type>", …], … }` ⇒ `register_taxonomy('slug', [<post-types>], [ <declared entries only> ])`, attached to `init` priority 9 after post types (§3; D-172). Targets may be external post types; there is no typed term API.
- `hook name(args)` ⇒ `add_action('<name>', <wrapper>, 10, <declared arity>)`. A leading `priority: INT` body line (D-171) replaces `10`; a `priority:` after any statement is a parse error (E-WPX100). Accepted-args stay the declared arity. The wrapper asserts the declared parameter types and then calls the generated body. **A type mismatch is non-fatal (D-166):** the wrapper catches `\TypeError` (and any `\Error`), logs it (`error_log`), and **skips the action body** — a bad third-party argument cannot take down the site. This is the policy 3.2 §11.2 delegates here; it replaces the earlier "by design a `TypeError`" wording.
- `filter name(args): T` ⇒ `add_filter('<name>', <wrapper>, 10, <arity>)`; the callback returns the body value (every path, E-WPX225) as the filtered value. **A type mismatch is non-fatal (D-166):** the wrapper catches `\TypeError`/`\Error`, logs it, and **returns the filter's first argument unchanged** (the value passes through), preserving the filter-chain contract. No thrown error escapes.
- `postType`, `block`, and `admin_page` registrations attach to their WordPress actions per §3, not to plugin-load direct calls; within each action the import/declaration order is preserved.

---

## 13. Whitelist Calls and `unsafe php` (D-129, D-168)

- **Whitelist calls** generate the 06 §4 shapes: the call, then per-adapter code — `none` (value as-is for total entries), nullable guard (`is_string($r) ? $r : null` style, mismatch ⇒ `null`, never a throw), `false_to_null`, `wp_error_to_result` (`is_wp_error` ⇒ `Result::failure($r->get_error_code(), $r->get_error_message())`, else `Result::success`). Unverified entries still generate (the warning is E-WPX211) — generation does not improve their honesty (S-3).
- **`unsafe php`** passes the captured PHP body through **verbatim** in place, preceded by the comment `// WPX-WARNING: unverified native code (<file>:<line>)` (02 §4.1). **Unqualified class names are left exactly as written** and produce **E-WPX255** (warning): 06 §3.3 explicitly forbids rewriting them into the WPX namespace (a rewrite would silently change which class is meant and can re-resolve to a WPX class). `\`-qualified and `WPX\`-prefixed names are untouched. Snapshot-in semantics need no code: PHP variables bound from WPX locals are copies (COW) and unbound writes stay local (3.2 §13.2). A raw `return` exits the generated function directly (E-WPX256 contexts are rejected at compile time). This corrects the earlier draft, which wrongly said unqualified names were "rewritten to the current namespace."

---

## 14. Worked Generation Sketches (illustrative shapes)

**Transaction + `?`** (03 §3.6c adapted to 3.2 §8.4):

```php
$wpdb->query("START TRANSACTION");              // wpx: enroll.wpx:3
$__wpx_outcome = (function () use ($wpdb, $student_id, $course_id) {
    try {
        $__wpx_r = Student::lock($student_id); // wpx: enroll.wpx:4
        if (!$__wpx_r->is_ok()) { return ['rollback', $__wpx_r]; }
        $student = $__wpx_r->value();
        // … body; every WPX return becomes ['rollback', <Result-or-value>] …
        return ['commit', null];
    } catch (\Error $e) {                               // program error, incl. E-WPX236
        return ['rollback', ['rethrow', $e]];
    } catch (\Exception $e) {                           // environmental
        \error_log('WPX transaction failed: ' . $e->getMessage());
        return ['rollback', Result::failure("transaction_failed",
            "The transaction could not be completed.")];
    }
})();
if ($__wpx_outcome[0] === 'commit') { $wpdb->query("COMMIT"); }
else {
    $wpdb->query("ROLLBACK");
    if (is_array($__wpx_outcome[1]) && ($__wpx_outcome[1][0] ?? null) === 'rethrow') {
        throw $__wpx_outcome[1][1];          // rethrow the original \Error
    }
    return $__wpx_outcome[1];
}
```

**Endpoint path + failure status** (§8 steps 1/6 shape):

```php
$__wpx_url = $request->get_url_params();          // never get_param for {id}
$__wpx_id_raw = (string) ($__wpx_url['id'] ?? '');
$__wpx_student_id = int($__wpx_id_raw);           // int?
if ($__wpx_student_id === null) {
    return new \WP_Error('invalid_id', 'Student id must be an integer.',
        ['status' => 400]);                        // user code → 400 (§8 mapping)
}
$__wpx_s = Student::find_or_fail($__wpx_student_id);
if (!$__wpx_s->is_ok()) { return $__wpx_s->error(); }  // carries code; map not_found → 404 at WP_Error construction
```

**Endpoint validation segment** (§8 step 5 shape):

```php
$__wpx_errors = [];
$__wpx_name = \is_scalar($request->get_param('name')) ? (string) $request->get_param('name') : '';
$__wpx_name = \strip_tags(\trim($__wpx_name));            // sanitize pipeline, in order
if (\mb_strlen($__wpx_name) < 1) { $__wpx_errors['name'][] = 'name is required.'; }
if (\mb_strlen($__wpx_name) < 2 || \mb_strlen($__wpx_name) > 100) {
    $__wpx_errors['name'][] = 'name must be between 2 and 100 characters.';
}
if ($__wpx_errors) { return new \WP_Error('validation_failed', 'Validation failed.',
    ['status' => 400, 'fields' => $__wpx_errors]); }
```

---

## 15. Traceability

| Generation rule | Source |
|---|---|
| Layout, namespaces, autoload, registrations sequence | 05 §3.5; 3.2 §4.3 |
| WP action mapping (`rest_api_init`, `init` 9, `admin_menu` 9) | **D-165** (this document); 3.2 Appendix B erratum |
| Header comment, always-on `Requires Plugins:`, two gates | 05 §3.6; **D-118/D-170**; 3.6 §3/§9 |
| Result class shape; `?` expansion; transaction closure | 03 §3.6(a)–(c) |
| Transaction `\Error` rethrow / `\Exception` log+generic | **D-162**; 3.2 §8.4; 3.3 §16.1 |
| HTTP status mapping by failure code | **D-161**; 3.4 §5; 3.2 §10.7 |
| Decimal helper API, scale arguments, half-up; bcmath+fallback | 03 §3.6(d), D-10; 04 §3.5 |
| Structural equality helper | 04 §3.14 |
| Pipeline steps generated in order; 400/403 payloads; non-dying CSRF; `get_url_params()` | 3.2 §10.2/§10.7; 3.4 §5; **D-160** |
| Conversion functions (int/decimal/datetime/email/string) | 3.3 §9 (draft) |
| `Query` descriptor + SQL, placeholders, null predicates, ordering | 3.2 §9.4; 3.4 §10; **D-163/D-164** |
| `post_meta` query/lock forbidden (E-WPX268) | **D-163**; 3.3 §11.3 |
| DDL/CRUD/post_meta generation; nullability; `auto` not rewritten on save; `save()` hazard; uninstall | 3.2 §§9.2–9.3 (D-84); 03 §4.2; **D-164** |
| Template buffer, contexts, `foreach` rows, void elements; no `bool` | 3.2 §12.3; 3.4 §8; 3.3 §14.3 |
| Block permission + attribute guard + schema mapping | 3.4 §9.2 (D-158); 3.2 §12.2; 3.1 v0.3 §5.5 |
| Priority 10 / arity registrations; postType args; non-fatal hook/filter | 3.2 §11.1; 03 §4.2; **D-166** |
| Envelope `total` | 3.3 §11.5; 3.2 §10.7 |
| Guard/adapter snippets; `unsafe` verbatim + unqualified names (E-WPX255) | 06 §§3.3/3.6/4.1–4.6; **D-168** |
| Identifier mangling, case-insensitive collisions | **D-167**; 05 §3.3 |
| strict_types, source comments | 06 §3.10; 01 S-4 |

---

## 16. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| Real generated output, snapshot/golden tests, WP execution | Phase 5 (5.5), Phase 7/10 |
| WPIR lowering passes, caching, incremental builds | Phase 4.2/5.1 |
| Schema migration on plugin update | Phase 6.4 |
| Automatic `updated_at` maintenance | Phase 6.4 (3.2 D-84) |
| Secondary indexes / index declaration (incl. `longtext` prefix indexes) | Phase 6.4 (**D-164**; v0.1 emits only the primary key) |
| Optimistic concurrency / `save()` version checks | Phase 6.4 (**D-164**; v0.1 documents the last-writer-wins hazard) |
| `post_meta` bulk semantics and explicit content deletion on uninstall | Phase 6.4 (**D-164**) |
| Gutenberg `edit` generation (JS/TS) | Phase 8 |
| Performance characteristics (query counts, helper costs) | Phase 7 benchmarks |
| `decimal(p,s)` precision-overflow enforcement beyond DDL | Phase 6.4 with migration |
| Checked integer-overflow mode (vs PHP float promotion) | Phase 7 decision (Appendix A.2) |
| Cursors/keyset pagination, result caching | post-v0.1 |

---

## 17. Acceptance Status (honest)

| Criterion | Status |
|---|---|
| Layout/bootstrap/gates (incl. multisite refusal) | ✅ design / ⚠️ untested |
| Naming, type mapping, hygiene, identifier mangling | ✅ design / ⚠️ untested |
| fn/class lowering | ✅ design / ⚠️ untested |
| Helpers (`Result`/`Decimal`/`Util`/`Query`) + `?`/transaction expansion | ✅ design / ⚠️ untested |
| Arithmetic (decimal/int/overflow/÷0), conversions, `slice` | ✅ design / ⚠️ untested |
| Endpoint generation + status mapping + serialization + `total` | ✅ design / ⚠️ untested |
| `Query` descriptor + SQL + null predicates + determinism + `post_meta` boundary | ✅ design / ⚠️ untested |
| Persistence (DDL/CRUD/nullability/post_meta) + failure codes + `save()` hazard + uninstall | ✅ design / ⚠️ untested |
| Templates/admin/blocks incl. block permission + guards | ✅ design / ⚠️ untested |
| Hooks/filters/postTypes registration + non-fatal mismatch | ✅ design / ⚠️ untested |
| Whitelist/`unsafe php` generation (verbatim unqualified names) | ✅ design / ⚠️ untested |
| Worked sketches consistent with 03 §3.6/06 §4 and the D-161…D-168 fixes | ✅ (by inspection) |
| Cited by section ID only | ✅ |
| No new WPX surface | ✅ (block permission is 3.1 v0.3/D-158, owned there) |
| Executed against WordPress | ❌ **untested** until Phase 5/7/10 — no compiler exists |
| Reviewed and approved by owner | ✅ approved by owner (Dec 2026) |
| Milestone 3.5 marked complete | ✅ complete on approval |

---

## Appendix A — Issues found in approved docs (recorded, resolved here)

1. **03 §3.6(c)'s transaction sketch returns the failure only in a `Result` context** and 06 §3.10 says exceptions rethrow. 3.2 §8.4 already resolved the split (failure-in-`Result`-context vs rethrow); §6 above implements it with a class split (D-162): `\Error` (incl. E-WPX236) rolls back and **rethrows**; `\Exception` rolls back, is logged, and becomes the fixed generic `transaction_failed` failure (no message leak). The old sketch's `catch (\Throwable)` + `$e->getMessage()` was both leak-prone and wrong about program errors.
2. **Integer overflow has no approved answer** (PHP promotes to float, contradicting "int stays int" at the PHP level). §7 records the leak honestly: promotion happens, typed boundaries then fail loudly under `strict_types`. A checked-overflow generation mode would add per-operation overhead against C2; deferred as a Phase 7 decision, not silently assumed away.
3. **`save()` affected-rows semantics are unspecified** in 03/3.2 (MySQL reports 0 for no-change UPDATEs). §10.2 chooses: only a hard DB error (`false`) fails; 0 rows succeeds (idempotent save). Flagged as a generation decision (D-126).
4. **Bare `decimal` column width is unspecified** (signatures use bare `decimal`; models use `decimal(p,s)`). §10.1 fixes a v0.1 storage default `decimal(20,6)`; the carried scale still governs PHP-side values, and `p` is not enforced in PHP (3.3 §8).
5. **Endpoint failure had no status.** `failure(code, message)` has no status field, so the v0.1 draft returned a blanket 500. §8 now maps the code (D-161): `validation_failed`→400, `not_found`→404, `db_error`/`transaction_failed`→500, other user codes→400; CSRF/permission failures raised by the pipeline are 403. Success stays **200** uniformly (no `201` surface exists). This is a generation decision, flagged (D-123/D-161).
6. **CSRF generation used dying helpers.** `check_admin_referer`/`check_ajax_referer` call `wp_die` (HTML, killing the REST JSON contract) and read `$_REQUEST` rather than the `WP_REST_Request`. §8 step 2 generates side-effect-free `wp_verify_nonce($nonce, action)` and a 403 `WP_Error` (D-160; 3.4 §5).
7. **Path parameters via `get_param` are shadowable.** `WP_REST_Request::get_parameter_order()` is JSON → POST → GET → URL → defaults, so `get_param('id')` can return a query-string value instead of the route placeholder. §8 step 1 and §14 use `get_url_params()` (D-167 note; 3.2 §10.3).
8. **Hook/filter type mismatch was a fatal `TypeError`.** A third-party passing an unexpected type would take the site down. §12 makes it non-fatal (D-166): actions log and skip; filters log and return their first argument unchanged.
9. **"At load" vs WordPress lifecycle.** 3.2 §4.3 says registrations take effect in import order "at load," but REST/post types/blocks/admin pages are only legal inside their WordPress actions. §3 fixes the mechanical mapping (D-165): `rest_api_init`, `init` 9, `admin_menu` 9; declared hooks/filters register directly. Recorded as 3.2 Appendix B erratum 7.
10. **`unsafe php` unqualified names were wrongly "rewritten."** 06 §3.3 says the opposite — leave unqualified class names verbatim and warn E-WPX255 (a rewrite can re-resolve to a WPX class). §13 corrected (D-168).
11. **`Query<T>` had no runtime representation**, yet 3.2 §9.4 allows storing/re-evaluating a query and a `paginate:` endpoint returns one. §6 adds the fourth vendored helper `Query` (immutable descriptor; D-163); 3.3 §11.6 lists `Query<T>` as a boundary value. `post_meta` models get no query/lock surface (E-WPX268).
12. **Nullability and `IS NULL`.** §10.1 previously emitted `NOT NULL` for every column, making `T?` unrepresentable and null predicates meaningless. §10.1 drops `NOT NULL` for nullable fields; §9 emits `IS NULL`/`IS NOT NULL` (never `= NULL`) (D-164).
13. **PHP identifier rules were unaddressed.** PHP function/class/method names are case-insensitive and reserve keywords. §4 mangles reserved words (`__wpx` suffix) and rejects case-insensitive collisions (E-WPX251) (D-167).
14. **Persistence hazards unstated.** §10.2 now documents the `save()` last-writer-wins hazard, the `post_meta` uninstall rule (content is not deleted), and the lack of secondary indexes — limitations, not hidden assumptions (D-164).
15. **Snippet-vs-rule discipline:** 03 §3.6/06 §4 snippets are shapes, and a few predate later decisions (e.g. 06 §4.4's hand-written `Result` returns inside `unsafe php` are user code, not generated `?` code). Where a snippet and 3.2/3.4 conflict, the later milestone governs and §14 notes it.
16. **No claim of executed correctness.** Every shape here is untested until Phase 5 generates a plugin that Phase 7/10 run on WordPress. The symbol-level check (every named PHP/WP function exists) is recorded in 3.6 §12, not evidence of behaviour.

---

*Next: 3.6 Compatibility Rules — supported PHP/WordPress versions (resolving D-04), spec/compiler versioning, and the backward-compatibility policy.*
