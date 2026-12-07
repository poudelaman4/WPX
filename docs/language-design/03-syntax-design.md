# WPX Language Design — 2.2 Syntax Design

**Version:** 0.2 (Draft for Review)
**Phase:** 2 — Language Research & Design
**Status:** 🔨 Draft — awaiting review
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved) · `02-syntax-exploration.md` v0.4 (evidence)

> **What changed in v0.2 (review items 1–18):**
> 1. **`find` semantics locked** — `find(): T?` · `find_or_fail(): Result<T>` · persistence (`create`/`save`/`lock`) returns `Result<T>` · bare unused `Result` = `E-WPX213`; capstone uses `?`.
> 2. **`Result`/`?` compilation defined** — `Result` = tiny vendored final class (not `WP_Error` directly); `?` = explicit `if`-block expansion; C2 "1:1" claim corrected.
> 3. **Decimal operators defined** — `+ - * / < >` compile to `WPX\Decimal`; `bcsub` removed from capstone; **PHP built-in policy** added as a third symbol tier, separate from the WP whitelist.
> 4. **model/postType resolved** — explicit `postType` construct restored (02 §4.7); capstone is table-only: no CPT, no conflicting `/wp/v2` route, `the_title` filter removed from capstone.
> 5. **Lifecycle section added** — activation (`dbDelta`, idempotent), deactivation (keep), uninstall (opt-in drop) decided; **schema migration explicitly deferred** with owner + phase (§4.8).
> 6. **Hidden magic removed** — row variables declared (`… as student`), `params` binding rule stated, query clauses replaced by **method chains** (no mini-language), special `register_post_type { }` call form **removed**.
> 7–16. **Real errors fixed** — `get_post_type` · `Post` removed · block `namespace/name` · `studentId: int` · generated-PHP sketch corrected (bracket, `created_at`, WHERE clause, `per_page` declared) · duplicate import removed, `Course`/`Enrollment` elided, `profile_url` removed, admin list bounded · `admin_page` keyword, WP-name exemption for block attributes, constant casing unified · `csrf: core` + omission rule (`E-WPX215`) · model defaults (`default:`/`auto:`) defined · block `render` uses escaped `template { }` · capstone levels relabeled · audit verdicts softened to "design / untested".
> 17. **Deferrals expanded** with destination milestones (§8).
> 18. **Citations verified** against 01 v0.3 and 02 v0.4 — three bad citations corrected (see §9).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Turn the selected Natural style into a complete, consistent language design: decide **D-3…D-13** from whole examples (01 §7 process), fix the core syntax (variables, functions, classes, control flow, error handling), and fix the WordPress construct set (models, endpoints, hooks, filters, components, admin, interop). |
| **Deliverables** | This document · decision log with rationale · consistency laws · constraint audit · complete capstone example · deferral list for 2.3–3.6 |
| **Dependencies** | ✅ 01 Philosophy v0.3 (approved) · ✅ 02 Exploration v0.4 (evidence base) · partial: BLUEPRINT v0.1 (Phase 1.3/1.4 still in progress) · **produces:** input for 2.3 Type System, 2.4 Modules, 2.5 Interop, and Phase 3 Specification |
| **Acceptance criteria** | ① every decision D-3…D-13 resolved with whole-example rationale ② expensive semantic decisions locked (error model, decimal, unsafe, security defaults, field refs, storage, find/persistence results) ③ constraint audit C1–C4 passes (design-level, claims marked untested) ④ consistency laws cover every construct ⑤ capstone example exercises every construct without contradiction ⑥ honest deferral list |
| **Testing** | Read test on capstone (two-second test, Plugin Builder persona) · constraint audit (01 §7 step 3) · traceability check: every construct traces to a 02 scenario or is flagged new · review cycle (same standard as 01/02) |

---

## 1. Scope: What This Document Decides vs. Defers

**Decides now** (semantic/expensive decisions first — per the project rule: *polish of keywords is cheap, semantics are expensive*):

- D-3 … D-13 (§2), including the expensive set locked in §2.1
- Core syntax: declarations, functions, classes, control flow, error handling (§3) — including **how `Result`, `?`, `transaction`, and decimal operators compile** (§3.6)
- WordPress constructs: plugin container, models (+ defaults, `postType`, lifecycle), endpoints, hooks/filters, admin pages, blocks, interop (§4)
- Consistency laws and naming rules (§5)

**Defers** (with destinations — full list in §8):

| Topic | Goes to |
|-------|---------|
| Type inference, generics, nullability rules, equality/truthiness semantics (`==` strictness), string interpolation, class-vs-model guidance | 2.3 Type System |
| Module resolution mechanics, dependency/version management | 2.4 Module & Package System |
| Interop boundary typing, WP object types (`WP_Post` wrappers), whitelist file format details | 2.5 Native Interoperability |
| Formal grammar (EBNF), token definitions | 3.1 Formal Grammar |
| Full WPX→PHP construct mapping tables | 3.5 Compilation Rules |
| Supported PHP/WP versions | 3.6 Compatibility Rules |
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
| **Expensive (semantics)** | Error model (D-8) incl. `find`/persistence results (§3.5) · `Result`/`?` compilation (§3.6) · decimal operators (§3.6) · decimal representation (D-10) · **unsafe = raw PHP passthrough** (02 §4.1, reaffirmed) · security defaults (D-11) · explicit field references (`Student.balance`) · model storage (D-9) · model defaults (§4.2) · deny-by-default (S-5) | This document + 01 §3 constraints | **Locked** — changing any of these later breaks generated code, user programs, or security assumptions |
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

**Rationale (whole-example):** Scenario 6 shows all three models; C's `?` (`let course = Course.find_or_fail(id)?`) is the tersest propagation that stays explicit — every `?` is a visible failure path. Exceptions (A) hide failure paths in control flow the reader can't see; `match` (B) is verbose but exhaustive — hence *both* are in the language: `?` for propagation, `match` for handling. The error model was named in the project's *expensive-to-change* list — locked here, with its PHP compilation defined in §3.6.

### 2.8 D-9 — Model storage is explicit, always

**Chosen:** `storage: table` or `storage: post_meta` is **mandatory** — there is no default.

**Rationale:** Storage choice determines the database schema; changing it later migrates data — *expensive* by the project's own test. A default would be active only implicitly → **hidden magic by 01 §4's definition** (not inferable from the source line you're reading). Cost is one line, already present in every 02 example (Scenario 1). Predictability (trait #3) beats one saved line. (Relationship: `storage: post_meta` requires an explicit paired `postType` — §4.2; `storage: table` pairs with none — 02 §4.7.)

### 2.9 D-10 — `decimal` = string + `WPX\Decimal` (confirmed)

**Chosen:** string-backed; arithmetic via generated `WPX\Decimal`; bcmath feature-detected with **vendored pure-PHP fallback**; **small-helper rule** permits static vendored helpers (`Decimal`, `Result`) under NFR-01/NFR-04; float never used; JSON serializes as string. Operators are defined in §3.6 — user code never calls `bcsub`.

**Rationale:** Full policy already argued in 02 §4.2 and accepted in review: bcmath is not guaranteed on standard WP hosting (NFR-04), a runtime engine is prohibited (NFR-01), and float is unsafe for money. Locked as expensive/semantic (§2.1).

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
2. **WP symbol whitelist:** `wp-core-symbols.txt` in the compiler repo, maintained by the WPX project from the WordPress core reference, updated per WP release, changed via reviewed PRs; unknown symbols → `E-WPX211` warning + `unsafe php` or project allowlist in `wpx.toml` (02 §4.5).
3. **PHP built-ins: a separate list** — `php-core-symbols.txt` (§3.7), covering `strlen`, `sprintf`, `array_*`, `json_*`, `bc*`, etc. Same warning mechanism, different file: the WP list covers WordPress; this one covers PHP itself.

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

- `==` is **strict** equality in WPX — a deliberate deviation from PHP `==`, to be documented as a named difference when 2.3 specifies equality semantics (deferred; the intent is predictability, trait #3).

### 3.5 Error handling — `find`, persistence, and unused `Result` (v0.2 locked)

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

**Persistence API — always `Result`:**

| Call | Returns | Notes |
|------|---------|-------|
| `Type.create(validated())` | `Result<T>` | mass-assignment rules apply (D-11.3) |
| `instance.save()` | `Result<void>` | one prepared UPDATE/INSERT |
| `Type.lock(id)` | `Result<T>` | row lock — **only valid inside `transaction`**; fetches inside the txn (02 Scenario 6) |

**Unused `Result` is a compile error — `E-WPX213`:** an expression of type `Result` must be consumed by `?`, `match`, assignment, or `return`. A bare `student.save();` statement is rejected — the language's entire error model would otherwise be silently bypassable.

### 3.6 How it compiles to PHP (v0.2 — locking the expensive semantics)

> The v0.1 audit claimed "everything compiles 1:1." **Corrected:** constructs compile by **direct expansion — small, explicit, runtime-free PHP**, not literal 1:1 text. Nothing requires a WPX engine (NFR-01).

**(a) `Result<T>` → a tiny vendored final class** (not `WP_Error` directly — `WP_Error` has no success variant, and direct use would lose exhaustiveness):

```php
// vendored: wp-content/plugins/<slug>/wpx/vendor/Result.php  (small-helper rule, 02 §4.2)
final class Result {
    private function __construct(
        private bool $ok,
        private mixed $value,
        private ?WP_Error $error,
    ) {}
    public static function success(mixed $value): Result { … }
    public static function failure(string $code, string $message): Result { … }  // wraps WP_Error
    public function is_ok(): bool { … }
    public function value(): mixed { … }        // unwrap — compiler-generated paths only
    public function error(): WP_Error { … }     // for the REST boundary → WP_REST_Server::error
}
```

**(b) `?` → an explicit `if` block:**

```rust
let course = Course.find_or_fail(course_id)?     // WPX
```
```php
$course = CourseModel::find_or_fail($course_id); // generated PHP
if (!$course->is_ok()) {
    return $course;                               // failure propagates as-is
}
$course = $course->value();
```

Rule: `?` is legal **only** in functions whose return type is `Result<T>` (type-checked in 2.3).

**(c) `transaction { … }` → SQL wrapper:**

```php
$wpdb->query("START TRANSACTION");
try { /* body; Student::lock() → SELECT … FOR UPDATE */ $wpdb->query("COMMIT"); }
catch (…) { $wpdb->query("ROLLBACK"); return Result::failure(...); }
```
Any early return / `?` propagation / `failure(...)` inside the block triggers `ROLLBACK` (02 Scenario 6). Requires InnoDB.

**(d) Decimal operators → `WPX\Decimal` calls** (v0.2 — `bcsub` is gone from user code):

| WPX expression | Generated PHP |
|---|---|
| `student.balance - course.fee` | `WPX\Decimal::sub($student->balance, $course->fee, 2)` |
| `student.balance + fee` | `WPX\Decimal::add(…)` |
| `a * b` / `a / b` | `WPX\Decimal::mul(…)` / `WPX\Decimal::div(…)` |
| `a < b`, `a >= b` | `WPX\Decimal::lt(a, b)` / `WPX\Decimal::gte(a, b)` (via `bccomp` when present, pure-PHP fallback otherwise — 02 §4.2) |

Scale (from `decimal(10,2)`) is fixed at compile time; JSON output is a string.

**(e) C2 corrected:** the audit's "1:1" claim is replaced by *"direct expansion, no runtime engine — **untested until Phase 7 benchmarks**."*

### 3.7 PHP built-ins — the third symbol tier (v0.2)

The D-13 whitelist covers **WordPress**. PHP's own functions need a policy too:

| Tier | List | Rule |
|------|------|------|
| 1. WordPress symbols | `wp-core-symbols.txt` | callable directly; unknown → `E-WPX211` + `unsafe`/allowlist (D-13.2) |
| 2. **PHP built-ins** | **`php-core-symbols.txt`** | pure/stateless functions — `strlen`, `sprintf`, `array_*`, `json_*`, `number_format`, `bc*` — callable directly; same `E-WPX211` mechanism for unknowns |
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

    import models.student                   // multi-file only; capstone §7 is single-file
}
```

- Required container (D-5). `slug` + `api: version` generate the REST namespace `student-manager/v1` (02 §4.6). Header fields become the WordPress plugin header comment (name, version, Requires PHP, Requires at least).
- Multi-file: `import { Student } from "../models/student.wpx"` (02 §4.9). A symbol is defined **either** in an imported file **or** inline — never both (v0.2 fix).

### 4.2 Models, defaults, and `postType`

```rust
model Student {
    storage: table                      // MANDATORY — table | post_meta (D-9)
    table: "students"

    id: int { primary }
    name: string { validate: required.length(2, 100) }
    email: email { validate: required }
    balance: decimal(10, 2)             // money: string-backed (D-10)
    status: string { default: "active" }        // not in validate → filled from default
    created_at: datetime { auto: now }          // auto-managed by the model layer
    updated_at: datetime { auto: now }
}
```

**Field reference rule:** always explicit (`Student.balance`) — never a bare identifier (01 §4: no undocumented behavior).

**Defaults (v0.2 — how `create(validated())` fills non-validated fields):**

1. Fields **in** the endpoint's `validate` block → filled from `validated()` (client-writable, D-11.3).
2. Fields **not** in `validate` → filled from the field's `{ default: … }`, or `{ auto: … }` (`now`, `uuid`), or server-side code — **never from the request**.
3. A required field with no default and not provided at create → `E-WPX216` (creation fails loudly, not silently).

So `Student.create(validated())` sets `name`/`email` from input, `status` from its default, and `created_at`/`updated_at` from `auto: now`. `balance` is neither validated nor defaulted → not set by this endpoint at all (money moves only via server-side code, D-11.3).

**`postType` — the explicit CPT construct (restored from 02 §4.7):**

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

**Pairing rules (02 §4.7 — no implicit behavior):**

| Model storage | `postType` | Meaning |
|---|---|---|
| `storage: table` | **must NOT be paired** | custom table only; registering a post type for it would create a second, conflicting `/wp/v2/…` route — forbidden (v0.2: this is why the capstone has no post type) |
| `storage: post_meta` | **must be paired** | rows live in posts + postmeta; compile error if missing |

**Lifecycle (v0.2 — item 5):**

| Event | Behavior (decided) |
|-------|-------------------|
| **Activation** | Generated activation hook runs `dbDelta` for `storage: table` models — idempotent, safe on re-activation |
| **Deactivation** | Nothing — data preserved |
| **Uninstall** | Tables/data removed **only** if `drop_on_uninstall: true` in the header; otherwise kept (default `false`) |
| **Schema migration** | **Deferred** — adding/removing fields after launch requires data migration. Owner: project owner. Target: **Phase 6 (milestone 6.4, Models & Database Abstractions)** — see §8 |

### 4.3 Endpoints

```rust
endpoint GET "/students" {
    permission: capability("edit_posts")       // deny-by-default (S-5)
    paginate: default 20, max 50                // required on list endpoints (E-WPX214)
    params: { page: int = 1, per_page: int = 20 }   // declares AND binds locals by name

    return Student.where(Student.status == "active")
        .select(Student.id, Student.name, Student.email)
        .order(Student.created_at, Order.desc)
        .page(page, per_page)
}

endpoint POST "/students" {
    permission: capability("edit_posts")       // (1) authorization → 403
    csrf: core                                  // (4) CSRF: REST — core verifies X-WP-Nonce (D-11.2)

    validate {                                  // (2) validation → 400 + writable set
        name: required string(2, 100)
        email: required email
    }
    sanitize {                                  // (3) sanitization → cleaned values
        name: trim.strip_tags
        email: lower.trim
    }

    return success(Student.create(validated()))
}
```

**No clause mini-language (v0.2 — item 6):** queries are **method chains only** — `where`/`select`/`order`/`page` are ordinary model methods with ordinary argument syntax (same pattern as Scenario 4). The separate `select:`/`order:`/`where:` line grammar is removed.

**`params` binding rule:** `params:` declares request parameters **and binds them as locals under the same names**. Every identifier in the body comes from `params`, `validate`, or `let` — nothing is read implicitly from the request. (`page` and `per_page` above are declared; the generated PHP reads `$request['page']` / `$request['per_page']` and nothing else.)

**CSRF values (readable, no function-call syntax):** `csrf: core` (REST) · `csrf: form` (admin form POST) · `csrf: ajax` + `action: "name"` · `csrf: custom` + `action: "name"`. **Omitting `csrf` on POST/PUT/PATCH/DELETE → `E-WPX215`** (GET/HEAD need no declaration). Namespace from container (02 §4.6).

### 4.4 Hooks and filters (language reference)

```rust
hook save_post(post_id: int) {                          // action → add_action; no return required
    if get_post_type(post_id) == "student" {            // real WP symbol (v0.2: was post_type())
        Student.refresh(post_id)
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
- `content { }` is a **template block** (§4.6): HTML context auto-escapes; bypass requires visible `raw()` (S-1).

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

**Escaped templates (v0.2 — item 14):** all markup output — admin views and block renders — happens inside `template { }` (or `content { }`, which is one). Elements are written as `tag(attrs) { children }`; every context (HTML text, attribute, URL) escapes automatically; `raw(...)` is the visible, warned opt-out (S-1). String concatenation with `+` is plain text, not markup — building HTML by hand in WPX output position is not the style.

### 4.7 Native interoperability (Level 3)

```rust
fn blog_tagline(): string {
    return get_option("blogdescription")        // whitelisted WP symbol (D-13.2) — no unsafe
}

fn char_count(text: string): int {
    return strlen(text)                         // PHP built-in tier (§3.7) — no unsafe
}

fn legacy_bonus(amount: decimal): decimal {
    unsafe php {                                // RAW PHP, verbatim (02 §4.1)
        // WPX-WARNING: unverified native code (bonus.wpx:8:5)
        $legacy = new LegacyCalculator();
        return $legacy->compute($amount);       // WPX local 'amount' → PHP $amount
    }
}
```

- Symbol tiers per §3.7; `$` marks native territory (D-6).

### 4.8 (v0.2) Lifecycle — activation, deactivation, uninstall, migration

See the table in §4.2. Summary of decisions:

- **Activation:** generated, `dbDelta`, idempotent — no user-written activation code for `storage: table`.
- **Deactivation:** no-op (data preserved).
- **Uninstall:** removal gated by `drop_on_uninstall: true` (default `false` — destructive defaults are hidden magic, 01 §4).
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
| Queries | **method chains only** — no clause mini-language | `Student.where(…).select(…).order(…).page(…)` |
| Call forms | **no special forms** — array arguments are `{ }` map literals | `register_post_type("x", { label: "…" })` *(only reachable via `postType`/`hook` bodies in WPX)* |
| Output | only inside `template`/`content` blocks — context-escaped | `td { student.name }` |
| Row variables | always introduced with `as` | `… .limit(50) as student` |
| Access | single `.` for instance **and** static | `student.name`, `Student.create` |
| Errors | `Result<T>` + `?` / `match`; unused `Result` = `E-WPX213` | `Course.find_or_fail(id)?` |
| Security surfaces | four visible constructs, never implied | `permission` `csrf` `validate` `sanitize` (+ `paginate`) |
| Unsafe boundary | `unsafe php { verbatim PHP }` | `$legacy = …` |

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
| WPX escape wrappers | WPX API → `snake_case`, compile to WP functions | `escape.html` → `esc_html()` |

---

## 6. Constraint Audit (01 §7 step 3 — design-level; claims marked untested)

> v0.2 honesty note: these verdicts grade the **design on paper**. No compiler exists yet; **nothing here has been executed or benchmarked.** Phase 5 (compiler) and Phase 7 (benchmarks) must confirm.

| Constraint | Design-level check | Verdict |
|------------|--------------------|---------|
| **C1 Safety** | Deny-by-default `E-WPX201` · four separate security constructs · explicit `unsafe` with warnings · bounded lists `E-WPX214` · private fields by default · money not client-writable · auto-escape with visible `raw()` — all specified | ✅ design / ⚠️ **untested** |
| **C2 Performance** | Constructs expand to direct PHP (final class, if-block, SQL wrapper, `WPX\Decimal`); no runtime engine required. **Claim: direct expansion — not "1:1," and untested until Phase 7 benchmarks** | ✅ design / ⚠️ **untested** |
| **C3 Power (never trapped)** | `unsafe php` = verbatim PHP anywhere · two symbol whitelists with escape hatches · Composer classes · demonstrated in capstone §7. **Availability by design; no interop code executed yet** | ✅ design / ⚠️ **untested** |
| **C4 Feasibility (veto)** | Every construct has a identified generation path (§3.6, §4); trickiest items (context-escape table, capability warnings) are compiler-side. **Generation paths identified, not yet implemented** | ✅ design / ⚠️ **untested** |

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
        balance: decimal(10, 2)
        status: string { default: "active" }
        created_at: datetime { auto: now }
        updated_at: datetime { auto: now }
    }

    // ---- Level 1: WPX Native — API -----------------------------------
    endpoint GET "/students" {
        permission: capability("edit_posts")
        paginate: default 20, max 50
        params: { page: int = 1, per_page: int = 20 }

        return Student.where(Student.status == "active")
            .select(Student.id, Student.name, Student.email)
            .order(Student.created_at, Order.desc)
            .page(page, per_page)
    }

    endpoint POST "/students" {
        permission: capability("edit_posts")
        csrf: core

        validate {
            name: required string(2, 100)
            email: required email
        }
        sanitize {
            name: trim.strip_tags
            email: lower.trim
        }

        // name/email ← validated(); status ← default "active";
        // created_at/updated_at ← auto: now; balance ← NOT settable here (D-11.3)
        return success(Student.create(validated()))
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

            Enrollment.create(student: student.id, course: course.id)?
        }                                    // COMMIT; any failure/'?' → ROLLBACK

        return success(Enrollment.of(student_id, course_id))
    }

    // ---- Level 3: Native interop (Level 3 = interop ONLY) ------------
    fn legacy_bonus(amount: decimal): decimal {
        unsafe php {
            // WPX-WARNING: unverified native code (wpx:…)
            $legacy = new LegacyCalculator();
            return $legacy->compute($amount);
        }
    }
}
```

**Level labels (v0.2 fix):** Level 1 = WPX Native (model, endpoints) · Level 2 = WPX Advanced (admin UI, blocks, hooks/filters, business logic, transactions) · **Level 3 = Native interoperability only** (`unsafe php`, whitelisted symbols, Composer/npm) — per 01 §8. The previous "business logic = Level 3" label was wrong.

**Coherence checks (v0.2):** single-file — no duplicate import ✓ · no post type → no conflicting `/wp/v2/students` route ✓ · no `the_title` filter ✓ · `Course`/`Enrollment` marked elided ✓ · no `profile_url`/`bio_html` ✓ · admin list bounded ✓ · all identifiers declared (`params`, `as student`, `let`) ✓ · no `bcsub` ✓ · `csrf: core` on POST ✓.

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
            $page     = max(1, (int) ($request['page'] ?? 1));        // from params: (declared)
            $per_page = min(50, max(1, (int) ($request['per_page'] ?? 20)));  // from params: (declared)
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

Corrections vs v0.1: bracket fixed · `created_at` (was `created`) · WHERE `status = 'active'` included · `per_page` declared in `params` and read only from there.

### Read test (01 §9 — two-second test, Plugin Builder persona)

Reading the capstone top-to-bottom, a basic-PHP developer should be able to say: *"A plugin called Student Manager. Students in a table with defaults for status and timestamps. GET lists active staff-only, paginated, no balances exposed. POST creates students from validated fields only, staff-only, core nonce. There's an admin page (50 max) and a Gutenberg card that shows a student's name, an enroll function that locks rows and moves money atomically returning a Result, and one block of raw PHP for an old library."* — **that is the acceptance bar for review.**

### Traceability (01 §7: every construct traces to evidence)

| Construct | Evidence |
|-----------|----------|
| `plugin`/`header`/`import` | 02 §4.9 |
| `model` + `storage` + defaults | 02 Scenario 1, §4.7 · defaults = v0.2 (flagged new) |
| `postType` | 02 §4.7 (restored; not used by capstone) |
| `endpoint` + security blocks + method-chain queries | 02 Scenarios 2, 7 · chain = v0.2 (replaces clause lines) |
| `hook` / `filter` | 02 Scenario 3 + §4.4 reference · `get_post_type` fix = v0.2 |
| `admin_page` + escaping + `as` row vars | 02 Scenarios 5, 11 · rename + `as` = v0.2 |
| `block` (render, `namespace/name`, template) | 02 Scenario 10 (D-12) · namespace + template = v0.2 |
| `fn`/`let`/`const`/`for`/`while`/`match`/`?` | 02 Scenario 8 + B borrow (02 §7) |
| `find`/`find_or_fail`/persistence `Result` | v0.2 semantics (§3.5) — **new vs 02, feeds 2.3** |
| `Result` class / `?` expansion / decimal ops | v0.2 compilation (§3.6) — **new vs 02, feeds 2.3/3.5** |
| `transaction` + `.lock()` | 02 Scenario 6 |
| `unsafe php` (verbatim) | 02 Scenario 9, §4.1 |
| PHP built-in tier | v0.2 (§3.7) — **new vs 02** |
| `escape.html` wrappers | 02 Scenario 11 (§4.5) |

---

## 8. Deferrals (honest list, with destinations — v0.2 expanded)

| Deferred item | Destination |
|---|---|
| Type inference, generics, nullability, `==`/truthiness semantics, string interpolation, **class-vs-model guidance**, constructor/visibility | **2.3 Type System** |
| Module resolution mechanics, dependency/version management | 2.4 Module & Package System |
| Interop boundary typing, **WP object types (`WP_Post` → `Post`)**, whitelist file formats | 2.5 Native Interoperability |
| **Schema migration** (owner: project owner) | **Phase 6 — 6.4 Models & Database Abstractions** |
| **Hook priority & accepted-args** | Phase 6 — 6.2 Hooks and Filters |
| **Services and middleware** (Level 2 requirement) | Phase 6 |
| **Shortcodes** | Phase 6 |
| **Options / settings pages** | Phase 6 |
| **AJAX (admin-ajax)** | Phase 6 |
| **WP-Cron** | Phase 6 |
| **Taxonomies** | Phase 6 — 6.3 CPTs and Taxonomies |
| **Theme and mu-plugin container variants** (02 OQ-4) | Phase 6 — 6.1 Project Structure |
| EBNF grammar, token definitions | 3.1 Formal Grammar |
| Full WPX→PHP mapping tables | 3.5 Compilation Rules |
| Supported PHP/WP versions | 3.6 Compatibility Rules |
| Gutenberg `edit` half (React), TS/JS generation | Phase 8 (D-12) |
| VS Code/CLI/debugging | Phase 9 |

---

## 9. Acceptance Status (honest) + Citation Verification

| Criterion (from §0) | Status |
|---|---|
| D-3…D-13 all decided with whole-example rationale (§2) | ✅ |
| Expensive decisions locked incl. find/persistence, Result compilation, decimal operators, unsafe=raw-PHP, field refs, storage, defaults (§2.1, §3.5–3.6, §4.2) | ✅ |
| Constraint audit C1–C4 — design-level, untested claims marked (§6) | ✅ |
| Consistency laws cover every construct incl. queries, output, row vars (§5) | ✅ |
| Capstone coherent — all v0.2 fix-items verified in §7 coherence checks | ✅ |
| Traceability: every construct → 02 evidence or flagged new (§7) | ✅ |
| Deferral list with destinations (§8) | ✅ |
| Read test defined (01 §9) | ✅ (empirical run pending review/usability testing) |
| **Citation verification vs 01 v0.3 / 02 v0.4 (item 18)** | ✅ — see below |
| **Reviewed and approved by owner** | ❌ **not yet — this draft awaits the same review standard as 01/02** |
| Milestone 2.2 marked complete | ❌ not until approval |

**Citation verification results (item 18):**

| Citation in v0.1 | Check result |
|---|---|
| "01 Rule C-5" (§2.5) | ❌ **not a live rule** in 01 v0.3 — only appears in a historical table (§5) → **removed** (D-6 now argued on its own merits) |
| "01 Rule: familiarity must not lie" (§3.4) | ❌ **not present** in 01 v0.3 → **removed**; strict-`==` intent now cited as trait #3 (Predictable) with rules deferred to 2.3 |
| "02 §6.2 note" (§2.3) | ❌ §6.2 has no such note → **corrected to 02 §7** (borrow mapping) |
| 01 §1 traits · §3 C1–C4 + ranked · §4 hidden-magic · §6 Five Security Principles (S-1…S-5) · §7 process (constraint audit = step 3) · §8 three-level · §9 read test | ✅ all verified present with matching names |
| 02 §4.1 unsafe · §4.2 decimal/helpers · §4.3 CSRF/mass-assignment · §4.4 capabilities · §4.5 whitelist · §4.6 namespace · §4.7 model/postType · §4.8 deny-default/bounds · §4.9 containers | ✅ all verified |
| 02 §6.2 Axis-A mean **4.50** · §6.3 Axis-D mean **4.50** · §7 falsifier 4 · §8 D-3…D-13 · Scenarios 1,2,3,5,6,7,8,9,10,11 · Axis C naming | ✅ all verified |

---

*Next: review cycle on this document (items 1–6 first per reviewer) → 2.3 Type System (`find`/`Result`/decimal-operator decisions feed directly into it).*

*See also: [01-language-philosophy.md](01-language-philosophy.md) · [02-syntax-exploration.md](02-syntax-exploration.md) · [../../PROGRESS.md](../../PROGRESS.md)*
