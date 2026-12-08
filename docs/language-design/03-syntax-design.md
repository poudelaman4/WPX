# WPX Language Design — 2.2 Syntax Design

**Version:** 0.3.3 (Approved)
**Phase:** 2 — Language Research & Design
**Status:** ✅ Approved — governing document for Phase 2 downstream (approved Dec 2026; post-approval edits noted below)
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved) · `02-syntax-exploration.md` v0.6 (evidence)

> **What changed in v0.3 (second review round — items 1–6 + bugs):**
> 1. **`find`/`Result` fixed** — POST returns `Student.create(validated())` (no double `Result`); `find(id)?` on `T?` is a compile error **E-WPX220** with a "use `find_or_fail`" hint; named arguments removed — `Enrollment.create({ … })` uses an ordinary map literal (02 Scenario 6 uses an array literal; the named-arg form had diverged from the evidence) (§3.5, §7).
> 2. **Transaction + `?` compilation fixed (real bug)** — the body compiles to a closure where **every** exit yields `['commit'|'rollback', value]`, so no `return`/`?`/`failure` path can skip COMMIT or ROLLBACK; `?` is legal only in `Result<T>` functions **and endpoint bodies** (endpoint return rule added, §4.3); hooks/filters/render must use `match`; nested `transaction` = **E-WPX219**; vendored helpers are namespaced **per plugin** (`StudentManager\WPX\Result`, `StudentManager\WPX\Decimal`) — two active WPX plugins can no longer fatal on a duplicate class (§3.6).
> 3. **Decimal semantics completed** — scale rules (`+`/`−` → max scale, `×` → sum of scales, `÷` → max scale with explicit **half-up** rounding; bcmath truncation never used silently), scale-insensitive equality (`"1.0" == "1.00"` → **true**), full operator table (`>`, `<=`, `==`, `!=` added), the `2` in `Decimal::sub(…, 2)` identified as the **type-derived** scale, `decimal("0")` defined as the built-in conversion intrinsic (§3.3, §3.6d).
> 4. **`postType` pairing explicit** — models link with `post_type: "student"`; missing link = **E-WPX217**, table model declaring a link = **E-WPX218**; §5's contradictory `register_post_type(...)` row removed (§4.2, §5).
> 5. **Lifecycle completed** — uninstall mechanism = generated `uninstall.php`; activation hooks **do not run on plugin updates** (dbDelta will not re-run — explicitly tied to the migration deferral); multisite added to §8 with a destination (§4.2, §4.8, §8).
> 6. **Hidden magic removed** — endpoint built-ins `validated()` / `input()` declared (E-WPX212 now wired to a defined function); `paginate:` **owns** `page`/`per_page` with the clamp visible in its own declaration (`params:` must not redeclare them); `where` predicate semantics stated; consistency laws reworded honestly (one template syntax; positional calls, **no named arguments**); sanitize → validate order decided; model-vs-endpoint `validate` composition decided; `balance` gets `default: "0"`; **E-WPX216 is compile-time** (§3.5, §4.2, §4.3, §5).
> 7. **Acceptance criterion ⑤ softened** — construct coverage = capstone (§7) **plus** the reference examples (`class` §3.3, `for`/`match` §3.4, `postType` §4.2, `hook`/`filter` §4.4) (§0, §7, §9).
> 8. **Three citations spot-checked** per owner request: 01 §8 levels · 02 §4.6 namespace · 02 Scenario 6 lock/transaction — **all verified ✅**; 02's own Scenario 6 PHP sketch shares the try/COMMIT flaw — noted for the next 02 revision (§9).
>
> **Post-approval edits (v0.3.1):** §4.1's import example normalized to the single canonical form `import "models/student.wpx"` (per 2.4's import decision — dotted form withdrawn); `refresh(id): Result<void>` added to the §3.5 persistence table (closes the gap flagged in 04 §4.4).
>
> **Post-approval edits (v0.3.2, 2.5):** `wp-core-symbols.txt`/`php-core-symbols.txt` → **`.toml`** (the content format was deferred to 2.5, so the `.txt` name was never a decision); §4.7's `new LegacyCalculator()` → **`new \LegacyCalculator()`** (generated files are namespaced — an unqualified class name does not fall back to global; E-WPX255 warns); §8's interop row updated — boundary typing + whitelist format **resolved in 2.5**, typed WP object wrappers remain deferred to **Phase 6**.
>
> **Post-approval edits (v0.3.3, 2.5 review):** §4.7's `get_option("blogdescription")` now returns `?? ""` — core's return is `mixed` (filters can change it), so the verified whitelist entry is narrowed to **`string?`** and 03's `: string` function stays truthful without relying on the option existing (§4.7).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Turn the selected Natural style into a complete, consistent language design: decide **D-3…D-13** from whole examples (01 §7 process), fix the core syntax (variables, functions, classes, control flow, error handling), and fix the WordPress construct set (models, endpoints, hooks, filters, components, admin, interop). |
| **Deliverables** | This document · decision log with rationale · consistency laws · constraint audit · complete capstone example · deferral list for 2.3–3.6 |
| **Dependencies** | ✅ 01 Philosophy v0.3 (approved) · ✅ 02 Exploration v0.4 (evidence base) · partial: BLUEPRINT v0.1 (Phase 1.3/1.4 still in progress) · **produces:** input for 2.3 Type System, 2.4 Modules, 2.5 Interop, and Phase 3 Specification |
| **Acceptance criteria** | ① every decision D-3…D-13 resolved with whole-example rationale ② expensive semantic decisions locked (error model, decimal, unsafe, security defaults, field refs, storage, find/persistence results, transaction exits, helper namespacing) ③ constraint audit C1–C4 passes (design-level, claims marked untested) ④ consistency laws cover every construct ⑤ **capstone (§7) plus the reference examples (§3–§4) together exercise every construct without contradiction** ⑥ honest deferral list |
| **Testing** | Read test on capstone (two-second test, Plugin Builder persona) · constraint audit (01 §7 step 3) · traceability check: every construct traces to a 02 scenario or is flagged new · review cycle (same standard as 01/02) |

---

## 1. Scope: What This Document Decides vs. Defers

**Decides now** (semantic/expensive decisions first — per the project rule: *polish of keywords is cheap, semantics are expensive*):

- D-3 … D-13 (§2), including the expensive set locked in §2.1
- Core syntax: declarations, functions, classes, control flow, error handling (§3) — including **how `Result`, `?`, `transaction`, and decimal operators compile** (§3.6)
- WordPress constructs: plugin container, models (+ defaults, `postType`, lifecycle), endpoints (+ built-ins and return rule), hooks/filters, admin pages, blocks, interop (§4)
- Consistency laws and naming rules (§5)

**Defers** (with destinations — full list in §8):

| Topic | Goes to |
|-------|---------|
| Type inference, generics, nullability rules, equality/truthiness semantics (`==` strictness for non-decimals), string interpolation, class-vs-model guidance | 2.3 Type System |
| Module resolution mechanics, dependency/version management | 2.4 Module & Package System |
| Interop boundary typing, WP object types (`WP_Post` wrappers), whitelist file format details | 2.5 Native Interoperability |
| Formal grammar (EBNF), token definitions, the template-block grammar (`table of`/`columns`/`td`) as a production | 3.1 Formal Grammar |
| Full WPX→PHP construct mapping tables | 3.5 Compilation Rules |
| Supported PHP/WP versions, **multisite semantics** | 3.6 Compatibility Rules (multisite also §8) |
| Gutenberg `edit` half (React output) | Phase 8 (D-12) |

---

## 2. Decision Log — D-3 … D-13

Each decision: **chosen option** · **rationale from whole examples** · **evidence pointer**.

| ID | Decision | Chosen | Evidence |
|----|----------|--------|----------|
| D-3 | WPX API naming | **`snake_case`** | §2.2 |
| D-4 | Declaration surface | **`key: value`** | §2.3 |
| D-5 | Container | **required `plugin { }`** | §2.4 |
| D-6 | Variable sigil | **none (no `$`)** | §2.5 |
| D-7 | Function keyword | **`fn`** | §2.6 |
| D-8 | Error model | **`Result<T>` + `?`** (no WPX exceptions) | §2.7 |
| D-9 | Model default storage | **explicit always — no default** | §2.8 |
| D-10 | `decimal` representation | **string + `WPX\Decimal` + fallback + helper rule** | §2.9 |
| D-11 | Security defaults | **deny-by-default + CSRF context table + mass-assignment rule** | §2.10 |
| D-12 | First release target (D-03) | **PHP only** | §2.11 |
| D-13 | Capabilities + whitelist policy | **core list + plugin declarations + warning; curated whitelist** | §2.12 |

### 2.1 The expensive decisions are locked (project rule applied)

| Class | Decisions | Where locked | Reversibility |
|-------|-----------|--------------|---------------|
| **Expensive (semantics)** | Error model (D-8) incl. `find`/persistence results (§3.5) · `Result`/`?` compilation **and `?` legality contexts** (§3.6) · **transaction exit semantics** (§3.6c) · decimal operators **+ scale/rounding rules** (§3.6d) · decimal representation (D-10) · **vendored-helper namespacing** (§3.6a) · **endpoint return rule** (§4.3) · **sanitize→validate order** (§4.3) · unsafe = raw PHP passthrough (02 §4.1, reaffirmed) · security defaults (D-11) · explicit field references (`Student.balance`) · model storage (D-9) + `post_type:` pairing (§4.2) · model defaults (§4.2) · deny-by-default (S-5) | This document + 01 §3 constraints | **Locked** — changing any of these later breaks generated code, user programs, or security assumptions |
| **Cheap (surface)** | `fn` (D-7) · no `$` (D-6) · `snake_case` (D-3) · `key: value` (D-4) · attributes (deferred form) | This document | **Migratable** — formatter/codemod can rewrite; compiler can accept transitions |

Effort was spent on the expensive row, exactly as the project rule requires.

### 2.2 D-3 — WPX APIs use `snake_case`

**Chosen:** WPX-owned functions, methods, and file names are `snake_case`. WordPress/PHP symbols keep their real names untouched (02 Axis C).

**Rationale (whole-example):** In Scenarios 3, 4, and 9 a single file contains `register_post_type`, `get_option`, `esc_html` **next to** WPX calls. If WPX APIs were camelCase (`orderBy`, `createStudent`), every file would switch conventions line-by-line — two conventions, one screen. WordPress is the host ecosystem; matching its convention means a WP developer never translates. Type names stay `PascalCase` (`Student`, `Enrollment`); **all `const` identifiers use `SCREAMING_SNAKE_CASE`** (PHP-familiar). *Exemption:* names defined by WordPress itself (block attributes like `studentId`) keep WordPress's own spelling — see §5.

### 2.3 D-4 — Declaration surface is `key: value`

**Chosen:** construct metadata as `key: value` lines; `=` reserved for assignment; no attributes on the surface for now.

**Rationale:** Axis A scored `key: value` **4.50** vs `=` **4.00** vs attributes **3.75** (02 §6.2). Whole-example: `permission: capability("edit_posts")` reads as instruction (Scenario 2/7), while `permission = ...` competes visually with assignments like `totals[k] = v` (Scenario 8), and attributes detach metadata from the construct they describe (02 §7 borrow mapping). Attribute *form* remains a cheap-to-change surface item if PHP-8 familiarity is later prioritized (01 §3 C4 — feasibility veto only, not a driver).

### 2.4 D-5 — Container is a required `plugin { }`

**Chosen:** every WPX compilation unit is a `plugin` block with a `header { }`; multi-file projects use `import` (02 §4.9).

**Rationale:** Axis D scored the container **4.50** vs modules 3.75 vs free files 3.25 (02 §6.3). Whole-example: the StudentManager capstone (§7) gives a one-screen map — header, models, endpoints — exactly the *Structured* trait. The compile root is unambiguous (01 §3 C4: unambiguous root simplifies generation). Multi-file imports resolve the "free files are scattered" objection; if real projects prove the container cumbersome, that is falsifier 4 in 02 §7 (container becomes optional — a structural but affordable change).

### 2.5 D-6 — No `$` sigil

**Chosen:** variables are bare identifiers. `$` appears **only** inside `unsafe php` blocks.

**Rationale (whole-example):** Scenario 8 side-by-side: `totals[student.name] = student.balance` (C) vs `$totals[$student->name] = $student->balance` (A) — the sigil adds 4 tokens of noise to the busiest line of the function with no information gain (scope is lexical; there is no sigil-borne meaning). **Benefit:** since `unsafe php` contains *verbatim PHP* (02 §4.1), `$` survives there — so `$` becomes a **visual marker of native territory**: seeing `$` means "you are in PHP now." The sigil gains meaning by scarcity.

### 2.6 D-7 — Function keyword is `fn`

**Chosen:** `fn` for all function declarations.

**Rationale (whole-example):** Scenario 6/8: `fn enroll(student_id: int, course_id: int): Result<Enrollment>` alongside `let`/`const` — one short declaration vocabulary (`let`, `const`, `fn`), one word-class, uniform rhythm. `function` would echo PHP while the surrounding body has no semicolons and no `$` — a mixed signal. Reversible cheaply if the owner later prefers `function` (project rule: keyword = cheap).

### 2.7 D-8 — Error model: `Result<T>` + `?` (no WPX exceptions)

**Chosen:**
- Every fallible WPX function returns `Result<T>` = `success(value)` | `failure(code, message)`.
- `?` propagates failure upward (C's idiom); exhaustive `match` is available for branching (borrowed from B — 02 §7).
- **WPX has no `try`/`catch` and no `throw`** in its own surface.
- At the REST boundary, `failure(code, msg)` → `new WP_Error($code, $msg)` → `WP_REST_Server::error` (02 Scenario 6).
- **Boundary note:** raw PHP inside `unsafe php` may throw; a PHP exception crossing back is documented boundary behavior (S-3: warned, not pretended away).

**Rationale (whole-example):** Scenario 6 shows all three models; C's `?` (`let course = Course.find_or_fail(id)?`) is the tersest propagation that stays explicit — every `?` is a visible failure path. Exceptions (A) hide failure paths in control flow the reader can't see; `match` (B) is verbose but exhaustive — hence *both* are in the language: `?` for propagation, `match` for handling. The error model was named in the project's *expensive-to-change* list — locked here, with its PHP compilation defined in §3.6 and its legal contexts defined in §3.5/§3.6b/§4.3.

### 2.8 D-9 — Model storage is explicit, always

**Chosen:** `storage: table` or `storage: post_meta` is **mandatory** — there is no default.

**Rationale:** Storage choice determines the database schema; changing it later migrates data — *expensive* by the project's own test. A default would be active only implicitly → **hidden magic by 01 §4's definition** (not inferable from the source line you're reading). Cost is one line, already present in every 02 example (Scenario 1). Predictability (trait #3) beats one saved line. (Relationship: `storage: post_meta` requires an explicit paired `postType` via `post_type:` — §4.2; `storage: table` must declare none.)

### 2.9 D-10 — `decimal` = string + `WPX\Decimal` (confirmed)

**Chosen:** string-backed; arithmetic via generated **`<Slug>\WPX\Decimal`** (e.g. `StudentManager\WPX\Decimal` — **vendored per plugin namespace**, see §3.6a); bcmath feature-detected with **vendored pure-PHP fallback**; **small-helper rule** permits static vendored helpers (`Decimal`, `Result`) under NFR-01/NFR-04; float never used; JSON serializes as string. Operators, scale, and rounding rules are defined in §3.6d — user code never calls `bcsub`.

**Rationale:** Full policy already argued in 02 §4.2 and accepted in review: bcmath is not guaranteed on standard WP hosting (NFR-04), a runtime engine is prohibited (NFR-01), and float is unsafe for money. The per-plugin namespace (v0.3) is required because vendored helpers are copied into *each* plugin's output — two active WPX plugins defining the same global `Result`/`Decimal` class would be a PHP fatal error. Locked as expensive/semantic (§2.1).

### 2.10 D-11 — Security defaults (confirmed as language law)

**Chosen:**
1. **Deny-by-default:** endpoint without `permission` → `E-WPX201` compile error; `permission: public` is the explicit opt-in (S-5).
2. **CSRF per context:** `csrf: core` (REST — core verifies `X-WP-Nonce`; App Password clients never broken by a redundant check); `csrf: form` (admin forms); `csrf: ajax` (admin-ajax); `csrf: custom` (developer-declared). **Omitting `csrf` on a mutating endpoint (POST/PUT/PATCH/DELETE) → `E-WPX215`** (02 §4.3 table).
3. **Mass assignment:** `create`/`update` accept only `validate`-listed fields via `validated()`; raw `input()` to the model layer = `E-WPX212`; money/privileged fields not client-writable by default (02 §4.3).
4. **Bounded lists:** list-returning endpoints require `paginate:` (else `E-WPX214`); private fields require explicit `select` (02 §4.8).

**Rationale:** This is constraint **C1** (01 §3) — non-negotiable. The four security operations stay visibly separate (S-2). Cross-checked: all enforced in 02 §4.

### 2.11 D-12 — First release targets PHP only

**Chosen:** v0.1 compiler generates **PHP only**. TypeScript/JS/React/Gutenberg-`edit` output ships in Phase 8.

**Rationale:** BLUEPRINT §7 already recommended this — it halves generator work before the proof of concept (Phase 5 milestone: "compile into working native PHP"). Consequences, accepted: the capstone's block `render` compiles to PHP and works today (02 Scenario 10); the `edit` half is deferred (01 §5 list); WPIR is still designed multi-target (01 architecture) so Phase 8 doesn't require redesign. *This is D-03 from the original pending list — now closed.*

### 2.12 D-13 — Capabilities and symbol whitelists (confirmed, two lists)

**Chosen:**
1. **Capability resolution:** core capability list (curated by WPX, versioned per supported WP release) + capabilities declared in this plugin → found in neither = **`E-WPX210` warning** (not error — plugins add arbitrary caps at runtime); `strict_capabilities = true` escalates (02 §4.4).
2. **WP symbol whitelist:** `wp-core-symbols.toml` in the compiler repo, maintained by the WPX project from the WordPress core reference, updated per WP release, changed via reviewed PRs; unknown symbols → `E-WPX211` warning + `unsafe php` or project allowlist in `wpx.toml` (02 §4.5). Format: 2.5 §3.4.
3. **PHP built-ins: a separate list** — `php-core-symbols.toml` (§3.7), covering `strlen`, `sprintf`, `array_*`, `json_*`, `bc*`, etc. Same warning mechanism, different file: the WP list covers WordPress; this one covers PHP itself.

**Rationale:** Corrects the two false claims flagged in review (`read` is core; no WP registry exists). Warnings-not-errors matches S-3 (never claim to prove what runtime grants can change).

---

## 3. Core Language Syntax (Natural base)

> Types shown (`string`, `int`, `decimal`, `bool`, `datetime`, `email`, `list<T>`, `map<K,V>`, `T?`, `Result<T>`) are **provisional** — formally specified with inference/nullability rules in milestone 2.3.

### 3.1 Declarations and variables

```rust
let count = 0                          // mutable, inferred
let name: string = "Aman"              // mutable, annotated
const MAX_PAGE = 100                   // immutable
const MIN_STUDENTS = 0                 // all consts: SCREAMING_SNAKE_CASE (D-3)
```

- **No `$`.** Assignment is `count = count + 1` (`let` declares; `=` assigns; redeclaring with `let` in the same scope is an error).
- Braces for blocks; **no semicolons**; one statement per line.
- **Constant casing is uniform:** every `const`, at any scope, is `SCREAMING_SNAKE_CASE`.

### 3.2 Functions

```rust
fn greet(name: string): string {
    return "Hello " + name
}

fn truncate(text: string, max: int): string {
    if text.length() <= max {
        return text
    }
    return text.slice(0, max)
}
```

- Form: `fn name(params): returnType { … }`. Return type omitted ⇒ `void`.
- `+` concatenates strings (interpolation deferred to 3.1).
- **Calls are positional only — there are no named arguments** (v0.3: `Enrollment.create(student: …)` was a second, undefined call form; it is now `Enrollment.create({ student: … })`, a map literal as an ordinary value — 02 Scenario 6 uses an array literal for exactly this call).
- WPX functions are `snake_case` (D-3).

### 3.3 Classes

```rust
class Invoice {
    let number: string
    let total: decimal
    let paid: bool = false

    fn mark_paid(): void {
        self.paid = true
    }

    fn amount_due(): decimal {
        if self.paid {
            return decimal("0")
        }
        return self.total
    }
}
```

- Fields declared with `let` (mutable) or `const` (immutable); `self.` for instance access; `.` for both instance and static access (`Invoice.find(1)` / `invoice.mark_paid()`).
- `decimal("0")` is the **built-in conversion intrinsic** `decimal(value)` — an ordinary function (not a special call form): converts `string`/`int` to a decimal; an unannotated literal gets **scale 0**. Its full typing rules belong to 2.3.
- Constructors, visibility (`pub`/module-private), and interfaces are specified in 2.3 alongside the type system.
- **When to use `class` vs `model`:** guidance deferred to 2.3 (§8) — rule of thumb in the meantime: `model` = persisted data with storage; `class` = in-memory behavior.

### 3.4 Control flow

```rust
if status == "active" {
    …
} else if status == "pending" {
    …
} else {
    …
}

for student in students {
    total = total + student.balance
}

while attempts < MAX_PAGE {
    attempts = attempts + 1
}

let label = match status {             // exhaustive expression (borrowed from B)
    "active"   => "Active",
    "pending"  => "Pending",
    _          => "Unknown",
}
```

- `==` is **strict** equality in WPX — a deliberate deviation from PHP `==`, to be documented as a named difference when 2.3 specifies equality semantics (deferred; the intent is predictability, trait #3). **Exception — decimals are defined now:** decimal `==`/`!=` compare *numerically*, so `"1.0" == "1.00"` is **true** (§3.6d).
- A **block `{ … }` is usable as an expression** — its value is its last expression-statement (an empty block is `void`). This is what lets a `match` arm perform a side effect (`failure(e) => { error_log(e.message) }`).
- `match` in **statement position** (result discarded, e.g. inside a hook) does not require the arms to share one type; `match` in **expression position** (`let x = match …`, `return match …`) requires it — the precise unification rules belong to 2.3.

### 3.5 Error handling — `find`, persistence, unused `Result`, `?` misuse (v0.3 locked)

**Lookup API — two functions, two types:**

```rust
fn enrollment_fee(course_id: int): Result<decimal> {
    let course = Course.find_or_fail(course_id)?   // find_or_fail → Result<T>
    return success(course.fee)
}

fn student_name(student_id: int): string? {
    let student = Student.find(student_id)         // find → T? (null when missing)
    if student == null {
        return null
    }
    return student.name
}

fn describe(student_id: int): string {
    return match Student.find_or_fail(student_id) {   // Result handled exhaustively
        success(s) => s.name,
        failure(e) => "Error: " + e.message,
    }
}
```

| API | Returns | Missing record |
|-----|---------|----------------|
| `Type.find(id)` | `T?` | `null` |
| `Type.find_or_fail(id)` | `Result<T>` | `failure("not_found", …)` |

**`?` requires a `Result` operand — `E-WPX220` (v0.3):**

```rust
fn broken(student_id: int): Result<string> {
    return Student.find(student_id)?.name   // E-WPX220: ? applied to T?, not Result
}
```

> **E-WPX220:** `?` applied to a non-`Result` value, or used in a body that cannot return a `Result`. *Hint: use `find_or_fail()` for Result propagation, or handle `null` explicitly with `if`.* Legal `?` contexts are exactly: (i) functions declared `Result<T>`, and (ii) **endpoint bodies** (§4.3 — the REST boundary converts an early failure into an error response). Not legal in hooks, filters, `render`, or views — those use `match` or `if`.

**Persistence API — always `Result`:**

| Call | Returns | Notes |
|------|---------|-------|
| `Type.create(fields)` | `Result<T>` | accepts a map — `validated()` or a `{ … }` map literal; mass-assignment rules apply (D-11.3) |
| `instance.save()` | `Result<void>` | one prepared UPDATE/INSERT |
| `Type.lock(id)` | `Result<T>` | row lock — **only valid inside `transaction`**; fetches inside the txn (02 Scenario 6) |
| `instance.refresh()` | `Result<void>` | re-read one row (v0.3.1 — closes the gap flagged in 04 §4.4; used by 03 §4.4's hook example) |

**Unused `Result` is a compile error — `E-WPX213`:** an expression of type `Result` must be consumed by `?`, `match`, assignment, or `return`. A bare `student.save();` statement is rejected — the language's entire error model would otherwise be silently bypassable. (Where no `Result`-returning context exists — hooks, filters, render — `match` is the way to consume it; see the hook example in §4.4.)

**Error code registry (v0.3 — all codes used by this document):**

| Code | Meaning | When |
|------|---------|------|
| E-WPX201 | endpoint has no `permission` (deny-by-default) | compile |
| E-WPX210 | unknown capability (not core, not declared) | warning |
| E-WPX211 | unverified symbol (not in a whitelist) | warning |
| E-WPX212 | raw `input()` passed to the model layer | runtime |
| E-WPX213 | unused `Result` | compile |
| E-WPX214 | unbounded list (no `paginate`/`limit`) | compile |
| E-WPX215 | mutating endpoint missing `csrf` | compile |
| E-WPX216 | `create` call site cannot fill a field (no value, no `default:`, no `auto:`) | **compile** |
| E-WPX217 | `storage: post_meta` model without an explicit `post_type:` link (or link to an undeclared `postType`) | compile |
| E-WPX218 | `storage: table` model declares `post_type:` | compile |
| E-WPX219 | nested `transaction` block | compile |
| E-WPX220 | `?` misuse (non-`Result` operand, or illegal context) | compile |

### 3.6 How it compiles to PHP (v0.3 — locking the expensive semantics)

> The v0.1 audit claimed "everything compiles 1:1." **Corrected:** constructs compile by **direct expansion — small, explicit, runtime-free PHP**, not literal 1:1 text. Nothing requires a WPX engine (NFR-01).

**(a) `Result<T>` → a tiny vendored final class, namespaced per plugin (v0.3 — no cross-plugin collisions):**

> Every WPX plugin gets its **own copy** of the helpers under its slug namespace: `StudentManager\WPX\Result`, `StudentManager\WPX\Decimal`, …. Two active WPX plugins can never collide on a class name (a shared global `Result` would be a PHP fatal error, and helpers cannot be assumed shared because plugins are installed independently). Below, `WPX\Decimal` is shorthand for `<Slug>\WPX\Decimal`.

```php
// vendored: wp-content/plugins/student-manager/wpx/vendor/Result.php
//           namespace StudentManager\WPX;   (small-helper rule, 02 §4.2)
namespace StudentManager\WPX;

final class Result {
    private function __construct(
        private bool $ok,
        private mixed $value,
        private ?\WP_Error $error,
    ) {}
    public static function success(mixed $value): Result { … }
    public static function failure(string $code, string $message): Result { … }  // wraps WP_Error
    public function is_ok(): bool { … }
    public function value(): mixed { … }        // unwrap — compiler-generated paths only
    public function error(): \WP_Error { … }    // for the REST boundary → WP_REST_Server::error
}
```

**(b) `?` → an explicit `if` block:**

```rust
let course = Course.find_or_fail(course_id)?     // WPX
```
```php
$course = CourseModel::find_or_fail($course_id); // generated PHP — returns StudentManager\WPX\Result
if (!$course->is_ok()) {
    return $course;                               // failure propagates as-is (rolls back if inside a transaction — see (c))
}
$course = $course->value();
```

**Legal `?` contexts (v0.3):** (i) functions declared `Result<T>`; (ii) **endpoint bodies** — an early failure propagates to the REST boundary and is converted to a `WP_Error` response (§4.3). Anywhere else (hooks, filters, render, views) is **E-WPX220** — handle with `match`.

**(c) `transaction { … }` → SQL wrapper with an explicit exit on every path (v0.3 — real bug fixed):**

```php
$wpdb->query("START TRANSACTION");
$outcome = (function () use ($wpdb) {
    try {
        /* compiled body — every early exit inside the WPX block
           (`return X`, `?` propagation, `failure(...)`) compiles to
           `return ['rollback', X];` — NEVER a bare return        */
        …
        return ['commit', $end_of_body];           // body finished normally
    } catch (\Throwable $e) {                      // e.g. PHP thrown inside unsafe php
        return ['rollback', Result::failure("transaction_failed", $e->getMessage())];
    }
})();
if ($outcome[0] === 'commit') {
    $wpdb->query("COMMIT");
} else {
    $wpdb->query("ROLLBACK");
    return $outcome[1];                           // propagate the failure to the caller
}
// execution continues after the transaction block
```

Rules:
- **No exit can skip COMMIT or ROLLBACK:** the body is a closure, and *every* exit path — early `return`, `?`, `failure(...)`, thrown PHP — leaves through one of the two outcomes. (v0.1/v0.2's sketch put `COMMIT` at the end of the `try`, so an early return left the transaction open — fixed.)
- On `rollback`, the wrapper **returns the failure from the enclosing function** (only legal where the enclosing body returns `Result` — same rule as `?`).
- **Nested `transaction` blocks are forbidden — `E-WPX219`.** One block per function; savepoints are not in v0.1 and may only be added as a reviewed decision if a real use case appears.
- Requires InnoDB (02 Scenario 6).

**(d) Decimal operators → `<Slug>\WPX\Decimal` calls (v0.3 — scale and rounding defined):**

| WPX expression | Generated PHP |
|---|---|
| `student.balance - course.fee` | `WPX\Decimal::sub($student->balance, $course->fee, 2)` |
| `student.balance + fee` | `WPX\Decimal::add(a, b, scale)` |
| `a * b` | `WPX\Decimal::mul(a, b, scale)` |
| `a / b` | `WPX\Decimal::div(a, b, scale)` |
| `a < b` · `a <= b` | `WPX\Decimal::lt(a, b)` · `WPX\Decimal::lte(a, b)` |
| `a > b` · `a >= b` | `WPX\Decimal::gt(a, b)` · `WPX\Decimal::gte(a, b)` |
| `a == b` · `a != b` | `WPX\Decimal::eq(a, b)` · `WPX\Decimal::neq(a, b)` |

**Scale rules (operand types are `decimal(p1,s1)` and `decimal(p2,s2)`):**

| Operator | Result scale | Rounding |
|---|---|---|
| `+`, `−` | `max(s1, s2)` | none — exact in bcmath |
| `*` | `s1 + s2` (so `decimal(10,2) * decimal(10,2)` → **scale 4**) | none — exact |
| `/` | `max(s1, s2)` | **half-up** (away from zero), applied explicitly |
| comparisons | n/a (returns `bool`) | none |

- The `2` in `Decimal::sub(a, b, 2)` is **not a hardcoded literal** — it is the scale derived from the static type (`decimal(10,2)` → 2), resolved at compile time.
- **Rounding mode is always explicit: `half-up`** — bcmath's default *truncation* is never used silently. Half-up (away from zero) is the money-standard mode; it is a named difference from both PHP float arithmetic and raw bcmath.
- **Assignment/conversion** to a declared `decimal(p, s)` (field, parameter, return) rounds to `s`, half-up.
- **Equality is numeric and scale-insensitive:** `eq("1.0", "1.00")` → `true`. Decimal `==`/`!=` are defined here even though general `==` semantics for other types are deferred to 2.3.
- Scale of an unannotated value (e.g. `decimal("0")`) is 0 until context provides one (2.3).

**(e) C2 corrected:** the audit's "1:1" claim is replaced by *"direct expansion, no runtime engine — **untested until Phase 7 benchmarks**."*

### 3.7 PHP built-ins — the third symbol tier (v0.2)

The D-13 whitelist covers **WordPress**. PHP's own functions need a policy too:

| Tier | List | Rule |
|------|------|------|
| 1. WordPress symbols | `wp-core-symbols.toml` | callable directly; unknown → `E-WPX211` + `unsafe`/allowlist (D-13.2) |
| 2. **PHP built-ins** | **`php-core-symbols.toml`** | pure/stateless functions — `strlen`, `sprintf`, `array_*`, `json_*`, `number_format`, `bc*` — callable directly; same `E-WPX211` mechanism for unknowns |
| 3. Everything else | — | ambient/stateful PHP (`header()`, `session_*`, `mysqli_*`, arbitrary classes) requires `unsafe php` (02 §4.1) |

Note: `bc*` sits in tier 2 (legal to call) but is **discouraged** — decimal operators (§3.6d) are the blessed path and handle scale/fallback automatically. Both list files are maintained alongside each other, per WP/PHP release (D-13.3).

---

## 4. WordPress Constructs (Natural base)

### 4.1 Plugin container, header, imports

```rust
plugin StudentManager {
    header {
        name: "Student Manager"
        slug: "student-manager"
        version: "0.1.0"
        requires: php ">=8.1", wordpress ">=6.4"
        api: version "v1"
        drop_on_uninstall: false            // §4.8
    }

    import "models/student.wpx"             // multi-file only; capstone §7 is single-file
}
```

- Required container (D-5). `slug` + `api: version` generate the REST namespace `student-manager/v1` (02 §4.6 — verified: "namespace comes from the plugin slug + API version in container metadata"). Header fields become the WordPress plugin header comment (name, version, Requires PHP, Requires at least).
- The `slug` also names the vendored-helper namespace: `StudentManager\WPX\Result` (§3.6a).
- Multi-file: `import { Student } from "../models/student.wpx"` (02 §4.9). A symbol is defined **either** in an imported file **or** inline — never both (v0.2 fix).

### 4.2 Models, defaults, and `postType`

```rust
model Student {
    storage: table                      // MANDATORY — table | post_meta (D-9)
    table: "students"
    // no post_type: — table models must not link one (E-WPX218)

    id: int { primary }
    name: string { validate: required.length(2, 100) }
    email: email { validate: required }
    balance: decimal(10, 2) { default: "0" }    // money: string-backed (D-10); default required —
                                                // neither validated nor auto → would be E-WPX216
    status: string { default: "active" }        // not in validate → filled from default
    created_at: datetime { auto: now }          // auto-managed by the model layer
    updated_at: datetime { auto: now }
}
```

**Field reference rule:** always explicit (`Student.balance`) — never a bare identifier (01 §4: no undocumented behavior).

**Defaults (how `create` fills non-validated fields):**

1. Fields **in** the endpoint's `validate` block → filled from `validated()` (client-writable, D-11.3).
2. Fields **not** in `validate` → filled from the field's `{ default: … }`, or `{ auto: … }` (`now`, `uuid`), or server-side code — **never from the request**.
3. **At every `create(...)` call site, each model field must be (a) supplied by the argument, (b) `{ default: … }`, or (c) `{ auto: … }` — otherwise `E-WPX216`, a compile-time error** (the validate set and the model fields are both static, so this is checked at build). This prevents both the silent-NULL insert and the "runtime error nobody sees" cases: a field that is neither client-writable nor defaulted must be filled explicitly by server-side code at the call site.

So `Student.create(validated())` in §4.3 sets `name`/`email` from input, `status` from its default, `balance` from `"0"`, and `created_at`/`updated_at` from `auto: now`. `balance` is not client-writable (money moves only via server-side code, D-11.3) but a fresh row always starts at `0`, never NULL.

**`postType` — the explicit CPT construct (from 02 §4.7):**

```rust
postType "student" {
    label: "Students"
    public: false
    show_ui: true
    supports: ["title", "editor"]
    show_in_rest: true
    rest_base: "students"
}
```

**Pairing is explicit — a `post_type:` link on the model (v0.3, never by name-matching):**

```rust
model StudentMeta {
    storage: post_meta
    post_type: "student"          // explicit link to postType "student"
    …
}
```

| Model storage | `post_type:` | Meaning |
|---|---|---|
| `storage: table` | **must NOT be present** → else **E-WPX218** | custom table only; registering a post type for it would create a second, conflicting `/wp/v2/…` route — forbidden |
| `storage: post_meta` | **required**; must name a declared `postType` → else **E-WPX217** | rows live in posts + postmeta |

No implicit behavior: the link is one visible line, and both broken pairings are compile errors with their own codes (§3.5 registry).

**Lifecycle (v0.3 — item 5 completed):**

| Event | Behavior (decided) |
|-------|-------------------|
| **Activation** | Generated activation hook runs `dbDelta` for `storage: table` models — idempotent, safe on re-activation |
| **Plugin update** | Activation hooks **do not run on update** — `dbDelta` will **not** re-run. Schema changes after first activation are therefore **unsupported until migration lands** (the deferral below, target Phase 6.4) |
| **Deactivation** | Nothing — data preserved |
| **Uninstall** | Generated **`uninstall.php`** (the standard WordPress mechanism) reads `drop_on_uninstall` from the header: `true` → drop this plugin's tables/data; `false` (default) → keep. `register_uninstall_hook` is not used — it stores a callback in the options table, which is exactly the state an uninstall is meant to clear |
| **Multisite** | **Deferred** — per-site vs network activation, and an uninstall that must loop over sites, are not designed here. Owner: project owner. Target: **Phase 6 (6.1) + Spec 3.6** — see §8 |
| **Schema migration** | **Deferred** — adding/removing fields after launch requires data migration. Owner: project owner. Target: **Phase 6 (milestone 6.4, Models & Database Abstractions)** — see §8 |

### 4.3 Endpoints

```rust
endpoint GET "/students" {
    permission: capability("edit_posts")       // deny-by-default (S-5)
    paginate: default 20, max 50                // required on list endpoints (E-WPX214);
                                                // OWNS the locals `page` and `per_page`:
                                                // page ≥ 1, 1 ≤ per_page ≤ 50 — the clamp IS
                                                // this declaration (params: must not redeclare)

    return Student.where(Student.status == "active")
        .select(Student.id, Student.name, Student.email)
        .order(Student.created_at, Order.desc)
        .page(page, per_page)                   // uses the locals paginate: bound
}

endpoint POST "/students" {
    permission: capability("edit_posts")       // (1) authorization → 403
    csrf: core                                  // (4) CSRF: REST — core verifies X-WP-Nonce (D-11.2)

    sanitize {                                  // runs FIRST → cleaned values
        name: trim.strip_tags
        email: lower.trim
    }
    validate {                                  // runs SECOND, on the cleaned values → 400 + writable set
        name: required string(2, 100)
        email: required email
    }

    return Student.create(validated())          // Result<Student> — unwrapped at the boundary (rule below)
}
```

**Endpoint built-ins (v0.3 — declared, so `E-WPX212` has a defined function):**

| Name | Available in | Meaning |
|------|------|------|
| `validated()` | any endpoint body (after `validate`) | map of the sanitized, validated request fields — the **only** client-writable set |
| `input(name)` | any endpoint body | raw request value; passing it to a model call (`create`/`save`/`update`) = **E-WPX212** |
| locals from `params:` | endpoint body | declared request parameters, bound under the same names |
| locals from `paginate:` | list endpoints | `page` and `per_page`, clamped per the declaration |

**`params` binding rule:** `params:` declares request parameters **and binds them as locals under the same names**. Every identifier in the body comes from `params`, `paginate`, `validate`, or `let` — nothing is read implicitly from the request.

**Sanitize → validate order (v0.3 — a security semantic):** `sanitize` runs **first**, `validate` runs **second on the sanitized values** — so validation checks exactly what would be stored, and a value that sanitization empties or mangles fails loudly (400) instead of silently storing modified data.

**Model `validate` vs endpoint `validate` (v0.3 — both apply, at different gates):**
- **Endpoint `sanitize`/`validate`** = the *boundary*: which fields a client may write and their input rules; `validated()` is the result.
- **Model field `{ validate: … }`** = the *storage invariant*: re-checked on **every** write path — endpoints **and** server-side code (e.g. `enroll`). The endpoint's rules define the client-writable subset; the model's rule is the final gate before persistence. Both run; neither replaces the other.

**Endpoint return rule (v0.3 — answers "what does an endpoint return?"):**

| Body returns | Boundary behavior |
|---|---|
| `Result<T>` (e.g. `Student.create(validated())`) | unwrapped: `success(v)` → 2xx + `v` serialized; `failure(code, msg)` → `WP_Error` → REST error response |
| any other value (a list, a page, a map) | 2xx + value serialized |

`?` **is legal inside endpoint bodies** (early failure exits through the same boundary as a returned `failure`). Hooks, filters, `render`, and views have **no such boundary** — `?` there is **E-WPX220**; use `match` or `if`.

**No clause mini-language:** queries are **method chains only** — `where`/`select`/`order`/`page` are ordinary model methods with ordinary argument syntax (same pattern as Scenario 4). The separate `select:`/`order:`/`where:` line grammar is removed.

**`where` predicates (v0.3):** a field reference inside `where(...)` builds a **query condition**, compiled to SQL — `Student.status == "active"` becomes `WHERE status = 'active'`, not a runtime boolean comparison. Field-reference operands in `where` are the one place where `==`/`<`/`>`/`!=` mean "predicate," because that is the documented meaning of `where` (documented, predictable — S-4). Everywhere else, `==` is the runtime operator (§3.4).

**CSRF values (readable, no function-call syntax):** `csrf: core` (REST) · `csrf: form` (admin form POST) · `csrf: ajax` + `action: "name"` · `csrf: custom` + `action: "name"`. **Omitting `csrf` on POST/PUT/PATCH/DELETE → `E-WPX215`** (GET/HEAD need no declaration). Namespace from container (02 §4.6).

### 4.4 Hooks and filters (language reference)

```rust
hook save_post(post_id: int) {                          // action → add_action; no return required
    if get_post_type(post_id) == "student" {            // real WP symbol (v0.2: was post_type())
        match Student.refresh(post_id) {                // Result consumed by match — hooks cannot
            success(_) => {},                           // use '?' (E-WPX220), and a bare call would
            failure(e) => { error_log(e.message) },     // violate E-WPX213 (§3.5); block arms per §3.4
        }
    }
}

filter the_title(title: string, post_id: int): string { // filter → add_filter; return required
    if get_post_type(post_id) != "student" {
        return title
    }
    return title + " (Student)"
}
```

- **`hook`** = WordPress action (`add_action`), typed params, no return required.
- **`filter`** = WordPress filter (`add_filter`), typed params **and** typed return — a `filter` missing a `return` on any path is a compile error.
- **`?` is not legal here** (hooks/filters return nothing/`string`, not `Result`) — a fallible call must be consumed with `match`, as above (E-WPX220 + E-WPX213 close the loophole). `error_log` is a PHP built-in (§3.7 tier 2).
- Params are scalars/typed WPX values only. **`Post` and other WP object types are removed** (v0.2) — typed WP wrappers (`WP_Post` → `Post`) are deferred to 2.5 / Phase 6 (§8).
- Hook **priority** and **accepted-args** are deferred to Phase 6 (milestone 6.2) — §8.
- *Reference note:* these examples use a `"student"` post type, which only exists if a plugin declares `postType`. The capstone (§7) is table-backed and registers none.

### 4.5 Admin pages (`admin_page` — renamed, v0.2)

```rust
admin_page "students" {
    title: "Students"
    permission: capability("edit_posts")
    menu { label: "Students", position: 20, icon: "dashicons-groups" }

    content {
        table of Student.all()
            .order(Student.created_at, Order.desc)
            .limit(50) as student                  // bounded list (D-11.4); row variable DECLARED here
        columns {
            td { student.name }                    // HTML context → auto-escaped (S-1)
            td { student.email }
        }
    }
}
```

- Keyword is **`admin_page`** (snake_case, D-3) — `adminPage` is gone.
- Row variables are always introduced with `as <name>` — never implicit.
- Lists are bounded (`.limit` / `.page`) — `Student.all()` unbounded in a view is rejected by the same `E-WPX214` rule (02 §4.8).
- `content { }` is a **template block** (§4.6): HTML context auto-escapes; bypass requires visible `raw()` (S-1). `table of`, `columns`, `td`, `as` are the **template grammar** — see the honesty note in §5.

### 4.6 Blocks (Gutenberg) — render half only (D-12)

```rust
block "student-manager/student-card" {          // v0.2: namespace/name, namespace = header slug
    title: "Student Card"
    category: "widgets"

    attributes {
        studentId: int = 0                      // v0.2: int — matches find(int); WP-defined attribute name (camelCase exempt, §5)
    }

    render(attributes) {
        let student = Student.find(attributes.studentId)   // find → T? (§3.5)
        if student == null {
            return ""
        }
        return template {                       // same escaped-template mechanism as admin_page (v0.2)
            div(class: "student-card") {
                student.name                    // HTML context → auto-escaped (S-1)
            }
        }
    }

    // edit(attributes) { … } → React output, Phase 8 (deferred per D-12)
}
```

**Escaped templates (v0.2 — item 14):** all markup output — admin views and block renders — happens inside `template { }` (or `content { }`, which is one). Elements are written as `tag(attrs) { children }`; every context (HTML text, attribute, URL) escapes automatically; `raw(...)` is the visible, warned opt-out (S-1). String concatenation with `+` is plain text, not markup — building HTML by hand in WPX output position is not the style. `render` cannot use `?` (E-WPX220) — handle `find`'s `null` with `if`, as above.

### 4.7 Native interoperability (Level 3)

```rust
fn blog_tagline(): string {
    return get_option("blogdescription") ?? ""  // whitelisted symbol — string? (core: mixed; 2.5 §3.5)
}

fn char_count(text: string): int {
    return strlen(text)                         // PHP built-in tier (§3.7) — no unsafe
}

fn legacy_bonus(amount: decimal): decimal {
    unsafe php {                                // RAW PHP, verbatim (02 §4.1)
        // WPX-WARNING: unverified native code (bonus.wpx:8:5)
        $legacy = new \LegacyCalculator();
        return $legacy->compute($amount);       // WPX local 'amount' → PHP $amount
    }
}
```

- Symbol tiers per §3.7; `$` marks native territory (D-6).

### 4.8 (v0.3) Lifecycle — activation, update, deactivation, uninstall, migration

See the full table in §4.2. Summary of decisions:

- **Activation:** generated, `dbDelta`, idempotent — no user-written activation code for `storage: table`.
- **Update:** activation hooks do **not** run on plugin updates → `dbDelta` does not re-run → post-launch schema changes remain unsupported until migration lands (**Phase 6.4** deferral — the two are explicitly tied).
- **Deactivation:** no-op (data preserved).
- **Uninstall:** generated `uninstall.php` gated by `drop_on_uninstall: true` (default `false` — destructive defaults are hidden magic, 01 §4).
- **Multisite:** deferred with destination (§8).
- **Schema migration:** **explicit deferral** — owner: project owner; target: **Phase 6, milestone 6.4** (§8). Until then, adding/removing a model field after first activation is *unsupported* and will be documented as such in Spec v0.1 (3.6 Compatibility Rules).

---

## 5. Consistency Laws and Naming Rules

**One pattern per category** (01 Structured trait):

| Category | Pattern | Example |
|----------|---------|---------|
| Declarations | short keyword + name | `let` `const` `fn` `class` `model` `endpoint` `hook` `filter` `admin_page` `block` `postType` `plugin` |
| Construct metadata | `key: value` | `permission: capability("edit_posts")` |
| Blocks/statements | braces, no semicolons | `{ … }` |
| Field references | **always explicit** | `Student.balance`, `Order.desc` |
| Queries | **method chains only** — no clause mini-language; field refs inside `where` build SQL predicates (§4.3) | `Student.where(…).select(…).order(…).page(…)` |
| Calls | **ordinary positional syntax; no named arguments**; `{ }` map literals are ordinary values | `Student.find(1)`, `Enrollment.create({ student: student.id, course: course.id })` |
| Output | **one template syntax** for all markup — `content`/`template` blocks; `tag(…)`, `table of`, `columns`, `td`, `as` are its fixed, documented grammar (not call forms), all context-escaped | `td { student.name }` |
| Row variables | always introduced with `as` | `… .limit(50) as student` |
| Access | single `.` for instance **and** static | `student.name`, `Student.create` |
| Errors | `Result<T>` + `?` / `match`; unused `Result` = `E-WPX213`; `?` only in legal contexts (§3.5) | `Course.find_or_fail(id)?` |
| Security surfaces | four visible constructs, never implied | `permission` `csrf` `validate` `sanitize` (+ `paginate`) |
| Unsafe boundary | `unsafe php { verbatim PHP }` | `$legacy = …` |

**Honesty note (v0.3):** the law is *one pattern per category* — not "no special forms exist." The template language (`table of`, `columns`, `td`, `as`) **is** a small fixed grammar; it is listed above as its own category with one pattern, its productions are documented in §4.5/§4.6, and its full grammar is specified in 3.1. What the law forbids is *ad-hoc call forms in expression position* — which is why named arguments (v0.2's `student: …`) and `register_post_type("x") { … }` were removed.

**Naming rules:**

| Element | Convention | Example |
|---------|-----------|---------|
| WPX functions/methods | `snake_case` | `list_students`, `order_by` |
| Types | `PascalCase` | `Student`, `Enrollment` |
| Variables/fields | `snake_case` | `student_id`, `created_at` |
| Constants (any scope) | `SCREAMING_SNAKE_CASE` | `MAX_PAGE`, `MIN_STUDENTS` |
| Files | `snake_case` | `student.wpx` |
| **WP-defined names** | **exempt — keep WordPress's own spelling** | block attributes `studentId`, WP hook params |
| WP/PHP symbols | **untouched, always** | `register_post_type`, `get_post_type`, `esc_html`, `WP_Error` |
| Vendored helpers | **per-plugin namespace** | `StudentManager\WPX\Result`, `StudentManager\WPX\Decimal` |
| WPX escape wrappers | WPX API → `snake_case`, compile to WP functions | `escape.html` → `esc_html()` |

---

## 6. Constraint Audit (01 §7 step 3 — design-level; claims marked untested)

> Honesty note: these verdicts grade the **design on paper**. No compiler exists yet; **nothing here has been executed or benchmarked.** Phase 5 (compiler) and Phase 7 (benchmarks) must confirm.

| Constraint | Design-level check | Verdict |
|------------|--------------------|---------|
| **C1 Safety** | Deny-by-default `E-WPX201` · four separate security constructs · explicit `unsafe` with warnings · bounded lists `E-WPX214` · private fields by default · money not client-writable (and never NULL — `default: "0"`) · auto-escape with visible `raw()` · sanitize-before-validate · model invariant re-checked on every write — all specified | ✅ design / ⚠️ **untested** |
| **C2 Performance** | Constructs expand to direct PHP (final class, if-block, closure-wrapped SQL, `<Slug>\WPX\Decimal`); no runtime engine required. **Claim: direct expansion — not "1:1," and untested until Phase 7 benchmarks** | ✅ design / ⚠️ **untested** |
| **C3 Power (never trapped)** | `unsafe php` = verbatim PHP anywhere · two symbol whitelists with escape hatches · Composer classes · demonstrated in capstone §7. **Availability by design; no interop code executed yet** | ✅ design / ⚠️ **untested** |
| **C4 Feasibility (veto)** | Every construct has an identified generation path (§3.6, §4); trickiest items (context-escape table, capability warnings, transaction exits) are compiler-side. **Generation paths identified, not yet implemented** | ✅ design / ⚠️ **untested** |

---

## 7. Capstone Example — the whole language in one plugin

```rust
plugin StudentManager {
    header {
        name: "Student Manager"
        slug: "student-manager"
        version: "0.1.0"
        requires: php ">=8.1", wordpress ">=6.4"
        api: version "v1"
        drop_on_uninstall: false
    }

    // ---- Level 1: WPX Native — data ----------------------------------
    model Student {
        storage: table
        table: "students"

        id: int { primary }
        name: string { validate: required.length(2, 100) }
        email: email { validate: required }
        balance: decimal(10, 2) { default: "0" }   // never NULL; not client-writable (D-11.3)
        status: string { default: "active" }
        created_at: datetime { auto: now }
        updated_at: datetime { auto: now }
    }

    // ---- Level 1: WPX Native — API -----------------------------------
    endpoint GET "/students" {
        permission: capability("edit_posts")
        paginate: default 20, max 50        // owns + clamps locals page, per_page

        return Student.where(Student.status == "active")
            .select(Student.id, Student.name, Student.email)
            .order(Student.created_at, Order.desc)
            .page(page, per_page)
    }

    endpoint POST "/students" {
        permission: capability("edit_posts")
        csrf: core

        sanitize {
            name: trim.strip_tags
            email: lower.trim
        }
        validate {                          // runs on the sanitized values
            name: required string(2, 100)
            email: required email
        }

        // name/email ← validated(); status ← default "active"; balance ← default "0";
        // created_at/updated_at ← auto: now — every field has a source (E-WPX216 clean)
        return Student.create(validated())  // Result<Student> → unwrapped at the boundary
    }

    // ---- Level 2: WPX Advanced — admin UI + business logic -----------
    admin_page "students" {
        title: "Students"
        permission: capability("edit_posts")
        menu { label: "Students", position: 20, icon: "dashicons-groups" }

        content {
            table of Student.all()
                .order(Student.created_at, Order.desc)
                .limit(50) as student
            columns {
                td { student.name }
                td { student.email }
            }
        }
    }

    block "student-manager/student-card" {
        title: "Student Card"
        category: "widgets"
        attributes { studentId: int = 0 }

        render(attributes) {
            let student = Student.find(attributes.studentId)
            if student == null {
                return ""
            }
            return template {
                div(class: "student-card") {
                    student.name
                }
            }
        }
    }

    // Course (courses.wpx) and Enrollment (enrollments.wpx) — ELIDED here
    fn enroll(student_id: int, course_id: int): Result<Enrollment> {
        transaction {
            let student = Student.lock(student_id)?     // Result → '?' (§3.5); lock inside txn (02 Sc.6)
            let course = Course.find_or_fail(course_id)? // find_or_fail → Result (§3.5)

            if student.balance < course.fee {            // decimal operator → WPX\Decimal::lt (§3.6d)
                return failure("insufficient_balance", "Insufficient balance.")
            }
            if course.is_full() {
                return failure("course_full", "Course is full.")
            }

            student.balance = student.balance - course.fee   // decimal operator → WPX\Decimal::sub
            student.save()?                             // Result<void> → '?' (E-WPX213 if bare)

            Enrollment.create({                          // map literal — no named arguments (§3.2)
                student: student.id,
                course: course.id,
            })?
        }                                    // COMMIT on normal end; every early exit ROLLBACKs (§3.6c)

        return success(Enrollment.of(student_id, course_id))
    }

    // ---- Level 3: Native interop (Level 3 = interop ONLY) ------------
    fn legacy_bonus(amount: decimal): decimal {
        unsafe php {
            // WPX-WARNING: unverified native code (wpx:…)
            $legacy = new \LegacyCalculator();
            return $legacy->compute($amount);
        }
    }
}
```

**Level labels:** Level 1 = WPX Native (model, endpoints) · Level 2 = WPX Advanced (admin UI, blocks, hooks/filters, **business logic**, transactions) · **Level 3 = Native interoperability only** (`unsafe php`, whitelisted symbols, Composer/npm) — per 01 §8 (verified: Level 2 = "hooks, filters, services, middleware, custom application logic").

**Construct coverage (v0.3 — acceptance criterion ⑤, honest version):** the capstone exercises models, endpoints (+ built-ins, paginate, sanitize/validate), admin, blocks, `transaction`, decimal operators, and `unsafe php`. The remaining constructs are exercised by the **reference examples**: `class` (§3.3 Invoice), `for`/`while`/`match` (§3.4), `postType` + `post_meta` pairing (§4.2), `hook`/`filter` with `match`-consumed `Result` (§4.4), `get_post_type`/`get_option`/`strlen` (§4.4/§4.7). Criterion ⑤ counts **both** sets; no construct is specified only in prose.

**Coherence checks (v0.3):** single-file — no duplicate import ✓ · no post type → no conflicting `/wp/v2/students` route ✓ · no `the_title` filter ✓ · `Course`/`Enrollment` marked elided ✓ · no `profile_url`/`bio_html` ✓ · admin list bounded ✓ · all identifiers declared (`params`/`paginate` locals, `as student`, `let`) ✓ · no `bcsub` ✓ · `csrf: core` on POST ✓ · `return Student.create(validated())` — single `Result` ✓ · no named arguments ✓ · `balance` has `default: "0"` (E-WPX216 clean) ✓ · every `create` field sourced ✓.

### What the generated PHP looks like (S-4 auditable — sketch for `GET /students`)

```php
// Generated from capstone students endpoint — do not edit; regenerated by `wpx build`
add_action('rest_api_init', function () {
    register_rest_route('student-manager/v1', '/students', [
        'methods'             => 'GET',
        'permission_callback' => function () {
            return current_user_can('edit_posts');          // authorization (D-11.1)
        },
        'callback'            => function ($request) {
            $page     = max(1, (int) ($request['page'] ?? 1));        // declared + clamped by paginate:
            $per_page = min(50, max(1, (int) ($request['per_page'] ?? 20)));  // min(50) = paginate: max 50
            // model layer — prepared SELECT ... WHERE status = %s
            //               ORDER BY created_at DESC LIMIT/OFFSET
            $rows = StudentModel::query()
                ->where('status', 'active')
                ->select(['id', 'name', 'email'])
                ->order('created_at', 'DESC')
                ->limit($per_page, ($page - 1) * $per_page)
                ->get();
            return rest_ensure_response([
                'items' => $rows, 'page' => $page, 'per_page' => $per_page,
            ]);
        },
    ]);
});                                                     // closure closes with '}' (v0.2 fix)
```

Corrections vs v0.1: bracket fixed · `created_at` (was `created`) · WHERE `status = 'active'` included · `page`/`per_page` now **owned and clamped by `paginate:`** — the clamp (`min(50)`) in PHP traces to `max 50` in the WPX source; there is no second, unlinked declaration.

### Read test (01 §9 — two-second test, Plugin Builder persona)

Reading the capstone top-to-bottom, a basic-PHP developer should be able to say: *"A plugin called Student Manager. Students in a table with defaults for status, balance and timestamps. GET lists active staff-only, paginated, no balances exposed. POST creates students from validated fields only, staff-only, core nonce. There's an admin page (50 max) and a Gutenberg card that shows a student's name, an enroll function that locks rows and moves money atomically returning a Result, and one block of raw PHP for an old library."* — **that is the acceptance bar for review.**

### Traceability (01 §7: every construct traces to evidence)

| Construct | Evidence |
|-----------|----------|
| `plugin`/`header`/`import` | 02 §4.9 |
| `model` + `storage` + defaults | 02 Scenario 1, §4.7 · defaults = v0.2 (flagged new) |
| `postType` + explicit `post_type:` link | 02 §4.7 · link field + E-WPX217/218 = v0.3 (flagged new) |
| `endpoint` + security blocks + method-chain queries + built-ins | 02 Scenarios 2, 7 · chain = v0.2 · `validated()`/`input()` declared, return rule = v0.3 (flagged new) |
| `hook` / `filter` | 02 Scenario 3 + §4.4 reference · `get_post_type` fix = v0.2 · `match`-consumed Result = v0.3 |
| `admin_page` + escaping + `as` row vars | 02 Scenarios 5, 11 · rename + `as` = v0.2 |
| `block` (render, `namespace/name`, template) | 02 Scenario 10 (D-12) · namespace + template = v0.2 |
| `fn`/`let`/`const`/`for`/`while`/`match`/`?` | 02 Scenario 8 + B borrow (02 §7) |
| `find`/`find_or_fail`/persistence `Result` | v0.2 semantics (§3.5) — **new vs 02, feeds 2.3** · E-WPX220 = v0.3 |
| `Result` class (per-plugin namespace) / `?` expansion / decimal ops + scale rules | v0.2 compilation, v0.3 namespace + scales (§3.6) — **new vs 02, feeds 2.3/3.5** |
| `transaction` + `.lock()` | 02 Scenario 6 · closure exit semantics = v0.3 (02's own sketch shares the pre-fix flaw — flagged §9) |
| `unsafe php` (verbatim) | 02 Scenario 9, §4.1 |
| PHP built-in tier | v0.2 (§3.7) — **new vs 02** |
| `escape.html` wrappers | 02 Scenario 11 (§4.5) |

---

## 8. Deferrals (honest list, with destinations — v0.3 expanded)

| Deferred item | Destination |
|---|---|
| Type inference, generics, nullability, `==`/truthiness semantics (non-decimal), string interpolation, **class-vs-model guidance**, constructor/visibility | **2.3 Type System** |
| Module resolution mechanics, dependency/version management | 2.4 Module & Package System |
| Interop boundary typing + whitelist file formats | ✅ **resolved — 2.5 Native Interoperability** |
| **Typed WP object wrappers** (`WP_Post` → `Post`) | **Phase 6** (2.5 §3.3 — no driving example; 03 v0.2 already removed object types from params) |
| **Schema migration** (owner: project owner; tied to "activation doesn't run on update", §4.2) | **Phase 6 — 6.4 Models & Database Abstractions** |
| **Multisite** — per-site vs network activation; network-wide uninstall loop (uninstall.php per site) | **Phase 6 — 6.1 Project Structure + Spec 3.6** |
| **Nested transactions / savepoints** (currently forbidden, E-WPX219) | revisit only on a demonstrated use case — reviewed decision before adding |
| **Hook priority & accepted-args** | Phase 6 — 6.2 Hooks and Filters |
| **Services and middleware** (Level 2 requirement) | Phase 6 |
| **Shortcodes** | Phase 6 |
| **Options / settings pages** | Phase 6 |
| **AJAX (admin-ajax)** | Phase 6 |
| **WP-Cron** | Phase 6 |
| **Taxonomies** | Phase 6 — 6.3 CPTs and Taxonomies |
| **Theme and mu-plugin container variants** (02 OQ-4) | Phase 6 — 6.1 Project Structure |
| EBNF grammar (incl. template-block productions), token definitions | 3.1 Formal Grammar |
| Full WPX→PHP mapping tables | 3.5 Compilation Rules |
| Supported PHP/WP versions | 3.6 Compatibility Rules |
| Gutenberg `edit` half (React), TS/JS generation | Phase 8 (D-12) |
| VS Code/CLI/debugging | Phase 9 |

---

## 9. Acceptance Status (honest) + Citation Verification

| Criterion (from §0) | Status |
|---|---|
| D-3…D-13 all decided with whole-example rationale (§2) | ✅ |
| Expensive decisions locked incl. find/persistence, Result compilation + `?` legality, transaction exits, decimal operators + scale/rounding, helper namespacing, endpoint return rule, sanitize→validate, unsafe=raw-PHP, field refs, storage, defaults (§2.1, §3.5–3.6, §4.2–4.3) | ✅ |
| Constraint audit C1–C4 — design-level, untested claims marked (§6) | ✅ |
| Consistency laws cover every construct incl. queries, output grammar, row vars, calls (§5 + honesty note) | ✅ |
| Capstone **plus reference examples** exercise every construct without contradiction (§0 ⑤, §7 coverage list) | ✅ |
| Coherence checks pass for all v0.3 fix-items (§7) | ✅ |
| Traceability: every construct → 02 evidence or flagged new (§7) | ✅ |
| Deferral list with destinations (§8) | ✅ |
| Read test defined (01 §9) | ✅ (empirical run pending review/usability testing) |
| **Citation verification vs 01 v0.3 / 02 v0.4 (item 18, v0.2)** | ✅ — table below |
| **Three citations spot-checked on owner request (v0.3)** | ✅ — all three verified below |
| **Reviewed and approved by owner** | ✅ approved (Dec 2026) |
| Milestone 2.2 marked complete | ✅ |

**Citation verification results (item 18, v0.2):**

| Citation in v0.1 | Check result |
|---|---|
| "01 Rule C-5" (§2.5) | ❌ **not a live rule** in 01 v0.3 — only appears in a historical table (§5) → **removed** (D-6 now argued on its own merits) |
| "01 Rule: familiarity must not lie" (§3.4) | ❌ **not present** in 01 v0.3 → **removed**; strict-`==` intent now cited as trait #3 (Predictable) with rules deferred to 2.3 |
| "02 §6.2 note" (§2.3) | ❌ §6.2 has no such note → **corrected to 02 §7** (borrow mapping) |
| 01 §1 traits · §3 C1–C4 + ranked · §4 hidden-magic · §6 Five Security Principles (S-1…S-5) · §7 process (constraint audit = step 3) · §8 three-level · §9 read test | ✅ all verified present with matching names |
| 02 §4.1 unsafe · §4.2 decimal/helpers · §4.3 CSRF/mass-assignment · §4.4 capabilities · §4.5 whitelist · §4.6 namespace · §4.7 model/postType · §4.8 deny-default/bounds · §4.9 containers | ✅ all verified |
| 02 §6.2 Axis-A mean **4.50** · §6.3 Axis-D mean **4.50** · §7 falsifier 4 · §8 D-3…D-13 · Scenarios 1,2,3,5,6,7,8,9,10,11 · Axis C naming | ✅ all verified |

**Three spot-checks on owner request (v0.3):**

| Citation | Where checked | Result |
|---|---|---|
| "01 §8 three-level model — Level 3 = native interop; business logic = Level 2" | 01 §8 table: Level 1 Native (`model`, `endpoint`, `hook`) · Level 2 Advanced ("hooks, filters, services, middleware, **custom application logic**") · Level 3 Native Interoperability (C3 floor) | ✅ verified — also confirms the v0.2 level relabeling |
| "02 §4.6 — namespace from slug + api version" | 02 §4.6: *"The namespace comes from the plugin slug + API version in container metadata — never hardcoded per endpoint"* | ✅ verified |
| "02 Scenario 6 — lock inside the transaction, FOR UPDATE, InnoDB" | 02 Sc.6: fetch + `Student::lock()` **inside** the txn, `SELECT … FOR UPDATE`, InnoDB required, rollback on failure | ✅ verified — **but 02's own PHP sketch there (`try { body; COMMIT }`) shares the early-return flaw fixed in §3.6c**; flagged for the next 02 revision (02 is an approved doc — not edited without instruction) |

---

*Next: review cycle on this document (items 1–6 first per reviewer) → 2.3 Type System (`find`/`Result`/decimal-operator decisions feed directly into it).*

*See also: [01-language-philosophy.md](01-language-philosophy.md) · [02-syntax-exploration.md](02-syntax-exploration.md) · [../../PROGRESS.md](../../PROGRESS.md)*
