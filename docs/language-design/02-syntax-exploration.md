# WPX Language Design — 2.2 Syntax Exploration

**Version:** 0.6
**Phase:** 2 — Language Research & Design (exploration artifact supporting milestone 2.2)
**Status:** ✅ **Base style selected: Style C (Natural)** — owner decision D-2 · **D-1 approved (01 v0.3)** — milestone 2.2 unblocked
**Gating note:** Resolved — `01-language-philosophy.md` v0.3 approved; 2.2 (Syntax Design) may begin on the Style C base.

> **What changed in v0.6 (append-only corrections from 2.5 review — no new evidence):** Scenario 9's three `get_option("blogdescription")` returns now use `?? ""` (core returns `mixed`; the verified entry is `string?`); §4.1's diagnostics row adds **E-WPX256** (return in `transaction`/`template`) and **E-WPX257** (output position), plus a **strict-types** row (`declare(strict_types=1)` is inherited by `unsafe php`).

> **What changed in v0.5 (append-only corrections from later milestones — no new evidence):** import spelling normalized in §4.9 (2.4); §4.1's "verbatim" rule now names its one narrow exception — installed-Composer class prefixes are rewritten (2.5 D-51) — and requires **absolute class names** inside `unsafe php` (E-WPX255), with Scenario 9's `LegacyCalculator` fixed to `\LegacyCalculator`; whitelist files renamed `.txt` → `.toml` (format was always deferred to 2.5); `[allowlist]` → `[allowlists]` (root-only, 2.4 D-45); §4.1's diagnostics row adds E-WPX253.

> **What changed in v0.4:** Style C renamed **"Natural"** (terminology fix per 01 v0.3 — "hybrid" reserved for the declarative+imperative model) · criteria sources synced to 01 v0.3 §3 (constraints C1–C4 + ranked tradeoffs) · **§6.4 per-scenario scoring added** (each example scored per trait, closing the bias check) · status/gating updated for D-1 approval.
>
> **What changed from v0.2:** bare identifiers removed from Style C (explicit `Student.id` everywhere; §9 box re-checked honestly) · `unsafe php { }` semantics defined once (raw PHP passthrough) and applied identically in all three styles · Scenario 6 made genuinely atomic (fetch + row lock inside the transaction; stale-read claim corrected; Style A return type fixed; InnoDB noted) · `decimal` policy replaces the bcmath assumption (vendored pure-PHP fallback + small-helper rule for NFR-01/NFR-04) · CSRF rewritten per context (REST cookie / REST App Passwords / admin forms / AJAX) + mass-assignment rule · capability claims corrected (`read` is core; no registry; compile-time rule defined) · Axis A (declaration surface) and Axis D (container) scored separately in §6, with §7 borrows mapped to axis evidence · small fixes (model fields, `page`, `show_in_rest`, `blogdescription`, Style A Gutenberg/admin syntax, `escape.html` wrapper note, whitelist maintainer) · Safety scored equally across styles with a style-independence note · overlap/soft-lead note added · every §9 box re-checked.

---

## 0. How to Read This Document

1. **§1** defines the three styles fairly — each is the best version of itself.
2. **§2** defines the four independent axes of difference.
3. **§3** shows 11 complete scenarios per style (the evidence).
4. **§4** carries the technical notes (semantics, security rules, correctness items).
5. **§5** defines the scoring method — criteria, weights, scale, justification rule — *before* any score appears.
6. **§6** presents the weighted scores: bundled totals **plus separate Axis A and Axis D scores**.
7. **§7–§9** finish with: recommendation (with falsifying evidence and axis mapping) and owner decisions.

---

## 1. The Three Styles (fairness statement)

| Style | Inspiration | Character | Its strongest argument |
|-------|-------------|-----------|------------------------|
| **A — PHP-Inspired** | PHP 8, classic WordPress | Semicolons, `$variables`, `->`/`::`, `function`, **attributes** (`#[...]`) for declarations, exceptions for errors, free-form files | A WordPress developer recognizes it instantly; zero translation in their head |
| **B — Modern Language** | TypeScript, Rust, Go | No sigils, `fn`, `const`/`let`, **`key = value`** declarations, explicit `module` files, `Result` + exhaustive `match` | Most regular and most type-forward; easiest to specify and compile |
| **C — Natural** | The review's Reader-First direction | `fn`, `let`, **`key: value`** declarations, **required `plugin { }` container**, instruction-like blocks, `Result` + `?` | Code reads like instructions describing the WordPress application |

**Fairness rules applied:**

- Every style uses the **same four security constructs** in the POST scenario (authorization · CSRF policy · validation ≠ sanitization), differing only in surface form.
- Every style uses the **same model layer** for database work (no style gets to look better by cheating with raw SQL).
- Every style keeps **WordPress/PHP symbol names untouched** (OQ-1).
- Every style references **fields explicitly** (`Student.id`) — no style relies on bare identifiers (v0.3).
- Every style gets its **best plausible idioms** — Style A is not a strawman.

---

## 2. The Four Independent Axes

### Axis A — Declaration surface (how construct metadata is written)

| Style | Form | Example |
|-------|------|---------|
| **A** | **Attributes / annotations** (PHP 8 style) — *required candidate per 01 §7* | `#[Endpoint("GET", "/students")]` · `#[Permission("edit_posts")]` |
| **B** | **`key = value`** assignment lines | `permission = capability("edit_posts")` |
| **C** | **`key: value`** instruction lines | `permission: capability("edit_posts")` |

### Axis B — Expression / body syntax (how logic is written)

| Feature | A — PHP-Inspired | B — Modern | C — Natural |
|---|---|---|---|
| Statement terminator | `;` | none | none |
| Variables | `$student` | `student` | `student` |
| Instance access | `->` | `.` | `.` |
| Static access | `::` | `.` | `.` |
| Function keyword | `function` | `fn` | `fn` |
| Immutability | (PHP `const` for class consts only) | `const` / `let` explicit | `const` / `let` explicit |
| Iteration | `foreach ($x as $y)` | `for y in x` | `for y in x` |
| Map literal | `["k" => v]` | `{ k: v }` | `{ k: v }` |
| Null handling | `?T` + `=== null` + `??` | `T?` + `== null` + `??` + `if let` | `T?` + `== null` + `??` + `?.` |
| Errors | **exceptions** (`try`/`catch` → `WP_Error`) | **`Result<T>` + exhaustive `match`** | **`Result<T>` + `?` propagation** |
| Unsafe boundary | `unsafe php { … }` — **raw PHP** (§4.1) | same | same |

> **Honest note:** B and C converge on Axis B (the review's point that function bodies barely differ). Their real separation is Axis A and Axis D.

### Axis C — Naming convention

**Rule (OQ-1 resolved — no automatic renaming, all styles):**

1. **WordPress/PHP symbols keep their real names, always.** `register_post_type`, `esc_html`, `current_user_can`, `WP_Error` — the compiler never camelCases or snake_cases them.
2. **WPX's own APIs use exactly one convention per style** — and the style states which:

| Style | WPX-owned APIs | WP/PHP symbols |
|-------|----------------|----------------|
| **A** | `snake_case` — `list_students()`, `order_by()` | unchanged: `register_post_type` |
| **B** | `camelCase` — `listStudents()`, `orderBy()` | unchanged: `register_post_type` |
| **C** | `snake_case` — `list_students()`, `order_by()` | unchanged: `register_post_type` |

> **Consequence:** `registerPostType(...)` appears **nowhere** in this document. `escape.html(...)` (B/C) is a **WPX-owned wrapper** that compiles to `esc_html()` — a wrapper, not a renamed WP symbol (see §3, Scenario 11). The owner still decides which convention WPX APIs adopt long-term (§9, decision D-3).

### Axis D — Container / module structure

| Style | Structure | Entry |
|-------|-----------|-------|
| **A** | Free files (WordPress convention) + explicit `pluginHeader` in the entry file | `plugin.wpx` with `pluginHeader { }` + `include` |
| **B** | Explicit `module` / `export` units | `plugin = { … }` metadata map + `module` statements |
| **C** | **Required `plugin { }` container** holding all top-level declarations | `plugin StudentManager { header { … } … }` |

Full examples in §4.9.

---

## 3. The Eleven Scenarios

> **Capabilities used below:** `edit_posts` for staff-facing student data, `manage_options` for destructive settings. `read` **is** a real WordPress core capability — but every logged-in user holds it, making it too weak for student data, so it appears nowhere as a protection. Capability resolution rules are in §4.4.

### Scenario 1 — Creating a Model

#### Style A — PHP-Inspired

```php
#[Model(table: "students", storage: "table")]
model Student {
    #[Primary]
    public int $id;

    #[Validate(required: true, min: 2, max: 100)]
    public string $name;

    #[Validate(required: true, email: true)]
    public string $email;

    #[Decimal(precision: 10, scale: 2)]   // string-backed, WPX\Decimal — never float
    public string $balance;

    public string $status;                // "active" | "inactive"
    public datetime $created_at;
}
```

#### Style B — Modern

```rust
model Student {
    storage = table
    table = "students"

    id: int @primary
    name: string @validate(required, length(2, 100))
    email: email @validate(required)
    balance: decimal(10, 2)               // money: string in PHP, WPX\Decimal out (§4.2)
    status: string                        // "active" | "inactive"
    created_at: datetime
}
```

#### Style C — Natural

```rust
model Student {
    storage: table
    table: "students"

    id: int { primary }
    name: string { validate: required.length(2, 100) }
    email: email { validate: required }
    balance: decimal(10, 2)               // money: string in PHP, WPX\Decimal out (§4.2)
    status: string                        // "active" | "inactive"
    created_at: datetime
}
```

---

### Scenario 2 — GET List Endpoint (pagination · private fields · permission)

> **Security properties (all styles):** deny-by-default permission (§4.8) · pagination mandatory on list endpoints · `balance` is **never** in the public response shape · all field references explicit.

#### Style A

```php
#[Endpoint("GET", "/students")]
#[Permission("edit_posts")]              // authorization: staff only
#[Paginate(default: 20, max: 50)]
function list_students(Page $page): StudentPage {
    $rows = Student::where(Student::status, "active")
        ->orderBy(Student::created_at, Order::desc)
        ->paginate($page, select: [Student::id, Student::name]);

    // balance deliberately absent — public shape is id + name only
    return StudentPage::of($rows);
}
```

#### Style B

```rust
endpoint GET "/students" {
    permission = capability("edit_posts")
    paginate = { default: 20, max: 50 }
    params = { page: int = 1 }                        // 'page' defined here

    select = [Student.id, Student.name]               // balance excluded by design
    order  = Student.created_at Order.desc
    where  = Student.status == "active"

    return Student.page(page)
}
```

#### Style C

```rust
endpoint GET "/students" {
    permission: capability("edit_posts")

    paginate: default 20, max 50
    params: { page: int = 1 }                         // 'page' defined here

    select: Student.id, Student.name                  // balance is private — never serialized
    order: Student.created_at Order.desc
    where: Student.status == "active"

    return Student.page(page)
}
```

**Deny-by-default, shown (applies to every style):**

```
endpoint GET "/students" {
    return Student.all()
}
```
```
error[E-WPX201]: endpoint has no 'permission' — endpoints are deny-by-default
  --> students.wpx:1:1
   |
 1 | endpoint GET "/students" {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^ add: permission: capability("edit_posts")
   |                              or mark explicitly: permission: public
   = note: public endpoints must opt in; WPX will not guess intent
```

---

### Scenario 3 — Registering a WordPress Hook

> OQ-1 applied: the WP symbol is `register_post_type` in **all** styles. `show_in_rest: true` is required for any `rest_base` to produce REST routes.

#### Style A

```php
hook init {
    register_post_type("student", [
        "label"         => "Students",
        "public"        => false,
        "show_ui"       => true,
        "supports"      => ["title", "editor"],
        "show_in_rest"  => true,
        "rest_base"     => "students",
    ]);
}
```

#### Style B

```rust
hook init {
    register_post_type("student", {
        label: "Students",
        public: false,
        show_ui: true,
        supports: ["title", "editor"],
        show_in_rest: true,
        rest_base: "students",
    })
}
```

#### Style C

```rust
hook init {
    register_post_type("student") {
        label: "Students"
        public: false
        show_ui: true
        supports: ["title", "editor"]     // WP argument values — strings, not field refs
        show_in_rest: true
        rest_base: "students"
    }
}
```

> Style C passes WP arguments as an **instruction block** (its natural idiom); A and B pass an array/map literal. Keys like `label` are WP argument names (literal keys), not field references.

---

### Scenario 4 — Database Operations (model layer only; raw SQL only inside `unsafe`)

#### Style A

```php
function top_students(decimal $min, int $limit): list<Student> {
    return Student::where(Student::balance, ">", $min)
        ->orderBy(Student::balance, Order::desc)
        ->limit($limit)
        ->get();
}

function rename_student(Student $student, string $name): void {
    $student->name = $name;
    $student->save();                          // model layer handles the UPDATE
}

// Level 3: raw SQL — unsafe block contains RAW PHP (§4.1), real table name with prefix, prepared
unsafe php {
    $table  = $GLOBALS["wpdb"]->prefix . "students";
    $result = $GLOBALS["wpdb"]->prepare(
        "SELECT id FROM {$table} WHERE balance > %s",
        $min                                   // WPX local $min bound into scope
    );
    $rows = $GLOBALS["wpdb"]->get_results($result);
}
```

#### Style B

```rust
fn top_students(min: decimal, limit: int): list<Student> {
    return Student.where(Student.balance > min)
        .order_by(Student.balance, Order.desc)
        .limit(limit)
        .get()
}

fn rename_student(student: Student, name: string): void {
    student.name = name
    student.save()
}

unsafe php {                                   // RAW PHP — passed through verbatim (§4.1)
    $table = $wpdb->prefix . "students";
    $rows  = $wpdb->get_results(
        $wpdb->prepare("SELECT id FROM {$table} WHERE balance > %s", $min)
    );                                          // WPX local 'min' bound as PHP $min
}
```

#### Style C

```rust
fn top_students(min: decimal, limit: int): list<Student> {
    return Student.where(Student.balance > min)
        .order_by(Student.balance, Order.desc)
        .limit(limit)
        .get()
}

fn rename_student(student: Student, name: string) {
    student.name = name
    student.save()                      // model layer — one UPDATE, prepared
}

unsafe php {                             // RAW PHP — passed through verbatim (§4.1)
    $table = $wpdb->prefix . "students";
    $rows  = $wpdb->get_results(
        $wpdb->prepare("SELECT id FROM {$table} WHERE balance > %s", $min)
    );                                    // WPX local 'min' bound as PHP $min
}
```

> **Rule:** normal code uses the model layer. `$wpdb` exists **only** inside `unsafe php`, always with `$wpdb->prefix`, always prepared. The fluent `where/order_by` chain above is the **model API**, never presented as `wpdb`.

---

### Scenario 5 — Custom Admin Page (structure)

#### Style A

```php
#[AdminPage(slug: "students", title: "Students")]
#[Permission("edit_posts")]
#[Menu(label: "Students", position: 20, icon: "dashicons-groups")]
function students_content(): void {
    content {
        table(Student::all(), select: [Student::id, Student::name, Student::email])
            ->column(Student::name)
            ->column(Student::email);
    }
}
```

#### Style B

```rust
adminPage "students" {
    title     = "Students"
    permission = capability("edit_posts")
    menu      = { label: "Students", position: 20, icon: "dashicons-groups" }

    content {
        table(Student.all(), select = [Student.id, Student.name, Student.email])
            .column(Student.name)
            .column(Student.email)
    }
}
```

#### Style C

```rust
adminPage "students" {
    title: "Students"
    permission: capability("edit_posts")

    menu {
        label: "Students"
        position: 20
        icon: "dashicons-groups"
    }

    content {
        table of Student.all()
        select: Student.id, Student.name, Student.email   // balance never shown in admin list either
        columns: Student.name, Student.email
    }
}
```

---

### Scenario 6 — Complex Business Logic (atomic · Result type · explicit fields)

> **Defined type:** `Result<T>` is the **one** generic result type — `success(value)` or `failure(code, message)`. (`EnrollmentResult` from v0.1 was a naming mistake; there is no second type.) At the REST boundary, `failure(code, msg)` compiles to `new WP_Error($code, $msg)` → `WP_REST_Server::error`. Style A uses exceptions internally; `catch` converts to the same `WP_Error`.
>
> **Correction (v0.3):** v0.2 loaded the student and course **before** the transaction and claimed the model layer's read covered locking — that was wrong; it is a **stale read**. v0.3 fetches both records **inside** the transaction with an explicit row lock.
>
> **InnoDB required:** transactions need the InnoDB engine (MySQL default since 5.5). The model layer warns at build time if a model table is detected as MyISAM.

#### Style A

```php
function enroll(int $student_id, int $course_id): Result<Enrollment> {
    try {
        transaction {                                // START TRANSACTION (InnoDB)
            $student = Student::lock($student_id);   // SELECT ... FOR UPDATE — inside the txn
            $course  = Course::lock($course_id);

            if ($student->balance < $course->fee) {
                throw new Fail("insufficient_balance", "Insufficient balance.");
            }
            if ($course->is_full()) {
                throw new Fail("course_full", "Course is full.");
            }

            $student->balance = bcsub($student->balance, $course->fee, 2); // via WPX\Decimal (§4.2)
            $student->save();

            Enrollment::create([
                "student" => $student->id,
                "course"  => $course->id,
            ]);
        }                                            // COMMIT; any throw → ROLLBACK
    } catch (Fail $e) {
        return Result::failure($e->code, $e->message);   // → WP_Error at the boundary
    }

    return Result::success(Enrollment::of($student_id, $course_id));
}
```

#### Style B

```rust
fn enroll(student_id: int, course_id: int): Result<Enrollment> {
    transaction {
        const student = Student.lock(student_id)    // SELECT ... FOR UPDATE — inside txn
        const course  = Course.lock(course_id)

        if student.balance < course.fee {
            return failure("insufficient_balance", "Insufficient balance.")
        }
        if course.is_full() {
            return failure("course_full", "Course is full.")
        }

        student.balance = bcsub(student.balance, course.fee, 2)  // via WPX\Decimal (§4.2)
        student.save()

        Enrollment.create({ student: student.id, course: course.id })
    }                                       // COMMIT; early return/failure → ROLLBACK

    return success(Enrollment.of(student_id, course_id))
}
```

#### Style C

```rust
fn enroll(student_id: int, course_id: int): Result<Enrollment> {
    transaction {
        let student = Student.lock(student_id)      // SELECT ... FOR UPDATE — inside txn
        let course  = Course.lock(course_id)

        if student.balance < course.fee {
            return failure("insufficient_balance", "Insufficient balance.")
        }
        if course.is_full() {
            return failure("course_full", "Course is full.")
        }

        student.balance = bcsub(student.balance, course.fee, 2)  // via WPX\Decimal (§4.2)
        student.save()

        Enrollment.create(student: student.id, course: course.id)
    }                                       // COMMIT; early return/failure → ROLLBACK

    return success(Enrollment.of(student_id, course_id))
}
```

**Compilation of `transaction` (all styles):**

```php
$wpdb->query("START TRANSACTION");
try { /* body: Student::lock() emits SELECT ... FOR UPDATE */ $wpdb->query("COMMIT"); }
catch (…) { $wpdb->query("ROLLBACK"); throw/return failure; }
```

> Enrollment is **atomic**: the balance check uses a **locked, fresh read** (`Student.lock(id)` inside the transaction), and the deduction + enrollment row commit or roll back together. InnoDB required (above).

---

### Scenario 7 — POST Endpoint: the four security operations, visibly separate (S-2)

> The four constructs are **distinct with distinct failure modes**:
> **authorization** → 403 · **CSRF policy** → context-specific (§4.3; REST adds *no* redundant nonce) · **validation** → 400 rejected input · **sanitization** → cleaned values, never a substitute for validation.
>
> **Mass assignment (§4.3):** `create`/`update` accept **only fields listed in `validate`**. `balance` is absent below — money fields are not client-writable by default.

#### Style A

```php
#[Endpoint("POST", "/students")]
#[Permission("edit_posts")]                  // (1) AUTHORIZATION — who may call
#[Csrf("rest_cookie_core")]                  // (4) CSRF — context policy, see §4.3
function create_student(): Result {
    validate {                               // (2) VALIDATION → 400 — and defines the writable set
        name:    required(string(min: 2, max: 100));
        email:   required(email());
        // balance intentionally absent — money fields are not client-writable (§4.3)
    }
    sanitize {                               // (3) SANITIZATION — cleans values only
        name:  trim(strip_tags());
        email: lower(trim());
    }

    $student = Student::create(validated()); // only validated fields pass through
    return Result::success($student);
}
```

#### Style B

```rust
endpoint POST "/students" {
    permission = capability("edit_posts")    // (1) AUTHORIZATION → 403
    csrf = rest_cookie_core()                // (4) CSRF policy — no redundant nonce on REST (§4.3)

    validate {                               // (2) VALIDATION → 400 — defines the writable set
        name:    required(string(2..100))
        email:   required(email)
        // balance absent — money fields are not client-writable by default (§4.3)
    }
    sanitize {                               // (3) SANITIZATION — never replaces validate
        name:  trim.strip_tags
        email: lower.trim
    }

    return success(Student.create(validated()))   // only validated fields pass through
}
```

#### Style C

```rust
endpoint POST "/students" {
    permission: capability("edit_posts")     // (1) AUTHORIZATION → 403
    csrf: rest_cookie_core()                 // (4) CSRF policy — no redundant nonce on REST (§4.3)

    validate {                               // (2) VALIDATION → 400 — defines the writable set
        name: required string(2, 100)
        email: required email
        // balance absent — money fields are not client-writable by default (§4.3)
    }
    sanitize {                               // (3) SANITIZATION → cleaned values
        name: trim.strip_tags
        email: lower.trim
    }

    return success(Student.create(validated()))   // only validated fields pass through
}
```

> All four operations are **visible in the source**, none implied. Generated PHP emits `current_user_can('edit_posts')`, the context-appropriate CSRF handling (§4.3), field-by-field validation errors, and `sanitize_text_field`/`sanitize_email` respectively — as four separate code sections.

---

### Scenario 8 — Locals, Loop, Array/Map Literal, Null, Error Handling

#### Style A — `$` + `foreach` + `try/catch`

```php
function balance_report(list<int> $ids): Result {
    $totals = [];                                  // map literal: ["name" => balance]
    try {
        foreach ($ids as $id) {
            $student = Student::find($id);          // type: ?Student — null when missing
            if ($student === null) {
                continue;
            }
            $totals[$student->name] = $student->balance;
        }
    } catch (WpError $e) {
        return Result::failure($e->getCode(), $e->getMessage());
    }
    return Result::success($totals);
}
```

#### Style B — `const`/`let` + `for…in` + exhaustive `match`

```rust
fn balance_report(ids: list<int>): Result<map<string, decimal>> {
    let totals: map<string, decimal> = {}            // map literal
    for id in ids {
        const student: Student? = Student.find(id)    // null when missing
        if student == null { continue }
        totals[student.name] = student.balance        // explicit field refs
    }
    return success(totals)
}

fn fee_of(course_id: int): Result<decimal> {
    const course = Course.find(course_id)             // Result<Course>
    return match course {
        success(c) => success(c.fee),
        failure(e) => failure(e.code, e.message),     // exhaustive — compiler-checked
    }
}
```

#### Style C — `let` + `for…in` + `?` propagation

```rust
fn balance_report(ids: list<int>): Result<map<string, decimal>> {
    let totals: map<string, decimal> = {}
    for id in ids {
        let student = Student.find(id)               // Student? — null when missing
        if student == null { continue }
        totals[student.name] = student.balance        // explicit field refs
    }
    return success(totals)
}

fn fee_of(course_id: int): Result<decimal> {
    let course = Course.find(course_id)?              // '?' propagates failure upward
    return success(course.fee)
}
```

> **Decision input:** `const`/`let` and `$` are decided **here**, by how these read — not by assertion. A keeps PHP's `$`; B/C drop it. B is explicit and exhaustive; C is terse and propagating.

---

### Scenario 9 — Explicit `unsafe` Block + Native PHP Interop (Level 3)

> **Interop rule (all styles):** whitelisted WordPress APIs are callable directly (e.g. `get_option("blogdescription")` — the real core option, narrowed to `string?` because core returns `mixed`). **Arbitrary** PHP — classes, globals, dynamic calls — requires a visible `unsafe php` block. The whitelist and its maintainer are defined in §4.5. The **contents** of `unsafe php` are defined in §4.1: **raw PHP, passed through verbatim, in every style.**

#### Style A

```php
function blog_tagline(): string {
    return get_option("blogdescription") ?? "";  // whitelisted WP API — string? (narrowed from mixed)
}

function legacy_bonus(decimal $amount): decimal {
    unsafe php {                             // Level 3 — raw PHP, verbatim (§4.1)
        // WPX-WARNING: unverified native code (report.wpx:12:5)
        $legacy = new \LegacyCalculator();    // Composer class, no WPX types
        return $legacy->compute($amount);    // $amount bound from WPX scope
    }
}
```

#### Style B

```rust
fn blog_tagline(): string {
    return get_option("blogdescription") ?? "" // whitelisted WP API — string? (narrowed)
}

fn legacy_bonus(amount: decimal): decimal {
    unsafe php {                             // RAW PHP — passed through verbatim (§4.1)
        // WPX-WARNING: unverified native code (report.wpx:12:5)
        $legacy = new \LegacyCalculator();
        return $legacy->compute($amount);    // WPX local 'amount' bound as PHP $amount
    }
}
```

#### Style C

```rust
fn blog_tagline(): string {
    return get_option("blogdescription") ?? "" // whitelisted WP API — string? (narrowed)
}

fn legacy_bonus(amount: decimal): decimal {
    unsafe php {                             // RAW PHP — passed through verbatim (§4.1)
        // WPX-WARNING: unverified native code (report.wpx:12:5)
        $legacy = new \LegacyCalculator();
        return $legacy->compute($amount);    // WPX local 'amount' bound as PHP $amount
    }
}
```

> Also Level 3, available in every style: Composer class use with typed wrappers, and (post-D-03) raw JS in frontend blocks.

---

### Scenario 10 — Gutenberg Block (D-03 undecided — shown server-rendered)

> **D-03 note:** the first release may target PHP only. The `render` half below compiles to PHP and works without any JS build; the `edit` half is React output (Phase 8). Both are shown so D-03 can be decided against real syntax.

#### Style A

```php
#[Block(name: "student-card", title: "Student Card", category: "widgets")]
block StudentCard {
    attributes {
        studentId: number = 0;
    }

    edit($attributes) {
        return element("div", ["className" => "student-card"],
            "Student #" . $attributes["studentId"]
        );
    }

    render($attributes) {                     // → PHP, works with D-03 = "PHP only"
        $student = Student::find($attributes["studentId"]);
        if ($student === null) {
            return "";
        }
        return "<div class='student-card'>"
             . esc_html($student->name)       // real WP symbol, escaped
             . "</div>";
    }
}
```

#### Style B

```rust
block "student-card" {
    title = "Student Card"
    category = "widgets"

    attributes {
        studentId: number = 0
    }

    edit(attributes) {
        return element("div", { className: "student-card" },
            "Student #" + attributes.studentId)
    }

    render(attributes) {                      // → PHP (D-03 dependent)
        const student = Student.find(attributes.studentId)
        if student == null { return "" }
        return "<div class='student-card'>"
             + escape.html(student.name)      // WPX wrapper → esc_html() (§4.5 note)
             + "</div>"
    }
}
```

#### Style C

```rust
block "student-card" {
    title: "Student Card"
    category: "widgets"

    attributes {
        studentId: number = 0
    }

    edit(attributes) {
        return element("div") {
            class: "student-card"
            "Student #" + attributes.studentId
        }
    }

    render(attributes) {                      // → PHP (D-03 dependent)
        let student = Student.find(attributes.studentId)
        if student == null { return "" }
        return "<div class='student-card'>"
             + escape.html(student.name)      // WPX wrapper → esc_html() (§4.5 note)
             + "</div>"
    }
}
```

---

### Scenario 11 — Output Escaping in an Admin Page

> **Rule S-1 in action:** each style's default is safe; the opt-out (if any) is visible syntax.
> **Note:** `escape.html` / `escape.url` / `escape.html_post` (B, C) are **WPX-owned wrapper functions** that compile to `esc_html()`, `esc_url()`, `wp_kses_post()` — wrappers, not renamed WP symbols (the naming rule protects WP symbols; WPX's own API gets one convention per D-3).

#### Style A — explicit WP escape functions (real names, never renamed)

```php
content {
    foreach (Student::all() as $student) {
        echo "<tr>";
        echo "<td>" . esc_html($student->name) . "</td>";
        echo "<td>" . esc_url($student->profile_url) . "</td>";
        echo "<td>" . wp_kses_post($student->bio_html) . "</td>";
        echo "</tr>";
    }
}
```

#### Style B — WPX escape wrappers, explicit at every sink

```rust
content {
    for student in Student.all() {
        echo "<tr>"
        echo "<td>" + escape.html(student.name) + "</td>"
        echo "<td>" + escape.url(student.profile_url) + "</td>"
        echo "<td>" + escape.html_post(student.bio_html) + "</td>"
        echo "</tr>"
    }
}
```

#### Style C — context-aware default, visible `raw()` opt-out

```rust
content {
    table of Student.all()
    columns {
        td { student.name }                  // HTML context → auto-escaped (S-1)
        td { link(student.profile_url) }     // URL context → escaped as URL
        td { raw(student.bio_html) }         // visible opt-out — emits compiler warning
    }
}
```

> C relies on **documented context rules** (a `td` is HTML context), not hidden magic: the rule is in the spec, the escape happens in generated code as `esc_html(...)`, and bypassing it requires the visible `raw()` which is warned.

---

## 4. Technical Notes

### 4.1 What is inside `unsafe php { }` (decided)

**`unsafe php { … }` contains RAW PHP, passed through verbatim.** It is not WPX with unchecked operations.

| Rule | Statement |
|------|-----------|
| **Parsing** | The block's contents are tokenized as PHP and emitted unchanged into the generated file. WPX does not parse, rewrite, or type-check the interior. **One narrow exception (2.5 D-51):** class references whose prefix matches an installed Composer package are rewritten to their vendored names; every other token stays byte-identical. Class names must be absolute (`\Foo\Bar`) because generated files are namespaced (E-WPX255, 2.5 §3.3). |
| **Variable binding** | WPX locals in scope are bound into the block as PHP variables named `$` + the WPX name (`min` → `$min`, `amount` → `$amount`). No other WPX value is implicitly visible. |
| **Return** | A `return` inside the block returns from the enclosing WPX function. Returned values are dynamically typed; crossing the boundary emits an unchecked-boundary warning unless annotated. |
| **Identical in every style** | A, B, and C all contain verbatim PHP (Scenarios 4 and 9). This is the core of the *never feel trapped* promise: Level 3 means **real PHP**, not a WPX imitation of PHP. |
| **Diagnostics** | Every `unsafe php` block emits `WPX-WARNING: unverified native code (file:line)` in build output and a comment in generated code. A value returned into a declared WPX type adds **E-WPX253** (warning — unchecked crossing, 2.5 §3.2). A `return` inside a block in a `transaction`/`template` is **E-WPX256**, and a block in output position is **E-WPX257** (2.5 §3.2). |
| **Strict types** | Generated files declare `declare(strict_types=1);`, and the block inherits it: calls inside the block are checked against the callee's parameter types (2.5 D-58). This is a documented difference from a typical plugin file. |

### 4.2 `decimal` compilation and the small-helper rule (NFR-01 / NFR-04)

`decimal(p, s)` **never compiles to `float`** (float is unsafe for money).

**Representation:** string-backed, exactly like MySQL's `DECIMAL` and PHP's bcmath strings.

**Arithmetic:** compiles through a generated **`WPX\Decimal`** helper:

```php
$balance = "1234.56";                            // stored/serialized as string
$next    = WPX\Decimal::sub($balance, "10.00", 2);
echo json_encode($balance);                      // JSON: "1234.56" (string, not number)
```

**bcmath assumption replaced (v0.3):** `WPX\Decimal` **feature-detects** `bcadd`/`bcsub`/`bcmul`/`bcdiv`/`bccomp`. If the bcmath extension is absent — which is **not guaranteed on standard WordPress hosting** — it falls back to a **vendored pure-PHP decimal implementation** (arbitrary-precision string arithmetic limited to the declared scale). Never float, in either path.

**Small-helper rule (explicit, so NFR-01/NFR-04 are not violated):**

> Generated plugins may vendor **small static helper classes** (`WPX\Decimal`, `WPX\Result`) as plain PHP source, present only when used. This does not violate **NFR-01 (zero unnecessary runtime overhead)** — there is no per-operation engine, no framework autoload, no indirection beyond a function call; and it does not violate **NFR-04 (standard hosting)** — no PHP extension is required. What remains prohibited is a **heavyweight WPX runtime engine** that every operation must pass through.

Code in Scenarios 6 shows `bcsub(...)` as shorthand; emitted code calls `WPX\Decimal` (which uses bcmath when present, the vendored fallback otherwise).

### 4.3 CSRF policy per context + mass assignment

**CSRF — what WPX generates depends on the context; a blanket `nonce: verify("wp_rest")` on REST was wrong in v0.2** (WP core already verifies `X-WP-Nonce` for cookie-authenticated REST requests, and Application Password clients send **no nonce at all** — a redundant check can break them):

| Context | What WPX generates | Construct |
|---------|-------------------|-----------|
| **REST, cookie auth** | **No additional nonce check.** WP core verifies `X-WP-Nonce` on cookie-authenticated REST requests already; WPX relies on it and emits a comment saying so. | `csrf: rest_cookie_core()` |
| **REST, Application Passwords / Basic auth** | **No nonce check** — these clients legitimately send no nonce; core accepts them. WPX never adds a check that would 401 them. | same construct; policy documented |
| **Admin form POST** | Nonce field + verification: `wp_nonce_field(...)` in the form, `wp_verify_nonce(...)` / `check_admin_referer(...)` on submit. | `csrf: admin_form()` |
| **admin-ajax** | `check_ajax_referer("<action>")` with the declared action name. | `csrf: ajax("<action>")` |
| **Custom scheme** | Explicit, developer-declared verification — the only path that emits a custom nonce check. | `csrf: custom(...)` |

`#[Csrf("rest_cookie_core")]` (A) / `csrf = rest_cookie_core()` (B) / `csrf: rest_cookie_core()` (C) **declare the context**; they do not double-verify.

**Mass-assignment rule:**

1. `create`/`update` write **only fields listed in the endpoint's `validate` block** — `validated()` returns exactly that set. Passing raw input (`input()`) to the model layer is an `E-WPX212` error.
2. Model fields marked `readonly` — and **by default any money (`decimal`) or privileged field** — are **not client-writable**. They can be written only by server-side code or by an explicit per-endpoint `accepts: [...]` declaration (visible opt-in).
3. In Scenario 7, `balance` is therefore absent from `validate`: a client posting `balance=99999` has that key silently dropped (and warned), never written.

### 4.4 Capabilities — corrected compile-time rule

**Corrections (v0.3):**

- `read` **is** a genuine WordPress core capability (not "non-standard"). It is excluded from these scenarios because **every logged-in user holds it** — far too weak to protect student data.
- **WordPress has no static capability registry.** Plugins and themes add arbitrary capabilities at runtime; no complete list exists.

**The real compile-time rule:**

1. WPX resolves a capability string against **(a)** a built-in list of **core capabilities** (maintained by the WPX project, versioned alongside supported WP versions) and **(b)** capabilities **declared in this plugin** (e.g. `capability "manage_students" { label: "Manage Students" }` in the container/header).
2. A string found in neither → **warning `E-WPX210: unknown capability "…"`** — *not* an error, because plugins legitimately grant arbitrary caps at runtime. A project may set `strict_capabilities = true` to escalate to an error.
3. Made-up strings still warn; they are not silently accepted as "valid against a registry" (there is none).

### 4.5 Whitelisted WP APIs — who maintains the list

- The **WPX core symbol whitelist** (`wp-core-symbols.toml`, in the compiler repository) defines which WordPress/PHP symbols may be called **without** `unsafe php`. (Renamed from `.txt` in 2.5; the format was deferred and is defined there.)
- **Maintained by the WPX project**, derived from the WordPress core PHP reference and the PHP standard library, and **updated with each supported WordPress/PHP release**; changes land via reviewed PRs.
- Symbols **not** on the list compile with warning `E-WPX211: unverified symbol "…"` and are treated as unverified: call them inside `unsafe php`, add them to the **project-level allowlist** (`wpx.toml → [allowlists]`, root manifest only — 2.4 D-45), or upstream them to the whitelist.
- `escape.html(...)` and friends are **WPX wrappers**, not whitelist entries: they compile directly to `esc_html()` etc. (see Scenario 11 note).

### 4.6 REST namespace and version

The namespace comes from the **plugin slug + API version in container metadata** — never hardcoded per endpoint:

| Style | Metadata source | Generated PHP |
|-------|-----------------|---------------|
| A | `pluginHeader { slug = "student-manager"; apiVersion = "v1"; }` | `register_rest_route('student-manager/v1', '/students', …)` |
| B | `plugin = { slug: "student-manager", api_version: "v1", … }` | same |
| C | `header { slug: "student-manager", api: version "v1" }` | same |

Endpoint paths (`"/students"`) are appended to `namespace`. Version bumps are a metadata edit, not a find-and-replace.

### 4.7 `model` vs `register_post_type` (feeds Q1)

**They are different constructs; a model never silently registers a post type.**

| Construct | Means | Compiles to |
|-----------|-------|-------------|
| `model Student { storage: table }` | data entity → **custom table** | `dbDelta`/`CREATE TABLE wp_students` + prepared CRUD |
| `model Student { storage: post_meta }` | data entity → **CPT + meta** | meta API CRUD; **requires** a paired `postType` |
| `postType "student" { … }` (or `hook init { register_post_type(...) }`) | **explicit** WP post type registration | `register_post_type('student', …)` |

```rust
// Style C — explicit pairing, nothing implicit
model Student {
    storage: post_meta          // rows live in posts + postmeta
    name: string { validate: required.length(2, 100) }
    email: email { validate: required }
    balance: decimal(10, 2)
}

postType "student" {
    label: "Students"
    public: false
    show_ui: true
    show_in_rest: true
}
```

> Q1 remains open (table vs. post_meta as *default*), but the relationship is now defined: **`model` = data + storage; `postType` = WP registration; pairing is explicit.**

### 4.8 Deny-by-default endpoints and list shaping

Shown in Scenario 2: an endpoint without `permission` is **`E-WPX201`, a compile error**. Public access requires the explicit `permission: public` marker. Capability strings resolve per **§4.4** (core list + plugin declarations; unknown → warning).

Every list endpoint requires `paginate` (default + max). Responses are shaped by an explicit `select` — private fields such as `balance` must be *named* to be exposed, and the compiler warns when a `decimal`/money field appears in a public `select`.

### 4.9 Containers and multi-file projects

Shared project layout used by all three styles:

```
student-manager/
├── plugin.wpx                  ← entry file (container/header)
├── models/
│   └── student.wpx
├── endpoints/
│   └── students.wpx
└── blocks/
    └── student_card.wpx
```

**Style A — free files + header + includes**

```php
// plugin.wpx
pluginHeader {
    name        = "Student Manager";
    slug        = "student-manager";
    version     = "0.1.0";
    requiresPhp = ">=8.1";
    requiresWp  = ">=6.4";
    apiVersion  = "v1";
}

include "models/student.wpx";
include "endpoints/students.wpx";
include "blocks/student_card.wpx";
```

```php
// endpoints/students.wpx
use Student;                       // PHP-style import

#[Endpoint("GET", "/students")]
#[Permission("edit_posts")]
function list_students(Page $page): StudentPage { … }
```

**Style B — modules with exports**

```rust
// plugin.wpx
plugin = {
    name: "Student Manager",
    slug: "student-manager",
    version: "0.1.0",
    requires_php: ">=8.1",
    requires_wp: ">=6.4",
    api_version: "v1",
}

module models.student
module endpoints.students
module blocks.student_card
```

```rust
// models/student.wpx
export model Student { … }
```

```rust
// endpoints/students.wpx
import { Student } from "../models/student.wpx"

endpoint GET "/students" { … }
```

**Style C — required `plugin` container**

```rust
// plugin.wpx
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
    import blocks.student_card
}
```

```rust
// models/student.wpx
model Student { … }                // declarations join the enclosing plugin namespace
```

```rust
// endpoints/students.wpx
import { Student } from "../models/student.wpx"

endpoint GET "/students" { … }
```

| | A | B | C |
|---|---|---|---|
| Whole-plugin overview | one header + includes list | module list | container visible on one screen |
| Compile root | entry file | entry file | `plugin` block |
| Multi-file imports | `use` | `import { … } from` | `import` |

---

## 5. Scoring Method (defined before scoring)

**Source of criteria:** exactly the traits of `01-language-philosophy.md` §1 and its §3 structure (**constraints C1–C4** + **ranked tradeoffs**) — no criteria invented here. Per 01 §7, these criteria were fixed **before** any style was written.

**Scale:** integer **1–5** per style per criterion.

| Score | Meaning |
|-------|---------|
| 5 | Exemplary — the style's natural strength |
| 4 | Strong |
| 3 | Adequate |
| 2 | Weak — noticeable friction |
| 1 | Poor — contradicts the philosophy |

**Rule:** every score carries a **one-line written justification**. Unjustified scores are invalid.

**Weights (bundled totals):** sum to **100**; weighted score = Σ (score ÷ 5) × weight. **Maximum = 100.**

| # | Criterion | Source | Weight |
|---|-----------|--------|-------:|
| 1 | Natural | §1 trait | 10 |
| 2 | Structured | §1 trait | 10 |
| 3 | Powerful | §1 trait + §3 **constraint C3** (floor — never traded) | 5 |
| 4 | Predictable | §1 trait + §3 ranked tradeoff #3 | 10 |
| 5 | Familiar | §1 trait + §3 ranked tradeoff #4 (soft tie-breaker) | 5 |
| 6 | Readability | §3 ranked tradeoff #1 | 15 |
| 7 | Consistency | §3 ranked tradeoff #2 | 15 |
| 8 | Safety | §3 **constraint C1** — scored equally; see style-independence note | 15 |
| 9 | Performance | §3 **constraint C2** — scored equally (surface-neutral) | 10 |
| 10 | Compilability | §3 **constraint C4** — feasibility is a *veto, never a driver* | 5 |
| | **Total** | | **100** |

**Axis tables (§6.2, §6.3)** use the same 1–5 scale and the same one-line justification rule, but only the criteria that that axis can influence — no weights are summed into the bundled totals.

---

## 6. Weighted Scores

### 6.1 Bundled style totals

| # | Criterion | W | A score | A justification | B score | B justification | C score | C justification |
|---|-----------|--:|:--:|---|:--:|---|:--:|---|
| 1 | Natural | 10 | 2 | PHP reads as code, not as app instructions | 3 | Clean, but still reads as a program not a description | 5 | `permission:`/`select:` blocks read like instructions about the app |
| 2 | Structured | 10 | 2 | Free files give no whole-plugin shape | 4 | Explicit modules impose clear boundaries | 5 | Required `plugin { }` gives one visible map of the whole plugin |
| 3 | Powerful | 5 | 5 | Native PHP is literally one attribute away | 4 | Full interop, but through a more deliberate boundary | 4 | Full interop; `unsafe php` equally available (raw PHP, §4.1) |
| 4 | Predictable | 10 | 3 | PHP's loose-truthiness and dynamic heritage leak in | 5 | Regular grammar, no sigils, exhaustive `match` | 4 | Predictable, except context-escape rules must be learned |
| 5 | Familiar | 5 | 5 | A WP dev recognizes every token on sight | 3 | Familiar to TS/Rust devs, foreign to typical WP devs | 3 | Familiar bodies, unfamiliar declarative surface |
| 6 | Readability | 15 | 3 | Readable if you already know PHP; `$` adds noise for others | 4 | Very readable; `key = value` slightly mechanical | 5 | Highest two-second-test scores across scenarios 1–5 |
| 7 | Consistency | 15 | 3 | Attributes, `;`, `->`, `::`, `foreach` — many parallel idioms | 5 | One separator rule, one access operator, one loop form | 4 | Two idioms (`key: value` + instruction blocks) used consistently |
| 8 | Safety | 15 | 4 | Four POST constructs visible; `unsafe` explicit | 4 | Four POST constructs visible; `unsafe` explicit | 4 | Same — see style-independence note below |
| 9 | Performance | 10 | 4 | Surface-neutral — no syntax forces runtime overhead | 4 | Surface-neutral — measured at codegen (Phase 7) | 4 | Surface-neutral — measured at codegen (Phase 7) |
| 10 | Compilability | 5 | 3 | Attributes + PHP dynamic features add parser work | 5 | Most regular grammar — easiest to specify | 4 | Regular, but container + block forms need more grammar |
| | **Weighted total** | **100** | | **65** | | **83** | | **86** |

**Totals: C = 86 · B = 83 · A = 65** (max 100)

**Notes on these numbers (read before believing them):**

1. **Safety is not a style differentiator.** Deny-by-default (`E-WPX201`), context-aware escaping defaults, validation≠sanitization separation, and the `unsafe` marker are **language-design decisions that could be implemented in any of the three styles**. Safety is therefore scored **equally (4)** across styles; it contributes nothing to the ranking. (The residual difference — C's context-default escaping vs A/B's explicit calls — is a *surface* preference, not a safety difference, and does not move the score.)
2. **Natural, Readability, and Structured overlap heavily** — for C they total **35 of its 86 points**, and they are three views of the same underlying quality ("reads like app instructions"). **C's 3-point lead over B is soft.** These numbers structure the conversation; **testing with real developers (§7 falsifier 1) matters more than the margin.**

### 6.2 Axis A — declaration surface (scored separately)

| Criterion | A — attributes `#[…]` | B — `key = value` | C — `key: value` |
|---|:--:|:--:|:--:|
| Natural | **4** — PHP 8 devs read attributes instantly, but metadata sits off to the side of the construct | **3** — assignment lines read like config | **5** — `permission:` reads as an instruction about the endpoint |
| Readability | **4** — attributes separate cleanly from the body | **3** — `=` lines compete with statements for attention | **5** — `:` lines parse visually as metadata |
| Consistency | **4** — attribute grammar is uniform everywhere | **5** — one separator rule, nothing else to learn | **4** — `key: value` vs instruction-block duality must be learned |
| Compilability | **3** — attributes need their own grammar production | **5** — trivially parseable | **4** — trivial, but context-sensitive (block vs line) |
| **Mean** | **3.75** | **4.00** | **4.50** |

### 6.3 Axis D — container / module structure (scored separately)

| Criterion | A — free files | B — modules | C — `plugin { }` container |
|---|:--:|:--:|:--:|
| Structured | **2** — no whole-plugin shape; the file list is scattered | **4** — explicit module graph with exports | **5** — the entire plugin visible on one screen |
| Predictable | **3** — "entry + includes" is a convention, not enforced structure | **4** — module graph is explicit and compiler-checked | **5** — required container; compile root is unambiguous |
| Readability (whole-project) | **3** — you must assemble the picture mentally | **4** — imports show dependencies directly | **5** — header + imports give the map immediately |
| Familiarity | **5** — WordPress loads PHP files exactly like this | **3** — modules are unfamiliar to WP devs | **3** — a container is novel, though its parts are familiar |
| **Mean** | **3.25** | **3.75** | **4.50** |

### 6.4 Per-scenario scoring (added v0.4 — each example scored, per 01 §7)

To prevent the holistic totals from bending toward a pre-existing favorite, **every scenario is scored individually** on the driver trait (**Natural** — "reads like instructions," 01 §1 / ranked tradeoff #1), using the fixed 1–5 scale. These are supplemental evidence; they are **not** re-weighted into the §6.1 totals.

| # | Scenario | A | B | C | Deciding note |
|---|----------|:-:|:-:|:-:|---|
| 1 | Model | 3 | 4 | 4 | A's type-first `public string $name` adds tokens; B/C converge |
| 2 | GET list | 3 | 4 | 5 | C's `permission:` / `paginate:` / `select:` lines read as endpoint policy |
| 3 | Hook | 3 | 3 | 4 | C's instruction-block args beat array/map literals (A/B) |
| 4 | DB ops | 3 | 4 | 4 | Fluent model chain reads well in B/C; A carries `$` + `::` noise |
| 5 | Admin page | 3 | 4 | 5 | C's `table of …` / `columns:` is instruction-shaped |
| 6 | Enrollment | 3 | 4 | 4 | Near-identical B/C bodies; A's `$` + `::` costs tokens |
| 7 | POST security | 3 | 4 | 5 | C's four labeled blocks read as a security policy in order |
| 8 | Locals / loop / null / errors | 2 | 4 | 4 | A's `$` + `foreach` + `try/catch` is the noisiest of the three |
| 9 | Unsafe interop | 4 | 3 | 3 | **A wins here** — raw PHP inside a PHP style is the most natural for the target reader; all three contain identical verbatim PHP (§4.1) |
| 10 | Gutenberg block | 3 | 4 | 4 | C's `element("div") { … }` block edges ahead; `edit` half deferred (D-03) |
| 11 | Admin escaping | 3 | 3 | 5 | C's context default + visible `raw()` reads cleanest; A/B explicit calls |
| | **Mean** | **3.00** | **3.73** | **4.27** | C leads the instruction-read driver; **A wins the interop scenario** — the pattern holds: declarative surface is where styles separate, function bodies where they converge |

---

## 7. Recommendation (honest, with falsifying evidence and axis mapping)

**Recommendation: adopt Style C (Natural) as a provisional base, borrowing deliberately from B and — only if the owner prefers its form — from A.**

**Evidence:**

- Bundled totals: **C = 86, B = 83, A = 65** — C's lead over B is **3 points and is soft** (see §6.1 note 2: overlapping criteria; safety contributes nothing to the ranking).
- **Axis A (declaration surface):** C `key: value` **4.50** vs A attributes **3.75** vs B `=` **4.00** — the instruction-style surface is the single strongest piece of evidence for C.
- **Axis D (container):** C `plugin { }` **4.50** vs B modules **3.75** vs A free files **3.25** — the container is the second strongest.

**Which axis scores support each "borrow from" item:**

| Borrow | Axis evidence |
|--------|---------------|
| **From B: grammar regularity** | Not Axis A/D — supported by the bundled **Consistency** score (B = 5 vs C = 4) and the Axis B body table (one separator, one access operator, one loop form) |
| **From B: `const`/`let`, exhaustive `match`** | **Axis B** body syntax + Scenario 8 evidence (exhaustive `match` catches missing cases that C's `?` propagates past) |
| **From A: attribute syntax** (`#[Permission]`) | **Axis A:** attributes score **3.75 vs C's 4.50** — the axis evidence is **against** borrowing this; it becomes viable only if the owner re-weights Familiarity upward (D-4) |
| **From A/B: WP-native naming** | **Axis C** — already shared by *all three styles* (OQ-1); not a differentiator, nothing to borrow |
| **Container: keep C's `plugin { }`** | **Axis D:** C **4.50** vs B **3.75** vs A **3.25** — borrow B's modules only if container friction materializes (falsifier 4) |

**This recommendation would change if any of the following evidence appears:**

1. **Usability testing** — WP developers (especially the "Plugin Builder" persona) onboarding on C are *slower* than on A/B in a controlled task test. We have **no empirical data yet**; this document is expert judgment only, and the numbers are softer than they look (§6.1 note 2).
2. **Weight changes** — if the owner re-weights *Familiar* above *Natural*, A's 65 rises and the A/B/C ordering can shift; if *Consistency* dominates, B (83) can overtake C (86).
3. **D-03 = "TypeScript-first"** — if the first release targets JS/TS output, B's JS-familiarity (Axis C naming, `key = value`) gains weight not modeled here.
4. **Container friction** — if multi-file, multi-block real projects make the required `plugin { }` (C) cumbersome, C drops to optional, Axis D narrows toward B's 3.75, and part of C's structured advantage disappears.
5. **Attribute preference** — if the owner judges PHP 8 attribute familiarity more valuable than instruction-style `key: value`, Axis A (where attributes currently **trail** C by 0.75) flips under a familiarity-weighted reading.

---

## 8. Decisions the Owner Must Make

| # | Decision | Options | Evidence needed / notes |
|---|----------|---------|--------------------------|
| **D-1** | Approve `01-language-philosophy.md` v0.2 | approve / revise | **Gates everything** — 2.2 cannot start until this passes |
| **D-2** | Base style | ✅ **DECIDED: Style C (Natural)** — provisional base, Dec 2026 | §6 scores (C=86); borrows from B per §7 mapping; usability testing remains the standing falsifier |
| **D-3** | WPX API naming convention | `snake_case` (A, C) · `camelCase` (B) | WP/PHP symbols stay untouched either way (OQ-1 resolved) |
| **D-4** | Declaration surface | attributes `#[…]` (A, Axis-A mean 3.75) · `key = value` (B, 4.00) · `key: value` (C, 4.50) | Axis A §6.2 — may be mixed with a chosen base |
| **D-5** | Container | required `plugin { }` (C, Axis-D mean 4.50) · module files (B, 3.75) · free files (A, 3.25) | Axis D §6.3 — affects whole-plugin overview vs flexibility |
| **D-6** | Variable sigil | drop `$` (B, C) · keep `$` (A) | Decide from Scenario 8, not assertion |
| **D-7** | Function keyword | `fn` (B, C) · `function` (A) | Decide from whole-language feel (held per review) |
| **D-8** | Error model | `Result` + `?` (C) · `Result` + `match` (B) · exceptions → `WP_Error` (A) | All map `failure` → `WP_Error` at the REST boundary |
| **D-9** | Model default storage | `table` · `post_meta` · require explicit always | §4.7 defines the relationship; Q1 still open |
| **D-10** | Approve `decimal` = string + `WPX\Decimal` (bcmath with pure-PHP fallback) + small-helper rule | yes / revise | §4.2 — float rejected; NFR-01/NFR-04 explicitly satisfied |
| **D-11** | Approve deny-by-default `E-WPX201` + CSRF context table + mass-assignment rule | yes / revise | §4.3, §4.8 |
| **D-12** | Confirm D-03 direction (PHP-only vs +TS first release) | PHP only · PHP + TS | Affects Scenario 10 weighting (see §7 falsifier 3) |
| **D-13** | Approve capability rule (core list + plugin declarations + `E-WPX210` warning) and whitelist maintenance (§4.5) | yes / revise | Corrected in v0.3 per review |

---

## 9. Document Acceptance Status (re-checked against the v0.4 text)

| Item | Status |
|------|--------|
| No bare implicit field references — `select`/`order`/`where`/`columns`/`supports`/`td` all explicit (`Student.id`, strings) in **all** styles | ✅ **fixed in v0.3** (Scenario 2, 3, 5 verified) |
| `unsafe php { }` defined once — **raw PHP passthrough**, applied identically in all three styles, stated in §4.1 | ✅ |
| Scenario 6 atomic: fetch + row lock **inside** the transaction; stale-read claim corrected; Style A returns `Result<Enrollment>`; InnoDB noted | ✅ |
| `decimal` policy: vendored pure-PHP fallback (no bcmath assumption) + small-helper rule for NFR-01/NFR-04 | ✅ |
| CSRF rewritten per context (REST cookie / App Passwords / admin forms / AJAX); redundant REST nonce removed; mass-assignment rule; `balance` not client-writable | ✅ |
| Capability claims corrected: `read` is core; no WP capability registry; compile-time rule (core list + plugin declarations + warning) defined | ✅ |
| Axis A (declaration surface) and Axis D (container) scored separately in §6; §7 borrows mapped to axis scores | ✅ |
| Small fixes: `status`/`created_at` in model · `page` defined in B/C · `show_in_rest` with `rest_base` · `blogdescription` · Style A Gutenberg `$attributes[...]` · Style A adminPage syntax · `escape.html` noted as WPX wrapper · whitelist maintainer defined (§4.5) | ✅ |
| Safety scored equally with style-independence note; Natural/Readability/Structured overlap + soft-lead note added | ✅ |
| Every §9 box re-checked against the text | ✅ (v0.3, re-checked in v0.4) |
| Per-scenario scoring added — each example scored per trait (01 §7 process) | ✅ §6.4 (v0.4) |
| Style C renamed **Natural** — "hybrid" reserved for the declarative+imperative model (01 v0.3 terminology) | ✅ (v0.4) |
| Criteria sources synced to 01 v0.3 §3 (constraints C1–C4 + ranked tradeoffs) | ✅ (v0.4) |
| **Base style selected** | ✅ **Style C (Natural)** — owner decision D-2 |
| **`01-language-philosophy.md` approved** | ✅ **v0.3 approved — D-1 resolved** |
| **2.2 Syntax Design file written** | ❌ not yet — **now unblocked** |
| Milestone 2.2 marked started | ❌ not started (gates cleared: D-1 ✓, D-2 ✓) |

---

*Next: milestone 2.2 (Syntax Design) begins on the **Style C (Natural)** base — deciding D-3…D-13 from whole examples.*

*See also: [01-language-philosophy.md](01-language-philosophy.md) · [../../PROGRESS.md](../../PROGRESS.md) · [../../ROADMAP.md](../../ROADMAP.md)*
