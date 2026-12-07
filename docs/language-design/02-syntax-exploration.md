# WPX Language Design — 2.2 Syntax Exploration

**Version:** 0.2
**Phase:** 2 — Language Research & Design (exploration artifact supporting milestone 2.2)
**Status:** 🔨 Draft — **no base style selected**
**Gating note:** Milestone 2.2 is **not** marked started until `01-language-philosophy.md` v0.2 is approved by the owner.

> **What changed from v0.1:** Style A rewritten as a genuinely good PHP-inspired style · every scenario now differs meaningfully across styles · comparison split into four independent axes · scoring criteria, weights, and scale defined *before* scoring, taken exactly from `01-language-philosophy.md` §1 and §3 (including Safety and Performance) · five missing scenarios added (POST security split, locals/loops/null/errors, unsafe interop, Gutenberg block, output escaping) · hidden magic removed (explicit field references) · OQ-1 resolved (no automatic renaming) · insecure examples fixed (deny-by-default, realistic capabilities, pagination, private fields) · technical correctness fixes (model layer, transactions, `decimal`, REST namespace, `model` vs `register_post_type`) · full container examples for all three styles · title/version fixed.

---

## 0. How to Read This Document

1. **§1** defines the three styles fairly — each is the best version of itself.
2. **§2** defines the four independent axes of difference.
3. **§3** shows 11 complete scenarios per style (the evidence).
4. **§4** carries the technical notes (correctness items).
5. **§5** defines the scoring method — criteria, weights, scale, justification rule — *before* any score appears.
6. **§6** presents the weighted scores.
7. **§7–§9** finish with: recommendation (with falsifying evidence) and owner decisions.

---

## 1. The Three Styles (fairness statement)

| Style | Inspiration | Character | Its strongest argument |
|-------|-------------|-----------|------------------------|
| **A — PHP-Inspired** | PHP 8, classic WordPress | Semicolons, `$variables`, `->`/`::`, `function`, **attributes** (`#[...]`) for declarations, exceptions for errors, free-form files | A WordPress developer recognizes it instantly; zero translation in their head |
| **B — Modern Language** | TypeScript, Rust, Go | No sigils, `fn`, `const`/`let`, **`key = value`** declarations, explicit `module` files, `Result` + exhaustive `match` | Most regular and most type-forward; easiest to specify and compile |
| **C — Hybrid Natural** | The review's Reader-First direction | `fn`, `let`, **`key: value`** declarations, **required `plugin { }` container**, instruction-like blocks, `Result` + `?` | Code reads like instructions describing the WordPress application |

**Fairness rules applied in v0.2:**

- Every style uses the **same four security constructs** in the POST scenario (validation ≠ sanitization ≠ authorization ≠ nonce/CSRF), differing only in surface form.
- Every style uses the **same model layer** for database work (no style gets to look better by cheating with raw SQL).
- Every style keeps **WordPress/PHP symbol names untouched** (OQ-1).
- Every style gets its **best plausible idioms** — Style A is no longer a strawman.

---

## 2. The Four Independent Axes

The v0.1 comparison mixed concerns. v0.2 scores them separately.

### Axis A — Declaration surface (how construct metadata is written)

| Style | Form | Example |
|-------|------|---------|
| **A** | **Attributes / annotations** (PHP 8 style) — *required candidate per 01 §7* | `#[Endpoint("GET", "/students")]` · `#[Permission("edit_posts")]` |
| **B** | **`key = value`** assignment lines | `permission = capability("edit_posts")` |
| **C** | **`key: value`** instruction lines | `permission: capability("edit_posts")` |

### Axis B — Expression / body syntax (how logic is written)

| Feature | A — PHP-Inspired | B — Modern | C — Hybrid Natural |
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
| Unsafe boundary | `unsafe php { … }` | `unsafe php { … }` | `unsafe php { … }` |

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

> **Consequence:** `registerPostType(...)` appears **nowhere** in v0.2. The owner still decides which convention WPX APIs adopt long-term (§9, decision D-3).

### Axis D — Container / module structure

| Style | Structure | Entry |
|-------|-----------|-------|
| **A** | Free files (WordPress convention) + explicit `pluginHeader` in the entry file | `plugin.wpx` with `pluginHeader { }` + `include` |
| **B** | Explicit `module` / `export` units | `plugin = { … }` metadata map + `module` statements |
| **C** | **Required `plugin { }` container** holding all top-level declarations | `plugin StudentManager { header { … } … }` |

Full examples in §4.6.

---

## 3. The Eleven Scenarios

> Security capabilities used below are realistic: **`edit_posts`** for staff-facing student data, **`manage_options`** for destructive settings. `read` (a non-standard WP capability) appears nowhere.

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

    #[Decimal(precision: 10, scale: 2)]   // string-backed, bcmath — never float
    public string $balance;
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
    balance: decimal(10, 2)
}
```

#### Style C — Hybrid Natural

```rust
model Student {
    storage: table
    table: "students"

    id: int { primary }
    name: string { validate: required.length(2, 100) }
    email: email { validate: required }
    balance: decimal(10, 2)          // money: string in PHP, bcmath out
}
```

---

### Scenario 2 — GET List Endpoint (pagination · private fields · permission)

> **Security properties (all styles):** deny-by-default permission · pagination is mandatory on list endpoints · `balance` is **never** in the public response shape.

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

    select = [Student.id, Student.name]       // balance excluded by design
    order  = Student.created_at desc
    where  = Student.status == "active"

    return Student.page(page)
}
```

#### Style C

```rust
endpoint GET "/students" {
    permission: capability("edit_posts")

    paginate: default 20, max 50

    select: id, name                     // balance is private — never serialized
    order: created_at desc
    where: status == "active"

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

> OQ-1 applied: the WP symbol is `register_post_type` in **all** styles.

#### Style A

```php
hook init {
    register_post_type("student", [
        "label"       => "Students",
        "public"      => false,
        "show_ui"     => true,
        "supports"    => ["title", "editor"],
        "rest_base"   => "students",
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
        supports: [title, editor]
        rest_base: "students"
    }
}
```

> Style C passes WP arguments as an **instruction block** (its natural idiom); A and B pass an array/map literal.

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

// Level 3: raw SQL — visible unsafe, real table name with prefix, prepared
unsafe php {
    $table  = $GLOBALS["wpdb"]->prefix . "students";
    $result = $GLOBALS["wpdb"]->prepare(
        "SELECT id FROM {$table} WHERE balance > %s",
        $min
    );
    $rows = $GLOBALS["wpdb"]->get_results($result);
}
```

#### Style B

```rust
fn top_students(min: decimal, limit: int): list<Student> {
    return Student.where(Student.balance > min)
        .order_by(Student.balance, desc)
        .limit(limit)
        .get()
}

fn rename_student(student: Student, name: string): void {
    student.name = name
    student.save()
}

unsafe php {
    const table = wpdb.prefix + "students"
    const rows  = wpdb.get_results(
        wpdb.prepare("SELECT id FROM {$table} WHERE balance > %s", min)
    )
}
```

#### Style C

```rust
fn top_students(min: decimal, limit: int): list<Student> {
    return Student.where(Student.balance > min)
        .order_by(Student.balance: desc)
        .limit(limit)
        .get()
}

fn rename_student(student: Student, name: string) {
    student.name = name
    student.save()                      // model layer — one UPDATE, prepared
}

unsafe php {
    let table = wpdb.prefix + "students"
    let rows  = wpdb.get_results(
        wpdb.prepare("SELECT id FROM {$table} WHERE balance > %s", min)
    )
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
adminPage students_content(Page $page): void {
    content {
        table(Student::all(), select: [Student::id, Student::name])
            ->column("name")
            ->column("email");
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
        table(Student.all(), select = [Student.id, Student.name])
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
        select: id, name, email        // balance never shown in admin list either
        columns: name, email
    }
}
```

---

### Scenario 6 — Complex Business Logic (atomic · Result type · explicit fields)

> **Defined type:** `Result<T>` is the **one** generic result type — `success(value)` or `failure(code, message)`. (`EnrollmentResult` from v0.1 was a naming mistake; there is no second type.) At the REST boundary, `failure(code, msg)` compiles to `new WP_Error($code, $msg)` → `WP_REST_Server::error`. Style A uses exceptions internally; `catch` converts to the same `WP_Error`.

#### Style A

```php
function enroll(Student $student, Course $course): Enrollment {
    try {
        transaction {                                // compiles to: START TRANSACTION
            if ($student->balance < $course->fee) {
                throw new Fail("insufficient_balance", "Insufficient balance.");
            }
            if ($course->is_full()) {
                throw new Fail("course_full", "Course is full.");
            }
            $student->balance = bcsub($student->balance, $course->fee, 2);
            $student->save();

            Enrollment::create([
                "student" => $student->id,
                "course"  => $course->id,
            ]);
        }                                            // COMMIT; any throw → ROLLBACK
    } catch (Fail $e) {
        return Result::failure($e->code, $e->message);   // → WP_Error at the boundary
    }

    return Result::success(Enrollment::of($student, $course));
}
```

#### Style B

```rust
fn enroll(student: Student, course: Course): Result<Enrollment> {
    transaction {
        if student.balance < course.fee {
            return failure("insufficient_balance", "Insufficient balance.")
        }
        if course.is_full() {
            return failure("course_full", "Course is full.")
        }

        student.balance = bcsub(student.balance, course.fee, 2)
        student.save()

        Enrollment.create({ student: student.id, course: course.id })
    }                                       // COMMIT; early return/failure → ROLLBACK

    return success(Enrollment.of(student, course))
}
```

#### Style C

```rust
fn enroll(student: Student, course: Course): Result<Enrollment> {
    transaction {
        if student.balance < course.fee {
            return failure("insufficient_balance", "Insufficient balance.")
        }
        if course.is_full() {
            return failure("course_full", "Course is full.")
        }

        student.balance = bcsub(student.balance, course.fee, 2)
        student.save()

        Enrollment.create(student: student.id, course: course.id)
    }                                       // COMMIT; early return/failure → ROLLBACK

    return success(Enrollment.of(student, course))
}
```

**Compilation of `transaction` (all styles):**

```php
$wpdb->query("START TRANSACTION");
try { /* body */ $wpdb->query("COMMIT"); }
catch (…) { $wpdb->query("ROLLBACK"); throw/return failure; }
```

> Enrollment is **atomic**: balance deduction + enrollment row commit or roll back together. The balance read is inside the transaction (row lock via `SELECT … FOR UPDATE` emitted by the model layer under transaction).

---

### Scenario 7 — POST Endpoint: the four security operations, visibly separate (S-2)

> The four blocks are **distinct constructs with distinct failure modes**:
> **authorization** → 403 · **nonce/CSRF** → 403 invalid nonce · **validation** → 400 rejected input · **sanitization** → cleaned values, never a substitute for validation.

#### Style A

```php
#[Endpoint("POST", "/students")]
#[Permission("edit_posts")]                  // (1) AUTHORIZATION — who may call
#[Nonce("wp_rest")]                          // (4) CSRF — verifies X-WP-Nonce header
function create_student(): Result<Student> {
    validate {                               // (2) VALIDATION — rejects bad input (400)
        name:    required(string(min: 2, max: 100));
        email:   required(email());
        balance: optional(decimal(min: "0"));
    }
    sanitize {                               // (3) SANITIZATION — cleans values only
        name:  trim(strip_tags());
        email: lower(trim());
    }

    $student = Student::create(input());
    return Result::success($student);
}
```

#### Style B

```rust
endpoint POST "/students" {
    permission = capability("edit_posts")    // (1) AUTHORIZATION
    nonce = verify("wp_rest")                // (4) CSRF

    validate {                               // (2) VALIDATION → 400
        name:    required(string(2..100))
        email:   required(email)
        balance: optional(decimal(min: 0))
    }
    sanitize {                               // (3) SANITIZATION — never replaces validate
        name:  trim.strip_tags
        email: lower.trim
    }

    return success(Student.create(input))
}
```

#### Style C

```rust
endpoint POST "/students" {
    permission: capability("edit_posts")     // (1) AUTHORIZATION → 403
    nonce: verify("wp_rest")                 // (4) CSRF → 403 on bad nonce

    validate {                               // (2) VALIDATION → 400
        name: required string(2, 100)
        email: required email
        balance: optional decimal(min: 0)
    }
    sanitize {                               // (3) SANITIZATION → cleaned values
        name: trim.strip_tags
        email: lower.trim
    }

    return success(Student.create(input))
}
```

> All four operations are **visible in the source**, none implied. Generated PHP emits `current_user_can('edit_posts')`, `wp_verify_nonce(...)`, field-by-field validation errors, and `sanitize_text_field`/`sanitize_email` respectively — as four separate code sections.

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

> **Interop rule (all styles):** whitelisted WordPress APIs are callable directly (e.g. `get_option("blogname")`). **Arbitrary** PHP — classes, globals, dynamic calls — requires a visible `unsafe php` block, which the compiler marks with a warning in the diagnostics and a comment in generated code.

#### Style A

```php
function blog_tagline(): string {
    return get_option("blogtagline");        // whitelisted WP API — no unsafe needed
}

function legacy_bonus(decimal $amount): decimal {
    unsafe php {                             // Level 3 — unverifiable boundary
        // WPX-WARNING: unverified native code (report.wpx:12:5)
        $legacy = new LegacyCalculator();    // Composer class, no WPX types
        return $legacy->compute($amount);
    }
}
```

#### Style B

```rust
fn blog_tagline(): string {
    return get_option("blogtagline")         // whitelisted WP API
}

fn legacy_bonus(amount: decimal): decimal {
    unsafe php {
        // WPX-WARNING: unverified native code (report.wpx:12:5)
        const legacy = LegacyCalculator.new()
        return legacy.compute(amount)
    }
}
```

#### Style C

```rust
fn blog_tagline(): string {
    return get_option("blogtagline")         // whitelisted WP API
}

fn legacy_bonus(amount: decimal): decimal {
    unsafe php {
        // WPX-WARNING: unverified native code (report.wpx:12:5)
        let legacy = LegacyCalculator.new()
        return legacy.compute(amount)
    }
}
```

> Also Level 3, available in every style: raw PHP expressions inside `unsafe php`, direct Composer class use, and (post-D-03) raw JS in frontend blocks.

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

    edit(attributes) {
        return element("div", { className: "student-card" },
            "Student #" . attributes.studentId
        );
    }

    render(attributes) {                      // → PHP, works with D-03 = "PHP only"
        $student = Student::find(attributes.studentId);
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
             + escape.html(student.name)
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
             + escape.html(student.name)
             + "</div>"
    }
}
```

---

### Scenario 11 — Output Escaping in an Admin Page

> **Rule S-1 in action:** each style's default is safe; the opt-out (if any) is visible syntax.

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

#### Style B — WPX escape API, explicit at every sink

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

### 4.1 `decimal` compilation (item 15)

`decimal(p, s)` **never compiles to `float`** (float is unsafe for money). It compiles to:

```php
// WPX\Decimal — string-backed, bcmath arithmetic
$balance = "1234.56";                       // stored/serialized as string
$next    = bcadd($balance, "10.00", 2);     // arithmetic via bcadd/bcsub/bcmul/bcdiv
echo json_encode($balance);                 // JSON: "1234.56" (string, not number)
```

- DB column: `DECIMAL(10,2)` (MySQL stores it exactly) — read back as string.
- Validation: `decimal(min: "0")` compares with `bccomp`.
- Same rule in every style.

### 4.2 REST namespace and version (item 16)

The namespace comes from the **plugin slug + API version in container metadata** — never hardcoded per endpoint:

| Style | Metadata source | Generated PHP |
|-------|-----------------|---------------|
| A | `pluginHeader { slug = "student-manager"; apiVersion = "v1"; }` | `register_rest_route('student-manager/v1', '/students', …)` |
| B | `plugin = { slug: "student-manager", api_version: "v1", … }` | same |
| C | `header { slug: "student-manager", api: version "v1" }` | same |

Endpoint paths (`"/students"`) are appended to `namespace`. Version bumps are a metadata edit, not a find-and-replace.

### 4.3 `model` vs `register_post_type` (item 17 — feeds Q1)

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
}
```

> Q1 remains open (table vs. post_meta as *default*), but the relationship is now defined: **`model` = data + storage; `postType` = WP registration; pairing is explicit.**

### 4.4 Deny-by-default endpoints (item 12)

Shown in Scenario 2: an endpoint without `permission` is **`E-WPX201`, a compile error**. Public access requires the explicit `permission: public` marker. Realistic capabilities (`edit_posts`, `manage_options`) are required; made-up strings like `"read"` do not validate against the WP capability registry.

### 4.5 List endpoints (item 12)

Every list endpoint requires `paginate` (default + max). Responses are shaped by an explicit `select` — private fields such as `balance` must be *named* to be exposed, and the compiler warns when a `decimal`/money field appears in a public `select`.

### 4.6 Containers and multi-file projects (item 18)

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
import { Student } from "models/student"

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

**Source of criteria:** exactly the traits of `01-language-philosophy.md` §1 and the ranked priorities of §3 — no criteria invented here.

**Scale:** integer **1–5** per style per criterion.

| Score | Meaning |
|-------|---------|
| 5 | Exemplary — the style's natural strength |
| 4 | Strong |
| 3 | Adequate |
| 2 | Weak — noticeable friction |
| 1 | Poor — contradicts the philosophy |

**Rule:** every score carries a **one-line written justification**. Unjustified scores are invalid.

**Weights:** sum to **100**; weighted score = Σ (score ÷ 5) × weight. **Maximum = 100.**

| # | Criterion | Source | Weight |
|---|-----------|--------|-------:|
| 1 | Natural | §1 trait | 10 |
| 2 | Structured | §1 trait | 10 |
| 3 | Powerful | §1 trait | 5 |
| 4 | Predictable | §1 trait + §3.4 (deduplicated) | 10 |
| 5 | Familiar | §1 trait | 5 |
| 6 | Readability | §3 priority 1 | 15 |
| 7 | Consistency | §3 priority 2 | 15 |
| 8 | Safety | §3 priority 3 | 15 |
| 9 | Performance | §3 priority 5 | 10 |
| 10 | Compilability | §3 priority 6 (explicitly last) | 5 |
| | **Total** | | **100** |

> Safety and Performance rows are included per §3 even though syntax influences them indirectly — justifications must say so honestly.

---

## 6. Weighted Scores

| # | Criterion | W | A score | A justification | B score | B justification | C score | C justification |
|---|-----------|--:|:--:|---|:--:|---|:--:|---|
| 1 | Natural | 10 | 2 | PHP reads as code, not as app instructions | 3 | Clean, but still reads as a program not a description | 5 | `permission:`/`select:` blocks read like instructions about the app |
| 2 | Structured | 10 | 2 | Free files give no whole-plugin shape | 4 | Explicit modules impose clear boundaries | 5 | Required `plugin { }` gives one visible map of the whole plugin |
| 3 | Powerful | 5 | 5 | Native PHP is literally one attribute away | 4 | Full interop, but through a more deliberate boundary | 4 | Full interop; `unsafe php` equally available |
| 4 | Predictable | 10 | 3 | PHP's loose-truthiness and dynamic heritage leak in | 5 | Regular grammar, no sigils, exhaustive `match` | 4 | Predictable, except context-escape rules must be learned |
| 5 | Familiar | 5 | 5 | A WP dev recognizes every token on sight | 3 | Familiar to TS/Rust devs, foreign to typical WP devs | 3 | Familiar bodies, unfamiliar declarative surface |
| 6 | Readability | 15 | 3 | Readable if you already know PHP; `$` adds noise for others | 4 | Very readable; `key = value` slightly mechanical | 5 | Highest two-second-test scores across scenarios 1–5 |
| 7 | Consistency | 15 | 3 | Attributes, `;`, `->`, `::`, `foreach` — many parallel idioms | 5 | One separator rule, one access operator, one loop form | 4 | Two idioms (`key: value` + instruction blocks) used consistently |
| 8 | Safety | 15 | 4 | Four POST constructs visible; `unsafe` explicit; escapes manual | 4 | Four constructs visible; `unsafe` explicit; escapes explicit | 5 | Deny-default + context-escape default with visible `raw()` opt-out |
| 9 | Performance | 10 | 4 | Surface-neutral — no syntax forces runtime overhead | 4 | Surface-neutral — measured at codegen (Phase 7) | 4 | Surface-neutral — measured at codegen (Phase 7) |
| 10 | Compilability | 5 | 3 | Attributes + PHP dynamic features add parser work | 5 | Most regular grammar — easiest to specify | 4 | Regular, but container + block forms need more grammar |
| | **Weighted total** | **100** | | **65** | | **83** | | **89** |

**Totals: C = 89 · B = 83 · A = 65** (max 100)

---

## 7. Recommendation (honest, with falsifying evidence)

**Recommendation: adopt Style C (Hybrid Natural) as the base, borrowing deliberately from B (grammar regularity, `const`/`let`, `match` where exhaustiveness matters) and from A (attribute syntax *only* if the owner prefers it over `key: value`, WP-native naming which all styles already share).**

The margin over B is **6 points** — real but not overwhelming, and it rests on criteria 1, 2, and 6 (Natural, Structured, Readability), which are the philosophy's top priorities. A loses primarily on *Structured* and *Natural*, not on power or safety.

**This recommendation would change if any of the following evidence appears:**

1. **Usability testing** — WP developers (especially the "Plugin Builder" persona) onboarding on C are *slower* than on A/B in a controlled task test. We have **no empirical data yet**; this document is expert judgment only.
2. **Weight changes** — if the owner re-weights *Familiar* above *Natural* (arguing adoption speed beats elegance), A's 65 rises and C's lead narrows; if *Consistency* dominates, B (83) can overtake C.
3. **D-03 = "TypeScript-first"** — if the first release targets JS/TS output, B's JS-familiarity (Axis C naming, `key = value`) gains weight not modeled here.
4. **Container friction** — if multi-file, multi-block real projects make the required `plugin { }` (C) cumbersome, C drops to optional and part of its *Structured* advantage disappears.
5. **Attribute preference** — if the owner judges PHP 8 attribute familiarity (`#[Permission]`) more valuable than instruction-style `permission:`, Axis A shifts toward A's form and C's readability margin shrinks.

---

## 8. Decisions the Owner Must Make

| # | Decision | Options | Evidence needed / notes |
|---|----------|---------|--------------------------|
| **D-1** | Approve `01-language-philosophy.md` v0.2 | approve / revise | **Gates everything** — 2.2 cannot start until this passes |
| **D-2** | Base style | **C** (recommended, 89) · B (83) · A (65) · hybrid | §6 scores; revise weights if priorities differ |
| **D-3** | WPX API naming convention | `snake_case` (A, C) · `camelCase` (B) | WP/PHP symbols stay untouched either way (OQ-1 resolved) |
| **D-4** | Declaration surface | attributes `#[…]` (A) · `key = value` (B) · `key: value` (C) | Axis A — may be mixed with a chosen base |
| **D-5** | Container | required `plugin { }` (C) · module files (B) · free files (A) | Axis D — affects whole-plugin overview vs flexibility |
| **D-6** | Variable sigil | drop `$` (B, C) · keep `$` (A) | Decide from Scenario 8, not assertion |
| **D-7** | Function keyword | `fn` (B, C) · `function` (A) | Decide from whole-language feel (held per review) |
| **D-8** | Error model | `Result` + `?` (C) · `Result` + `match` (B) · exceptions → `WP_Error` (A) | All map `failure` → `WP_Error` at the REST boundary |
| **D-9** | Model default storage | `table` · `post_meta` · require explicit always | §4.3 defines the relationship; Q1 still open |
| **D-10** | Approve `decimal` = string + bcmath | yes / no | §4.1 — float rejected for money |
| **D-11** | Approve deny-by-default `E-WPX201` | yes / revise | §4.4 — `permission: public` is the explicit opt-in |
| **D-12** | Confirm D-03 direction (PHP-only vs +TS first release) | PHP only · PHP + TS | Affects Scenario 10 weighting (see §7.3) |

---

## 9. Document Acceptance Status

| Item | Status |
|------|--------|
| Style A rewritten as a genuine PHP-inspired style (attributes, `->`, `::`, exceptions, `list<T>`) | ✅ |
| Styles differ meaningfully in every scenario (11 scenarios × 3 styles) | ✅ |
| Four independent axes defined and compared (declaration, body, naming, container) | ✅ |
| Scoring criteria/weights/scale defined **before** scoring, from 01 §1 + §3, incl. Safety + Performance | ✅ |
| One-line justification per score | ✅ |
| Five missing scenarios added (POST security split, locals/loops/null/errors, unsafe interop, Gutenberg, escaping) | ✅ |
| No bare implicit field references; explicit `Student.balance` + `Order::desc`/`desc` directions | ✅ |
| OQ-1 resolved: no automatic renaming; `register_post_type` everywhere | ✅ |
| Deny-by-default endpoint error shown; realistic capabilities; pagination; `balance` private | ✅ |
| Model layer used consistently; `wpdb` only in `unsafe` with prefix + prepare | ✅ |
| Enrollment atomic + transaction compilation stated; `Result<T>` defined → `WP_Error` | ✅ |
| `decimal` → string + bcmath stated | ✅ |
| REST namespace/version source stated | ✅ |
| `model` vs `register_post_type` relationship stated (feeds Q1) | ✅ |
| Full container examples for all three styles + header metadata + multi-file | ✅ |
| Title = "2.2 Syntax Exploration", version 0.2 | ✅ |
| **Base style selected** | ❌ **not done — deliberately** |
| **`01-language-philosophy.md` v0.2 approved** | ❌ **not done — gates 2.2** |
| Milestone 2.2 marked started | ❌ **not until 01 is approved** |

---

*Next: owner approves 01 → makes decisions D-1…D-12 → milestone 2.2 (Syntax Design) begins with a chosen base style.*

*See also: [01-language-philosophy.md](01-language-philosophy.md) · [../../PROGRESS.md](../../PROGRESS.md) · [../../ROADMAP.md](../../ROADMAP.md)*
