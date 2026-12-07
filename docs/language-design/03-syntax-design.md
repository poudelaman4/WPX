# WPX Language Design — 2.2 Syntax Design

**Version:** 0.1 (Draft for Review)
**Phase:** 2 — Language Research & Design
**Status:** 🔨 Draft — awaiting review
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved) · `02-syntax-exploration.md` v0.4 (evidence)

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Turn the selected Natural style into a complete, consistent language design: decide **D-3…D-13** from whole examples (01 §7 process), fix the core syntax (variables, functions, classes, control flow, error handling), and fix the WordPress construct set (models, endpoints, hooks, filters, components, admin, interop). |
| **Deliverables** | This document · decision log with rationale · consistency laws · constraint audit · complete capstone example · deferral list for 2.3–3.6 |
| **Dependencies** | ✅ 01 Philosophy v0.3 (approved) · ✅ 02 Exploration v0.4 (evidence base) · partial: BLUEPRINT v0.1 (Phase 1.3/1.4 still in progress) · **produces:** input for 2.3 Type System, 2.4 Modules, 2.5 Interop, and Phase 3 Specification |
| **Acceptance criteria** | ① every decision D-3…D-13 resolved with whole-example rationale ② expensive semantic decisions locked (error model, decimal, unsafe, security defaults, field refs, storage) ③ constraint audit C1–C4 passes ④ consistency laws cover every construct ⑤ capstone example exercises every construct ⑥ honest deferral list |
| **Testing** | Read test on capstone (two-second test, Plugin Builder persona) · constraint audit (01 §7 step 3) · traceability check: every construct traces to a 02 scenario or is flagged new · review cycle (same standard as 01/02) |

---

## 1. Scope: What This Document Decides vs. Defers

**Decides now** (semantic/expensive decisions first — per the project rule: *polish of keywords is cheap, semantics are expensive*):

- D-3 … D-13 (§2), including the expensive set locked in §2.1
- Core syntax: declarations, functions, classes, control flow, error handling (§3)
- WordPress constructs: plugin container, models, endpoints, hooks/filters, admin pages, blocks, interop (§4)
- Consistency laws and naming rules (§5)

**Defers** (with destinations):

| Topic | Goes to |
|-------|---------|
| Type inference, generics, nullability rules, equality/truthiness semantics (`==` strictness), string interpolation | 2.3 Type System |
| Module resolution mechanics, dependency/version management | 2.4 Module & Package System |
| Interop boundary typing, whitelist file format details | 2.5 Native Interoperability |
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
| **Expensive (semantics)** | Error model (D-8) · decimal (D-10) · **unsafe = raw PHP passthrough** (02 §4.1, reaffirmed) · security defaults (D-11) · explicit field references (`Student.balance`) · model storage (D-9) · deny-by-default (S-5) | This document + 01 §3 constraints | **Locked** — changing any of these later breaks generated code, user programs, or security assumptions |
| **Cheap (surface)** | `fn` (D-7) · no `$` (D-6) · `snake_case` (D-3) · `key: value` (D-4) · attributes (deferred form) | This document | **Migratable** — formatter/codemod can rewrite; compiler can accept transitions |

Effort was spent on the expensive row, exactly as the project rule requires.

### 2.2 D-3 — WPX APIs use `snake_case`

**Chosen:** WPX-owned functions, methods, and file names are `snake_case`. WordPress/PHP symbols keep their real names untouched (OQ-1, 02 Axis C).

**Rationale (whole-example):** In Scenarios 3, 4, and 9 a single file contains `register_post_type`, `get_option`, `esc_html` **next to** WPX calls. If WPX APIs were camelCase (`orderBy`, `createStudent`), every file would switch conventions line-by-line — two conventions, one screen. WordPress is the host ecosystem; matching its convention means a WP developer never translates. Type names stay `PascalCase` (`Student`, `Enrollment`); module-level `const` uses `SCREAMING_SNAKE_CASE` (PHP-familiar).

### 2.3 D-4 — Declaration surface is `key: value`

**Chosen:** construct metadata as `key: value` lines; `=` reserved for assignment; no attributes on the surface for now.

**Rationale:** Axis A scored `key: value` **4.50** vs `=` **4.00** vs attributes **3.75** (02 §6.2). Whole-example: `permission: capability("edit_posts")` reads as instruction (Scenario 2/7), while `permission = ...` competes visually with assignments like `totals[k] = v` (Scenario 8), and attributes detach metadata from the construct they describe (02 §6.2 note). Attribute *form* remains a cheap-to-change surface item if PHP-8 familiarity is later prioritized (01 §3 C4 — feasibility veto only, not a driver).

### 2.4 D-5 — Container is a required `plugin { }`

**Chosen:** every WPX compilation unit is a `plugin` block with a `header { }`; multi-file projects use `import` (02 §4.9).

**Rationale:** Axis D scored the container **4.50** vs modules 3.75 vs free files 3.25 (02 §6.3). Whole-example: the StudentManager capstone (§7) gives a one-screen map — header, models, endpoints, hooks — exactly the *Structured* trait. The compile root is unambiguous (01 §3 C4: unambiguous root simplifies generation). Multi-file imports resolve the "free files are scattered" objection; if real projects prove the container cumbersome, that is falsifier 4 in 02 §7 (container becomes optional — a structural but affordable change).

### 2.5 D-6 — No `$` sigil

**Chosen:** variables are bare identifiers. `$` appears **only** inside `unsafe php` blocks.

**Rationale (whole-example):** Scenario 8 side-by-side: `totals[student.name] = student.balance` (C) vs `$totals[$student->name] = $student->balance` (A) — the sigil adds 4 tokens of noise to the busiest line of the function with no information gain (scope is lexical; 01 Rule C-5). **Benefit:** since `unsafe php` contains *verbatim PHP* (02 §4.1), `$` survives there — so `$` becomes a **visual marker of native territory**: seeing `$` means "you are in PHP now." The sigil gains meaning by scarcity.

### 2.6 D-7 — Function keyword is `fn`

**Chosen:** `fn` for all function declarations.

**Rationale (whole-example):** Scenario 6/8: `fn enroll(student_id: int, course_id: int): Result<Enrollment>` alongside `let`/`const` — one short declaration vocabulary (`let`, `const`, `fn`), one word-class, uniform rhythm. `function` would echo PHP while the surrounding body has no semicolons and no `$` — a mixed signal (01 Rule: familiarity must not lie). Reversible cheaply if the owner later prefers `function` (project rule: keyword = cheap).

### 2.7 D-8 — Error model: `Result<T>` + `?` (no WPX exceptions)

**Chosen:**
- Every fallible WPX function returns `Result<T>` = `success(value)` | `failure(code, message)`.
- `?` propagates failure upward (C's idiom); exhaustive `match` is available for branching (borrowed from B — 02 §7).
- **WPX has no `try`/`catch` and no `throw`** in its own surface.
- At the REST boundary, `failure(code, msg)` → `new WP_Error($code, $msg)` → `WP_REST_Server::error` (02 Scenario 6).
- **Boundary note:** raw PHP inside `unsafe php` may throw; a PHP exception crossing back is documented boundary behavior (S-3: warned, not pretended away).

**Rationale (whole-example):** Scenario 6 shows all three models; C's `?` (`let course = Course.find(id)?`) is the tersest propagation that stays explicit — every `?` is a visible failure path. Exceptions (A) hide failure paths in control flow the reader can't see; `match` (B) is verbose but exhaustive — hence *both* are in the language: `?` for propagation, `match` for handling. The error model was named in the project's *expensive-to-change* list — locked here.

### 2.8 D-9 — Model storage is explicit, always

**Chosen:** `storage: table` or `storage: post_meta` is **mandatory** — there is no default.

**Rationale:** Storage choice determines the database schema; changing it later migrates data — *expensive* by the project's own test. A default would be active only implicitly → **hidden magic by 01 §4's definition** (not inferable from the source line you're reading). Cost is one line, already present in every 02 example (Scenario 1). Predictability (trait #3) beats one saved line. (Q1 relationship: `storage: post_meta` requires an explicit paired `postType` — 02 §4.7.)

### 2.9 D-10 — `decimal` = string + `WPX\Decimal` (confirmed)

**Chosen:** string-backed; arithmetic via generated `WPX\Decimal`; bcmath feature-detected with **vendored pure-PHP fallback**; **small-helper rule** permits static vendored helpers (`Decimal`, `Result`) under NFR-01/NFR-04; float never used; JSON serializes as string.

**Rationale:** Full policy already argued in 02 §4.2 and accepted in review: bcmath is not guaranteed on standard WP hosting (NFR-04), a runtime engine is prohibited (NFR-01), and float is unsafe for money. Locked as expensive/semantic (§2.1).

### 2.10 D-11 — Security defaults (confirmed as language law)

**Chosen:**
1. **Deny-by-default:** endpoint without `permission` → `E-WPX201` compile error; `permission: public` is the explicit opt-in (S-5).
2. **CSRF per context:** REST → `csrf: rest_cookie_core()` (core verifies `X-WP-Nonce`; App Password clients never broken by a redundant check); admin forms → nonce field + `wp_verify_nonce`; ajax → `check_ajax_referer` (02 §4.3 table).
3. **Mass assignment:** `create`/`update` accept only `validate`-listed fields via `validated()`; raw `input()` to the model layer = `E-WPX212`; money/privileged fields not client-writable by default (02 §4.3).
4. **Bounded lists:** list endpoints require `paginate`; private fields require explicit `select` (02 §4.8).

**Rationale:** This is constraint **C1** (01 §3) — non-negotiable. The four security operations stay visibly separate (S-2). Cross-checked: all enforced in 02 §4.

### 2.11 D-12 — First release targets PHP only

**Chosen:** v0.1 compiler generates **PHP only**. TypeScript/JS/React/Gutenberg-`edit` output ships in Phase 8.

**Rationale:** BLUEPRINT §7 already recommended this — it halves generator work before the proof of concept (Phase 5 milestone: "compile into working native PHP"). Consequences, accepted: the capstone's block `render` compiles to PHP and works today (02 Scenario 10); the `edit` half is deferred (01 §5 list); WPIR is still designed multi-target (01 architecture) so Phase 8 doesn't require redesign. *This is D-03 from the original pending list — now closed.*

### 2.12 D-13 — Capabilities and the WP symbol whitelist (confirmed)

**Chosen:**
1. **Capability resolution:** core capability list (curated by WPX, versioned per supported WP release) + capabilities declared in this plugin → found in neither = **`E-WPX210` warning** (not error — plugins add arbitrary caps at runtime); `strict_capabilities = true` escalates (02 §4.4).
2. **Whitelist:** `wp-core-symbols.txt` in the compiler repo, maintained by the WPX project from the WordPress core reference, updated per WP release, changed via reviewed PRs; unknown symbols → `E-WPX211` warning + `unsafe php` or project allowlist in `wpx.toml` (02 §4.5).

**Rationale:** Corrects the two false claims flagged in review (`read` is core; no WP registry exists). Warnings-not-errors matches S-3 (never claim to prove what runtime grants can change).

---

## 3. Core Language Syntax (Natural base)

> Types shown (`string`, `int`, `decimal`, `bool`, `datetime`, `email`, `list<T>`, `map<K,V>`, `T?`, `Result<T>`) are **provisional** — formally specified with inference/nullability rules in milestone 2.3.

### 3.1 Declarations and variables

```rust
let count = 0                          // mutable, inferred
let name: string = "Aman"              // mutable, annotated
const MAX_PAGE = 100                   // immutable, SCREAMING_SNAKE (module-level)
const min_students: int = 0
```

- **No `$`.** Assignment is `count = count + 1` (`let` declares; `=` assigns; redeclaring with `let` in the same scope is an error).
- Braces for blocks; **no semicolons**; one statement per line.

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

### 3.4 Control flow

```rust
if status == "active" {                // condition: bool (strict truthiness → 2.3)
    …
} else if status == "pending" {
    …
} else {
    …
}

for student in students {              // iterate lists/maps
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

- `==` in WPX will be **strict** equality — a *named difference* from PHP `==` (01 Rule: familiarity must not lie → documented deviation; exact typing rules in 2.3).

### 3.5 Error handling

```rust
fn enrollment_fee(course_id: int): Result<decimal> {
    let course = Course.find(course_id)?      // '?' → propagate failure
    return success(course.fee)
}

fn describe(student_id: int): string {
    let student = Student.find(student_id)
    return match student {                    // exhaustive handling when needed
        success(s) => s.name,
        failure(e) => "Error: " + e.message,
    }
}
```

- `Result<T>` only; `success`/`failure`; `?` propagates; `match` handles; **no `throw`/`try` in WPX** (D-8).
- REST boundary maps `failure` → `WP_Error`; admin/ajax contexts map to their error surfaces (02 §6 scenario 6 note).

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
    }

    import models.student
    import endpoints.students
}
```

- Required container (D-5). `slug` + `api: version` generate the REST namespace `student-manager/v1` (02 §4.6). Header fields become the WordPress plugin header comment (name, version, Requires PHP, Requires at least).
- Multi-file: `import { Student } from "../models/student.wpx"` (02 §4.9).

### 4.2 Models

```rust
model Student {
    storage: table                      // MANDATORY — table | post_meta (D-9)
    table: "students"

    id: int { primary }
    name: string { validate: required.length(2, 100) }
    email: email { validate: required }
    balance: decimal(10, 2)             // money: string-backed (D-10)
    status: string                      // "active" | "inactive"
    created_at: datetime
}
```

- `storage: post_meta` requires an explicit paired `postType` (02 §4.7) — never implicit.
- Field validation lives on the field; endpoint `validate` blocks define *client-writable* sets (D-11).
- All field references explicit: `Student.balance`, never bare `balance` in queries/clauses.

### 4.3 Endpoints

```rust
endpoint GET "/students" {
    permission: capability("edit_posts")       // deny-by-default (S-5)
    paginate: default 20, max 50
    params: { page: int = 1 }

    select: Student.id, Student.name, Student.email
    order: Student.created_at Order.desc
    where: Student.status == "active"

    return Student.page(page)
}

endpoint POST "/students" {
    permission: capability("edit_posts")       // (1) authorization → 403
    csrf: rest_cookie_core()                    // (4) CSRF policy per context (D-11)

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

- Namespace from container; paths appended (02 §4.6).
- Missing `permission` = `E-WPX201`. `balance` absent from `validate` ⇒ not client-writable (D-11).

### 4.4 Hooks and filters

```rust
hook init {                                     // action: no return
    register_post_type("student") {
        label: "Students"
        public: false
        show_ui: true
        supports: ["title", "editor"]
        show_in_rest: true
        rest_base: "students"
    }
}

hook save_post(post_id: int, post: Post) {      // action with WP callback params
    if post_type(post_id) == "student" {
        Student.refresh(post_id)
    }
}

filter the_title(title: string, post_id: int): string {   // filter: must return
    if post_type(post_id) != "student" {
        return title
    }
    return title + " (Student)"
}
```

- **`hook`** = WordPress action (`add_action`), may have typed WP callback params, no return required.
- **`filter`** = WordPress filter (`add_filter`), typed params **and** typed return — a `filter` without a `return` on every path is a compile error.
- WP symbols keep real names (`register_post_type`, `add_action` under the hood).

### 4.5 Admin pages

```rust
adminPage "students" {
    title: "Students"
    permission: capability("edit_posts")
    menu { label: "Students", position: 20, icon: "dashicons-groups" }

    content {
        table of Student.all()
        select: Student.id, Student.name, Student.email
        columns {
            td { student.name }                 // HTML context → auto-escaped (S-1)
            td { link(student.profile_url) }    // URL context → escaped
            td { raw(student.bio_html) }        // visible opt-out → warning
        }
    }
}
```

### 4.6 Blocks (Gutenberg) — render half only (D-12)

```rust
block "student-card" {
    title: "Student Card"
    category: "widgets"

    attributes {
        studentId: number = 0
    }

    render(attributes) {                        // → PHP (first release, D-12)
        let student = Student.find(attributes.studentId)
        if student == null {
            return ""
        }
        return "<div class='student-card'>" + escape.html(student.name) + "</div>"
    }

    // edit(attributes) { … } → React output, Phase 8 (deferred per D-12)
}
```

### 4.7 Native interoperability (Level 3)

```rust
fn blog_tagline(): string {
    return get_option("blogdescription")        // whitelisted WP symbol (D-13) — no unsafe
}

fn legacy_bonus(amount: decimal): decimal {
    unsafe php {                                // RAW PHP, verbatim (02 §4.1)
        // WPX-WARNING: unverified native code (bonus.wpx:8:5)
        $legacy = new LegacyCalculator();
        return $legacy->compute($amount);       // WPX local 'amount' → PHP $amount
    }
}
```

- Whitelist rules and `E-WPX211` per D-13; `$` marks native territory (D-6).

---

## 5. Consistency Laws and Naming Rules

**One pattern per category** (01 Structured trait):

| Category | Pattern | Example |
|----------|---------|---------|
| Declarations | short keyword + name | `let` `const` `fn` `model` `endpoint` `hook` `filter` `adminPage` `block` `plugin` `class` |
| Construct metadata | `key: value` | `permission: capability("edit_posts")` |
| Blocks/statements | braces, no semicolons | `{ … }` |
| Field references | **always explicit** | `Student.balance`, `Order.desc` |
| Access | single `.` for instance **and** static | `student.name`, `Student.create` |
| Errors | `Result<T>` + `?` / `match` | `Course.find(id)?` |
| Security surfaces | four visible constructs, never implied | `permission` `csrf` `validate` `sanitize` |
| Unsafe boundary | `unsafe php { verbatim PHP }` | `$legacy = …` |

**Naming rules:**

| Element | Convention | Example |
|---------|-----------|---------|
| WPX functions/methods | `snake_case` | `list_students`, `order_by` |
| Types | `PascalCase` | `Student`, `Enrollment` |
| Variables/fields | `snake_case` | `student_id`, `created_at` |
| Module-level constants | `SCREAMING_SNAKE_CASE` | `MAX_PAGE` |
| Files | `snake_case` | `student.wpx` |
| WP/PHP symbols | **untouched, always** | `register_post_type`, `esc_html`, `WP_Error` |
| WPX escape wrappers | WPX API → `snake_case`, compile to WP functions | `escape.html` → `esc_html()` |

---

## 6. Constraint Audit (01 §7 step 3 — design checked before adoption)

| Constraint | How this design satisfies it | Verdict |
|------------|------------------------------|---------|
| **C1 Safety** | Deny-by-default `E-WPX201` · four separate security constructs · explicit `unsafe` with warnings · bounded lists · private fields by default · money not client-writable · auto-escape with visible `raw()` | ✅ |
| **C2 Performance** | All constructs compile 1:1 to direct PHP (`register_rest_route`, prepared model CRUD, `add_action`); no construct requires a runtime pass; `WPX\Decimal` static-only | ✅ |
| **C3 Power (never trapped)** | `unsafe php` = verbatim PHP anywhere · whitelisted WP symbols direct · Composer classes · Level 3 demonstrated in capstone §7 | ✅ |
| **C4 Feasibility (veto)** | Every construct has a straightforward PHP generation path; the trickiest — context-escaping table and capability warnings — are compiler-side, not runtime-side; no construct rejected | ✅ |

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
    }

    import models.student

    // ---- Level 1: data ------------------------------------------------
    model Student {
        storage: table
        table: "students"

        id: int { primary }
        name: string { validate: required.length(2, 100) }
        email: email { validate: required }
        balance: decimal(10, 2)
        status: string
        created_at: datetime
    }

    // ---- Level 1: API -------------------------------------------------
    endpoint GET "/students" {
        permission: capability("edit_posts")
        paginate: default 20, max 50
        params: { page: int = 1 }

        select: Student.id, Student.name, Student.email
        order: Student.created_at Order.desc
        where: Student.status == "active"

        return Student.page(page)
    }

    endpoint POST "/students" {
        permission: capability("edit_posts")
        csrf: rest_cookie_core()

        validate {
            name: required string(2, 100)
            email: required email
        }
        sanitize {
            name: trim.strip_tags
            email: lower.trim
        }

        return success(Student.create(validated()))
    }

    // ---- Level 2: WordPress wiring ------------------------------------
    hook init {
        register_post_type("student") {
            label: "Students"
            public: false
            show_ui: true
            supports: ["title", "editor"]
            show_in_rest: true
            rest_base: "students"
        }
    }

    filter the_title(title: string, post_id: int): string {
        if post_type(post_id) != "student" {
            return title
        }
        return title + " (Student)"
    }

    adminPage "students" {
        title: "Students"
        permission: capability("edit_posts")
        menu { label: "Students", position: 20, icon: "dashicons-groups" }

        content {
            table of Student.all()
            select: Student.id, Student.name, Student.email
            columns {
                td { student.name }
                td { link(student.profile_url) }
            }
        }
    }

    block "student-card" {
        title: "Student Card"
        category: "widgets"
        attributes { studentId: number = 0 }

        render(attributes) {
            let student = Student.find(attributes.studentId)
            if student == null { return "" }
            return "<div class='student-card'>" + escape.html(student.name) + "</div>"
        }
    }

    // ---- Level 3: business logic + native interop ---------------------
    fn enroll(student_id: int, course_id: int): Result<Enrollment> {
        transaction {
            let student = Student.lock(student_id)
            let course = Course.lock(course_id)

            if student.balance < course.fee {
                return failure("insufficient_balance", "Insufficient balance.")
            }
            if course.is_full() {
                return failure("course_full", "Course is full.")
            }

            student.balance = bcsub(student.balance, course.fee, 2)
            student.save()

            Enrollment.create(student: student.id, course: course.id)
        }

        return success(Enrollment.of(student_id, course_id))
    }

    fn legacy_bonus(amount: decimal): decimal {
        unsafe php {
            $legacy = new LegacyCalculator();
            return $legacy->compute($amount);
        }
    }
}
```

### What the generated PHP looks like (S-4 auditable — sketch for `GET /students`)

```php
// Generated from endpoints/students.wpx:14 — do not edit; changes overwritten by `wpx build`
add_action('rest_api_init', function () {
    register_rest_route('student-manager/v1', '/students', [
        'methods'             => 'GET',
        'permission_callback' => function () {
            return current_user_can('edit_posts');        // authorization
        ],
        'callback'            => function ($request) {
            $page     = max(1, (int) ($request['page'] ?? 1));
            $per_page = min(50, max(1, (int) ($request['per_page'] ?? 20)));
            // model layer: prepared SELECT … ORDER BY created DESC LIMIT/OFFSET
            $rows = StudentModel::page($page, $per_page, ['id', 'name', 'email']);
            return rest_ensure_response([
                'items' => $rows, 'page' => $page, 'per_page' => $per_page,
            ]);
        },
    ]);
});
```

### Read test (01 §9 — two-second test, Plugin Builder persona)

Reading the capstone top-to-bottom, a basic-PHP developer should be able to say: *"A plugin called Student Manager. Students in a table. GET lists active students, staff-only, paginated, no balances exposed. POST creates students with validation, staff-only. It registers a student post type, tweaks titles, has an admin page, a Gutenberg card, an enroll function that takes money atomically, and one block of raw PHP for an old library."* — **that is the acceptance bar for review.**

### Traceability (01 §7: every construct traces to evidence)

| Construct | Evidence |
|-----------|----------|
| `plugin`/`header`/`import` | 02 §4.9 |
| `model` + `storage` | 02 Scenario 1, §4.7 |
| `endpoint` + security blocks | 02 Scenarios 2, 7 |
| `hook` / `filter` | 02 Scenario 3 + §4.4 (new: typed `filter` return — flagged) |
| `adminPage` + escaping | 02 Scenarios 5, 11 |
| `block` (render) | 02 Scenario 10 (D-12) |
| `fn`/`let`/`const`/`for`/`match`/`?` | 02 Scenario 8 |
| `transaction` + `.lock()` | 02 Scenario 6 |
| `unsafe php` (verbatim) | 02 Scenario 9, §4.1 |
| `escape.html` wrappers | 02 Scenario 11 (§4.5) |
| *New vs. 02:* `class`, `filter` typing, `while`, `match` expression details | flagged for 2.3 review — not yet in exploration |

---

## 8. Deferrals (honest list)

Type inference · generics · nullability & equality semantics (`==` strictness) · string interpolation · constructor/visibility syntax · module resolution mechanics · interop boundary typing · EBNF grammar · full WPX→PHP mapping tables · version support matrix · Gutenberg `edit` half (Phase 8) · TS/JS generation (Phase 8, D-12) · VS Code/CLI (Phase 9).

---

## 9. Acceptance Status (honest)

| Criterion (from §0) | Status |
|---|---|
| D-3…D-13 all decided with whole-example rationale (§2) | ✅ |
| Expensive decisions locked incl. unsafe=raw-PHP, field refs, storage (§2.1) | ✅ |
| Constraint audit C1–C4 passes (§6) | ✅ |
| Consistency laws cover every construct (§5) | ✅ |
| Capstone exercises every construct + generated-PHP sketch (§7) | ✅ |
| Traceability: every construct → 02 evidence, new items flagged (§7) | ✅ |
| Read test defined (01 §9) | ✅ (empirical run pending review/usability testing) |
| Deferral list for 2.3–3.6 (§8) | ✅ |
| **Reviewed and approved by owner** | ❌ **not yet — this draft awaits the same review standard as 01/02** |
| Milestone 2.2 marked complete | ❌ not until approval |

---

*Next: review cycle on this document → 2.3 Type System (nullability, inference, `==` semantics, generics).*

*See also: [01-language-philosophy.md](01-language-philosophy.md) · [02-syntax-exploration.md](02-syntax-exploration.md) · [../../PROGRESS.md](../../PROGRESS.md)*
