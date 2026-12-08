# WPX Language Specification — 3.5 Compilation Rules

**Version:** 0.1 (Draft for Review)
**Phase:** 3 — Language Specification
**Status:** 🔨 Draft — awaiting review (Phase 3 drafts completed for later owner review; not approved)
**Base:** Style C (**Natural**) · **Governing docs:** `03-syntax-design.md` v0.3.3 (approved — §3.6 locking Result/`?`/transaction/decimal compilation) · `04-type-system.md` v0.3 (approved — scale rules, equality helper) · `05-packages-modules.md` v0.3 (approved — namespaces, build output, gates) · `06-native-interop.md` v0.2 (approved — guard/adapter generation shapes, `unsafe php` rewriting) · **`01-formal-grammar.md` v0.2 (approved)** · **`02-semantics.md` v0.1 (approved — exit tables, pipeline)** · `03-type-rules.md` v0.1 (draft in review) · `04-security-semantics.md` v0.1 (draft in review — checks whose mechanics are fixed here)

> **What this document is:** the **normative compilation rules** of WPX v0.1 — how every construct lowers to PHP: artifact layout and bootstrap, registration generation, function/class/model shapes, the three vendored helpers (`Result`, `Decimal`, `Util`), `?` and `transaction` expansion, decimal/int arithmetic generation (including overflow and division-by-zero), conversion generation, endpoint pipeline generation, response serialization, query SQL generation, model persistence (tables and post_meta), template/admin/block generation, hook/filter/postType registration, and whitelist/`unsafe php` generation.
>
> **What it is not:** meanings (**3.2**), type rules (**3.3**), security policy (**3.4** — this document implements its checks, it does not choose them), supported versions (**3.6**). Round-trip fidelity to WPX source text is **not** required; behavioural equivalence to §§3.2–3.4 plus the shapes below is.

> **v0.1 draft note (decisions taken here, D-117…D-130):**
> 1. **Layout follows 05 §3.5 exactly**; registrations execute from a generated sequence file in import order — *not* autoload/file order (D-117).
> 2. **Header comment + two runtime gates** (activation/load) generate as 05 §3.6 specifies, with `Requires Plugins:` emitted only when the declared WP minimum is ≥ 6.5 (D-118).
> 3. **No runtime query/model helper:** queries and persistence compile **inline** at each site; the only vendored helpers are `Result`, `Decimal`, `Util` (C2 as corrected) (D-119).
> 4. **`?`/`transaction` expand as 03 §3.6(b)/(c)**, with the non-`Result` transaction context rethrowing after rollback (3.2 §8.4) (D-120).
> 5. **Decimal ops call the vendored `Decimal` with the static scale**; `int` ops are native PHP (overflow follows PHP promotion to float — a documented leak, failing loudly at typed boundaries); runtime ÷0 throws the E-WPX236 `RuntimeException` (D-121).
> 6. **Conversions generate explicit parse code**; literal arguments fold at compile time to embedded literals (D-122).
> 7. **Endpoints generate** a `permission_callback` + a handler implementing the 3.2 §10.2 pipeline verbatim; success is **200**; `failure` becomes a `WP_Error` with status **500** unless validation (400) (D-123).
> 8. **Serialization** is fixed field-by-field (decimal→string at carried scale, datetime→UTC `Y-m-d H:i:s`, selected-fields-only for records) (D-124).
> 9. **Query SQL is built inline with bound parameters**, schema-only identifiers, and a **primary-key tie-breaker** (deterministic ordering always) (D-125).
> 10. **Persistence generation** covers DDL type mapping, prepared CRUD, `post_meta` mapping, and failure codes `validation_failed`/`db_error`/`not_found` (D-126).
> 11. **Templates generate string concatenation** with the 3.4 escaping calls per context; `raw()` passes through; void HTML elements render without a closing tag (D-127).
> 12. **Hooks/filters/postTypes register** at priority 10 with declared arity; blocks register with an attribute schema and guarded render (D-128).
> 13. **`unsafe php` passes through verbatim** with its warning comment and token rewrites; whitelist calls generate guard/adapter code per 06 (D-129).
> 14. **Every generated file** declares `strict_types=1`, carries `// wpx:` source comments (S-4), and omits the closing `?>` (D-130).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Define the WPX→PHP lowering completely enough that two independent implementations generate behaviourally identical plugins, formalizing 03 §3.6 and 06 §4's shapes against 3.2's exit/pipeline tables and 3.4's checks. |
| **Deliverables** | D-117…D-130 · layout/bootstrap/gates (§3) · naming/types (§4) · functions/classes (§5) · helpers + `?`/transaction (§6) · arithmetic/conversions (§7) · endpoints + serialization (§8) · query SQL (§9) · persistence (§10) · templates/admin/blocks (§11) · hooks/filters/postTypes (§12) · whitelist/`unsafe php` (§13) · worked sketches (§14) · traceability (§15) · deferrals (§16) · acceptance (§17) · Appendix A |
| **Dependencies** | ✅ 03 v0.3.3 · ✅ 04 v0.3 · ✅ 05 v0.3 · ✅ 06 v0.2 · ✅ 3.1 v0.2 · ✅ 3.2 v0.1 · 🔨 3.3/3.4 v0.1 (drafts) · **produces:** Phase 5 compiler (5.5 code generation), Phase 4.2 WPIR lowering targets |
| **Acceptance criteria** | ① every construct in 3.1 §5 has a lowering ② 3.2's exit/pipeline tables and 3.4's check matrix are implemented step-for-step ③ generated code is deterministic (sorted output, stable ordering in SQL) ④ no runtime helper beyond the three vendored classes ⑤ PHP snippets are illustrative of shape, with the *behavioural* requirements normative ⑥ citations by section ID only ⑦ no new WPX surface |
| **Testing** | **Inspection only** — no compiler exists. Snippets are hand-written shapes following 03 §3.6/06 §4; claims are **untested** until Phase 5 generates real output and Phase 7/10 execute it on WordPress. Divergence between a snippet and a rule is a defect in the snippet. |

---

## 1. Scope: Decides vs Defers

**Decides now:** artifact layout and bootstrap sequence (§3) · header/gate generation (§3) · PHP naming and type mapping (§4) · fn/class lowering (§5) · the three helpers' APIs and `?`/transaction expansion (§6) · arithmetic, overflow, ÷0, and conversion generation incl. `slice` bounds (§7) · endpoint handler generation, status codes, error payloads (§8) · serialization shapes (§8) · inline query-SQL generation incl. ordering determinism (§9) · DDL mapping and CRUD generation for tables and post_meta, failure codes (§10) · template/admin/block generation incl. attribute guards (§11) · hook/filter/postType registration (§12) · whitelist guard/adapter and `unsafe php` pass-through generation (§13).

**Defers:**

| Topic | Goes to |
|---|---|
| WPIR shape, compiler passes, incremental builds, caching | Phase 4.1/4.2, 5.1 |
| Diagnostic formatting, source maps | Phase 4.3 |
| Gutenberg `edit` (JS/TS) generation | Phase 8 (D-12) |
| Schema migration on update (`dbDelta` evolution) | Phase 6.4 (3.2 §4.4) |
| Automatic `updated_at` maintenance | Phase 6.4 (3.2 D-84: `auto` is create-time only in v0.1; generation must not rewrite `auto` fields on `save()`) |
| Query-result caching, pagination cursors | post-v0.1 |
| Performance budgets/benchmarks for generated code | Phase 7 |

---

## 2. Decision Log — D-117 … D-130

| ID | Decision | Chosen | Where |
|----|----------|--------|-------|
| D-117 | Artifact layout & registration sequence | **05 §3.5 layout verbatim; a generated registrations sequence executes in import order (depth-first), independent of sorted autoload order** | §3 |
| D-118 | Header & gates | **header comment from `header{}` (+ `Requires Plugins:` iff WP minimum ≥ 6.5); activation gate blocks, load gate skips+notices (05 §3.6)** | §3 |
| D-119 | No query/model runtime helper | **chains and CRUD lower inline at each site; only `Result`/`Decimal`/`Util` are vendored** | §4/§9/§10 |
| D-120 | `?`/`transaction` expansion | **closure-wrapped transaction with commit/rollback outcome tuple (03 §3.6c); non-`Result` context rethrows after rollback** | §6 |
| D-121 | Arithmetic generation | **decimal via `Decimal` helper with static scale; int native; ÷0 ⇒ `RuntimeException("WPX236: …")`; overflow = PHP promotion (documented)** | §7 |
| D-122 | Conversion generation | **explicit parse snippets; literal args folded at compile time; range-checked `int`** | §7 |
| D-123 | Endpoint generation | **`register_rest_route` + permission callback + inline pipeline; 200 on success; `WP_Error` 500 for `failure`, 400 validation payload** | §8 |
| D-124 | Serialization | **field-wise boundary conversion, declaration/select key order, decimal/datetime string forms** | §8 |
| D-125 | Query SQL | **inline `$wpdb->prepare` building; `%d/%s` by field type; PK tie-breaker; default PK ordering** | §9 |
| D-126 | Persistence | **DDL mapping table; prepared CRUD; post_meta via WP meta API; failure codes `validation_failed`/`db_error`/`not_found`/`transaction_failed`** | §10 |
| D-127 | Template generation | **concatenation buffer; per-context esc_* calls; void elements unclosed; `table of`→`foreach`** | §11 |
| D-128 | Registrations | **priority 10, accepted-args = declared arity; block attribute schema mapping; postType args passthrough** | §11/§12 |
| D-129 | Native generation | **verbatim `unsafe php` + warning comment + token rewrites; guard/adapter snippets per 06 §4** | §13 |
| D-130 | File hygiene | **`strict_types=1` everywhere, `// wpx: file:line` comments, no closing `?>`** | §4 |

**Cost classification:** inline-vs-helper lowering (D-119), the transaction expansion (D-120), serialization/status choices (D-123/D-124), SQL determinism (D-125), and the DDL mapping (D-126) are **locked** — they determine the generated plugin's behaviour and DB footprint. Snippet-level details (variable names, comment placement beyond S-4) are **illustrative**; the behaviours named around them are normative.

---

## 3. Artifact Layout, Bootstrap, Gates (D-117, D-118)

Layout (05 §3.5, normative here): `dist/<slug>/` containing `<slug>.php` (bootstrap: header comment, guards, autoload require, registrations require), `wpx/vendor/{Result,Decimal,Util}.php` (once per artifact, `<RootSlug>\WPX\…`), `vendor/…` (namespace-rewritten Composer libs), `src/…` (compiled PHP per package file), `wpx/autoload.php` (sorted deterministic class map), `assets/` (empty in v0.1).

**Registration sequence (the rule that matters):** files are *loaded* via the sorted autoload map, but registrable constructs take effect by calling generated registration functions in **import order, depth-first, declaration order within a file** (3.2 §4.3) from a generated sequence (bootstrap or `src/registrations.php`). File-load order must never be used to infer registration order (05 §3.2).

**Header comment** (from the root `header{}`, 3.2 §4.4): plugin name, version, `Requires PHP:`, `Requires at least:`. Iff the declared WordPress minimum is **≥ 6.5**, also emit core's `Requires Plugins:` (slugs from `[requires.plugins]`, 05 §3.6); below 6.5 the custom guard alone applies.

**Gates** (05 §3.6, generated): at **activation**, the requirement check runs first — missing/incompatible ⇒ activation blocked with a message (E-WPX247), then `dbDelta` (§10). At **load** (`plugins_loaded`), a failed check skips *all* registrations and shows an admin notice (vanilla load; the site keeps working). Deactivation is a no-op; uninstall reads `drop_on_uninstall` from the root header (3.2 §4.4).

---

## 4. Naming, Type Mapping, File Hygiene (D-119, D-130)

Namespaces are per-package slug-normalized (05 §3.5: `student-manager` → `StudentManager\…`; digit-leading segments get an `N` prefix). WPX declarations map as: class/model `Foo` → PHP class `Foo` in its package namespace; `fn bar` → PHP function `bar()` in the package namespace; methods → instance methods. Registration glue references them fully-qualified.

| WPX type | PHP type | Notes |
|---|---|---|
| `int` | `int` | |
| `string`, `email`, `datetime` | `string` | datetime values are UTC `Y-m-d H:i:s` strings (06 §3.9) |
| `bool` | `bool` | (database/meta boundaries convert, §10) |
| `decimal`, `decimal(p,s)` | `string` | canonical decimal string at the value's scale; `p` not enforced in PHP (§10 DDL only) |
| `list<T>`, `map<K,V>`, records | `array` | records/maps are associative arrays; lists are sequential |
| `T?` | `?T` (nullable) | `null` is PHP `null` |
| `Result<T>` | `<RootSlug>\WPX\Result` | one class per artifact (05 §3.5) |
| `Query<T>` | *(no runtime type)* | lowered inline (§9) |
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

## 6. `Result`, `?`, `transaction` (D-120)

The three vendored helpers are emitted once per artifact under `<RootSlug>\WPX\`:

- **`Result`** (03 §3.6a shape): final class, `success(mixed)` / `failure(string $code, string $message)` wrapping `WP_Error`, `is_ok()`, `value()`, `error()`. `success()` builds `Result<void>` (value `null`).
- **`Decimal`**: static string-math — `add/sub/mul/div(string,string,int $scale): string`, comparisons `lt/lte/gt/gte/eq/neq(string,string): bool`, `from_int`, `parse(string): ?string` (canonicalizes or `null`), `round(string,int): string` (half-up). Uses bcmath when the extension is present, else the vendored pure-PHP fallback (03 D-10); never float.
- **`Util::same(mixed,mixed): bool`**: structural equality for arrays (order-sensitive lists, key-based maps), numeric for decimal strings, strict elsewhere (04 §3.14).

**`?` expansion** (03 §3.6b, per site):

```php
$__wpx_r = <expr>;                       // Result
if (!$__wpx_r->is_ok()) { return $__wpx_r; }   // or the §6 transaction outcome when inside one
$x = $__wpx_r->value();
```

**`transaction` expansion** (03 §3.6c, adapted to 3.2 §8.4's table): `$wpdb->query("START TRANSACTION")`, the body as a closure returning `['commit', $end]` / `['rollback', $failure]` on *every* exit (WPX `return`, `?` propagation, normal fall-through), a `catch (\Throwable)` returning the rollback outcome with `Result::failure("transaction_failed", $e->getMessage())` — then `COMMIT`, or `ROLLBACK` and propagation. In a **non-`Result` context** (3.2 §8.4) the catch outcome instead **rethrows** the exception after rollback. Nested transactions are E-WPX219 (compile).

---

## 7. Arithmetic and Conversions (D-121, D-122)

- **Decimal operators** → `Decimal::add($a, $b, <scale>)` etc. with the *static* scale from 3.3 §8.2 (from operand types; where a bare decimal flows, the operand's carried scale is read at runtime — the helper receives the computed scale). Int operands widen via `Decimal::from_int` first. Comparisons → `Decimal::lt/...`; equality numeric (scale-insensitive).
- **Int operators** → native PHP `+ - *`. **Overflow follows PHP**: an overflowing int operation promotes to `float`; at any typed boundary (typed return/property/parameter under `strict_types`) that fails loudly with a `TypeError` — never a silent wrap. This leak is documented, not hidden (Appendix A.2).
- **Division**: int `/` → `intdiv`-equivalent truncation with a generated zero check first; decimal `/` → `Decimal::div` with a zero check. Runtime zero (either) throws `\RuntimeException("WPX236: division by zero")` (the checker rejects literal zero at compile time, E-WPX232). In a REST handler the exception escapes to WordPress ⇒ 500; in hooks/render it aborts the callback (3.3 §8.3).
- **Conversions** (3.3 §9): `int(s)` ⇒ regex `^[+-]?\d+$` + range check against `PHP_INT_MIN/MAX` (out of range ⇒ `null`) then cast; `decimal(s)` ⇒ `Decimal::parse`; `datetime(s)` ⇒ `DateTimeImmutable` parse of ISO-8601-with-offset or `Y-m-d H:i:s`, normalized to UTC string; `email(s)` ⇒ `filter_var($s, FILTER_VALIDATE_EMAIL) !== false`. Literal arguments are **folded at compile time** to the parsed literal (or E-WPX261). `string(v)` ⇒ cast for `int`, carried-scale string for `decimal`, UTC string for `datetime`, identity otherwise.
- **`string.slice(start, end)`** ⇒ `mb_substr` over code points with indices **clamped** to `[0, length]`; `start ≥ end` after clamping ⇒ `""`. `length()` ⇒ `mb_strlen` (code points).
- **Sanitizer stages** (for §8): `trim`→`trim`, `strip_tags`→`strip_tags`, `lower`→`mb_strtolower`, `upper`→`mb_strupper`, `text`→`sanitize_text_field`.

---

## 8. Endpoints and Serialization (D-123, D-124)

Each `endpoint` generates: `register_rest_route('<slug>/<api>', '<path>', [ 'methods' => …, 'callback' => <fn>, 'permission_callback' => <fn> ])` inside its registration function (§3), with `{name}` placeholders converted to WP route regexes matching one non-empty segment (3.2 §10.3; exact regex shape is an implementation detail as long as the match semantics hold).

The **permission callback** returns `true` for `permission: public`, else `current_user_can('<cap>')`. The **handler** implements 3.2 §10.2's pipeline inline, in order:

1. bind path parameters (already regex-captured, percent-decoded by WP) as strings;
2. `csrf` verification per 3.4 §5 (`core` ⇒ comment only; `form`/`custom` ⇒ `check_admin_referer(action)`; `ajax` ⇒ `check_ajax_referer(action)`) — failure ⇒ 403;
3. `params` binding: `$request->get_param(name)` converted per declared type (the §7 conversion snippets; absent ⇒ default/`null`/400, malformed ⇒ 400 — 3.2 §10.4 table); `paginate` locals clamped (`page ≥ 1`; `1 ≤ per_page ≤ max`, default `N` — 3.2 §10.5);
4. `sanitize` stages applied to the raw string values (non-scalar request values read as `""` for sanitize/validate purposes);
5. `validate` collect-all: per field, `required`/`string(min,max)` via `mb_strlen`, `email` via `FILTER_VALIDATE_EMAIL`; any error ⇒ `WP_Error('validation_failed', 'Validation failed.', ['status' => 400, 'fields' => $errors])` with messages `"{field} is required."`, `"{field} must be between {min} and {max} characters."`, `"{field} must be a valid email address."`;
6. the body statements; `?` failures and a returned `failure(...)` reach the boundary as `WP_Error($code, $message)` with `['status' => 500]`;
7. **boundary**: `Result` success ⇒ the value; a `Query` ⇒ evaluated (§9) with the envelope record when `paginate:` is declared; anything else ⇒ the value; no return ⇒ empty 200. Success status is **200** uniformly in v0.1.

**Serialization** (§8 boundary): model instances → associative arrays of the fields *present* (all fields, or the `select`ed subset for records) in declaration/select order; `decimal` → its string at carried scale; `datetime` → UTC `Y-m-d H:i:s`; `email`/`string`/`int`/`bool` native; `list`/`map`/records → PHP arrays (WP REST JSON-encodes); the envelope → `{ items, page, per_page }`. `input(name)` generates `$request->get_param(name)` scalar-guarded to `string?` (3.3 §5.1).

---

## 9. Query SQL Generation (D-125)

Chains lower **inline** (no query helper class, D-119): building strings `$__wpx_sql`, `$__wpx_params` (assoc), `$__wpx_placeholders` at each chain site, then one prepared query at the evaluation position (3.2 §9.4).

- **Predicates**: a field comparison renders `` `field` <op> <placeholder> ``; op map `==`→`=`, `!=`→`<>`, `< <= > >=` identity. `&&`/`||` join with `AND`/`OR`, parenthesized as grouped. Placeholders: `%d` for `int`/`bool` (bool as 1/0) fields, `%s` for `string`/`email`/`decimal`/`datetime`. Identifiers are backtick-quoted **from the schema only** (3.4 §10).
- **Multiple `where`** → `AND` in call order. **`order`** → `ORDER BY `field` ASC|DESC` in call order (direction from the enum only), then the **primary key `ASC` tie-breaker appended always**; with no `order`, `ORDER BY pk ASC` is emitted whenever the query is evaluated — ordering is therefore always deterministic (stable pagination).
- **`page(p, n)`** → `LIMIT <n> OFFSET <(p−1)×n>` with both clamped (`p ≥ 1`, `n ≥ 1`) at generation-site runtime code; **`limit(n)`** → `LIMIT max(n, 0)`. Both are bound as integer literals after clamping (they are validated ints, never raw input).
- Execution via `$wpdb->get_results($wpdb->prepare($sql, …$params), ARRAY_A)` (or `get_var`/`get_row` for single-row forms in §10), hydrating rows to model instances or records per §8/§10. Evaluation happens **exactly** at the 3.2 §9.4 positions; a `Query` stored in a variable re-executes per evaluation (no caching).

---

## 10. Model Persistence (D-126)

### 10.1 Schema (activation)

For each `storage: table` model in the build graph (3.2 §4.4), activation runs `dbDelta` with a `CREATE TABLE` built from the field mapping (`$wpdb->prefix` + declared table name):

| WPX field type | MySQL column |
|---|---|
| `int` (primary) | `bigint(20) unsigned NOT NULL AUTO_INCREMENT` (+ `PRIMARY KEY`) |
| `int` | `bigint(20) NOT NULL` |
| `string` | `longtext` |
| `email` | `varchar(254) NOT NULL` |
| `bool` | `tinyint(1) NOT NULL` |
| `decimal(p, s)` | `decimal(p,s) NOT NULL` |
| bare `decimal` | `decimal(20, 6) NOT NULL` (v0.1 storage default; carried scale still governs PHP-side values) |
| `datetime` | `datetime NOT NULL` (UTC strings) |

**`post_meta` models** create no table: rows are posts of the linked `postType` with fields as meta (keys = field names).

### 10.2 Operations (generated per model, inline `$wpdb` prepared statements)

All writes first re-check field `validate` constraints (3.4 §10): failure ⇒ `Result::failure('validation_failed', "{field} is invalid.")` (first failing field, declaration order) and **no SQL runs**.

| Operation | Generation |
|---|---|
| `find(id)` | `SELECT … WHERE pk = %d` prepared; missing ⇒ `null`; hydrate (bool cast from tinyint, rest as-is) |
| `find_or_fail(id)` | as `find`; missing ⇒ `failure('not_found', "{Model} not found.")` |
| `create(record)` | assemble per 3.2 §9.3.1 (record → defaults → `auto`); validate; `INSERT` prepared; primary = `$wpdb->insert_id`; return the hydrated instance. DB error ⇒ `failure('db_error', 'Database write failed.')` |
| `instance.save()` | validate; `UPDATE` all non-primary fields `WHERE pk = %d` (binding the *current* field values); `false` ⇒ `db_error` failure; 0 affected rows ⇒ **success** (idempotent, Appendix A.3). `auto` fields are **not** rewritten (3.2 D-84) |
| `Type.lock(id)` | `SELECT … WHERE pk = %d FOR UPDATE` (inside the caller's transaction); missing ⇒ `not_found` failure |
| `refresh` (both forms, 3.3 §13.1) | re-`SELECT` by id (instance form writes back into the same instance); missing ⇒ `not_found` failure |

**`post_meta` mapping:** `create` ⇒ `wp_insert_post` (post type = linked slug) then `update_post_meta` per field (bool as `1`/`0`, decimal/datetime as strings); `find` ⇒ `get_post` + `get_post_meta` assembly (missing post ⇒ `null`); `save` ⇒ meta updates by post id; the primary identity is the post ID. A post whose type differs from the linked `postType` does not match (⇒ `null`/`not_found`).

---

## 11. Templates, Admin Pages, Blocks (D-127, D-128)

**Templates** generate a string buffer (`$__wpx_out .= …`) evaluated in document order (3.2 §12.3):

- output expressions by context (3.4 §8.1): text ⇒ `esc_html(stringval)`, URL attribute ⇒ `esc_attr(esc_url(stringval))`, other attributes ⇒ `esc_attr(stringval)`; `link(x)` ⇒ `esc_url(x)` as text; `raw(x)` ⇒ the value verbatim; `escape.*` wrappers (§8.2 of 3.4) ⇒ the corresponding WP call.
- elements ⇒ `<tag attr="…">children</tag>`; attributes in source order, names literal; **void elements** (`area base br col embed hr img input link meta param source track wbr`) render `<tag …>` with no closing tag and no children.
- `table of expr as r` ⇒ evaluate `expr` once to a PHP array; the paired `columns` block ⇒ `foreach` per row with `$r` bound; nested content per row.
- `null` rendered in output position ⇒ empty string (§8.2 of 3.4).

**Admin pages** generate `add_menu_page(page_title, menu_title, capability, slug, callback, icon, position)` (capability from the required `permission`, 3.4 §9.1); the callback re-checks `current_user_can` (403/`wp_die` on failure) then echoes the `content` template buffer.

**Blocks** generate `register_block_type('<ns>/<name>', [ 'title' …, 'attributes' => <schema>, 'render_callback' => <fn> ])`. The attribute schema maps WPX types to WP block types (`int`→`integer`, `decimal`/`datetime`/`email`/`string`→`string`, `bool`→`boolean`, `list`→`array`, `map`/record→`object`) with declared defaults. The render callback first applies the **3.4 §9.2 guard** (exact JSON-type check; default fallback; abort `""` when required-and-absent), then runs `render(attributes)` typed as the synthesized record; its return string is echoed by WP.

---

## 12. Hooks, Filters, Post Types (D-128)

- `hook name(args)` ⇒ `add_action('<name>', <closure/function>, 10, <declared arity>)`; the callback's PHP parameters are typed per the declarations (3.2 §11.2 boundary assertions — a mistyped WP argument is a `TypeError` under strict types, by design of the assertion model).
- `filter name(args): T` ⇒ `add_filter('<name>', …, 10, <arity>)`; the callback returns the body value (every path, E-WPX225) as the filtered value.
- `postType "slug" { … }` ⇒ `register_post_type('slug', [ 'label' …, 'public' …, 'show_ui' …, 'supports' …, 'show_in_rest' …, 'rest_base' … ])` with only the declared entries.

---

## 13. Whitelist Calls and `unsafe php` (D-129)

- **Whitelist calls** generate the 06 §4 shapes: the call, then per-adapter code — `none` (value as-is for total entries), nullable guard (`is_string($r) ? $r : null` style, mismatch ⇒ `null`, never a throw), `false_to_null`, `wp_error_to_result` (`is_wp_error` ⇒ `Result::failure($r->get_error_code(), $r->get_error_message())`, else `Result::success`). Unverified entries still generate (the warning is E-WPX211) — generation does not improve their honesty (S-3).
- **`unsafe php`** passes the captured PHP body through **verbatim** in place, preceded by the comment `// WPX-WARNING: unverified native code (<file>:<line>)` (02 §4.1), with the two token rewrites of 06 §3.3 (unqualified class names are rewritten to the current namespace with an E-WPX255 warning; `\`-qualified and `WPX\`-prefixed names untouched). Snapshot-in semantics need no code: PHP variables bound from WPX locals are copies (COW) and unbound writes stay local (3.2 §13.2). A raw `return` exits the generated function directly (E-WPX256 contexts are rejected at compile time).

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
    } catch (\Throwable $e) {
        return ['rollback', Result::failure("transaction_failed", $e->getMessage())];
    }
})();
if ($__wpx_outcome[0] === 'commit') { $wpdb->query("COMMIT"); }
else { $wpdb->query("ROLLBACK"); return $__wpx_outcome[1]; }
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
| Header comment, `Requires Plugins:` threshold, two gates | 05 §3.6 |
| Result class shape; `?` expansion; transaction closure | 03 §3.6(a)–(c) |
| Decimal helper API, scale arguments, half-up; bcmath+fallback | 03 §3.6(d), D-10; 04 §3.5 |
| Structural equality helper | 04 §3.14 |
| Pipeline steps generated in order; 400/403 payloads | 3.2 §10.2/§10.7; 3.4 §§5–6 |
| Conversion functions (int/decimal/datetime/email/string) | 3.3 §9 (draft) |
| Inline query SQL, placeholders, ordering | 3.2 §9.4; 3.4 §10 |
| DDL/CRUD/post_meta generation; `auto` not rewritten on save | 3.2 §§9.2–9.3 (D-84); 03 §4.2 |
| Template buffer, contexts, `foreach` rows, void elements | 3.2 §12.3; 3.4 §8 |
| Attribute guard + schema mapping | 3.4 §9.2; 3.2 §12.2 |
| Priority 10 / arity registrations; postType args | 3.2 §11.1; 03 §4.2 |
| Guard/adapter snippets; `unsafe` rewriting + warning | 06 §§3.3/3.6/4.1–4.6 |
| strict_types, source comments | 06 §3.10; 01 S-4 |

---

## 16. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| Real generated output, snapshot/golden tests, WP execution | Phase 5 (5.5), Phase 7/10 |
| WPIR lowering passes, caching, incremental builds | Phase 4.2/5.1 |
| Schema migration on plugin update | Phase 6.4 |
| Automatic `updated_at` maintenance | Phase 6.4 (3.2 D-84) |
| Gutenberg `edit` generation (JS/TS) | Phase 8 |
| Performance characteristics (query counts, helper costs) | Phase 7 benchmarks |
| `decimal(p,s)` precision-overflow enforcement beyond DDL | Phase 6.4 with migration |
| Cursors/keyset pagination, result caching | post-v0.1 |

---

## 17. Acceptance Status (honest)

| Criterion | Status |
|---|---|
| Layout/bootstrap/gates | ✅ |
| Naming, type mapping, hygiene | ✅ |
| fn/class lowering | ✅ |
| Helpers + `?`/transaction expansion | ✅ |
| Arithmetic (decimal/int/overflow/÷0), conversions, `slice` | ✅ |
| Endpoint generation + status/payloads + serialization | ✅ |
| Inline query SQL + determinism | ✅ |
| Persistence (DDL/CRUD/post_meta) + failure codes | ✅ |
| Templates/admin/blocks incl. guards | ✅ |
| Hooks/filters/postTypes registration | ✅ |
| Whitelist/`unsafe php` generation | ✅ |
| Worked sketches consistent with 03 §3.6/06 §4 | ✅ (by inspection) |
| Cited by section ID only | ✅ |
| No new WPX surface | ✅ |
| Executed against WordPress | ❌ **untested** until Phase 5/7/10 — no compiler exists |
| Reviewed and approved by owner | ❌ not yet (owner reviewing Phase 3 later) |
| Milestone 3.5 marked complete | ❌ not until approval |

---

## Appendix A — Issues found in approved docs (recorded, resolved here)

1. **03 §3.6(c)'s transaction sketch returns the failure only in a `Result` context** and 06 §3.10 says exceptions rethrow. 3.2 §8.4 already resolved the split (failure-in-`Result`-context vs rethrow); §6 above implements exactly that split (catch outcome ⇒ rethrow marker in non-`Result` contexts).
2. **Integer overflow has no approved answer** (PHP promotes to float, contradicting "int stays int" at the PHP level). §7 records the leak honestly: promotion happens, typed boundaries then fail loudly under `strict_types`. A checked-overflow generation mode would add per-operation overhead against C2; deferred as a Phase 7 decision, not silently assumed away.
3. **`save()` affected-rows semantics are unspecified** in 03/3.2 (MySQL reports 0 for no-change UPDATEs). §10.2 chooses: only a hard DB error (`false`) fails; 0 rows succeeds (idempotent save). Flagged as a generation decision (D-126).
4. **Bare `decimal` column width is unspecified** (signatures use bare `decimal`; models use `decimal(p,s)`). §10.1 fixes a v0.1 storage default `decimal(20,6)`; the carried scale still governs PHP-side values, and `p` is not enforced in PHP (3.3 §8).
5. **Endpoint success status was only ever "2xx"** (03 §4.3). §8 fixes **200** uniformly for v0.1 (no `201`-for-create surface exists in the language); `failure` ⇒ `WP_Error` status **500** (no status field exists in `failure(...)` syntax). Both flagged (D-123).
6. **Snippet-vs-rule discipline:** 03 §3.6/06 §4 snippets are shapes, and a few predate later decisions (e.g. 06 §4.4's hand-written `Result` returns inside `unsafe php` are user code, not generated `?` code). Where a snippet and 3.2/3.4 conflict, the later milestone governs and §14 notes it.
7. **No claim of executed correctness.** Every shape here is untested until Phase 5 generates a plugin that Phase 7/10 run on WordPress.

---

*Next: 3.6 Compatibility Rules — supported PHP/WordPress versions (resolving D-04), spec/compiler versioning, and the backward-compatibility policy.*
