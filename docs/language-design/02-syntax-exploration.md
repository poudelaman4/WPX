# WPX Language Design — 0.2 Syntax Exploration

**Version:** 0.1 (Draft for Comparison)
**Phase:** 2 — Language Research & Design (supports 2.2)
**Status:** 🔨 Draft — comparison document, no decisions finalized
**Precedes:** All individual keyword decisions (`$name`, `fn`, `function`, …)

> **Purpose:** Per the review — decide syntax by comparing **complete styles on real WordPress tasks**, not by arguing over isolated keywords. Three styles, six scenarios each, then a comparison and a recommended base.

---

## The Three Styles

| Style | Inspiration | Character |
|-------|-------------|-----------|
| **A — PHP-Inspired** | PHP, classic WordPress | Familiar to every WP developer: `$variables`, `->`, `::`, `function`, semicolons, WP-native naming |
| **B — Modern Language** | TypeScript, Rust, Go | Clean and type-forward: no sigils, `const`/`let`, `?` nullability, camelCase, terse blocks |
| **C — Hybrid Natural** | The review's direction | Declarative "application instructions" (`plugin`, `permission:`, `endpoint GET "…"`) wrapping conventional programming syntax inside |

---

## Scenario 1 — Creating a Model

### Style A — PHP-Inspired

```php
model Student {
    string $name;
    email $email;
    decimal $balance;
}
```

### Style B — Modern

```rust
model Student {
    name: string
    email: email
    balance: decimal
}
```

### Style C — Hybrid Natural

```rust
model Student {
    name: string
    email: email
    balance: decimal
}
```

> **Note:** A and B/C converge here because the v0.1 model syntax was already approved as clean. Style A adds PHP's `$` + type-first ordering; B and C differ only in surrounding context (see Scenario 6 container).

---

## Scenario 2 — Creating a REST API Endpoint

### Style A — PHP-Inspired

```php
endpoint GET "/students" {
    permission = capability("read");

    return Student::all();
}
```

### Style B — Modern

```rust
endpoint GET "/students" {
    permission = capability("read")
    return Student.all()
}
```

### Style C — Hybrid Natural

```rust
endpoint GET "/students" {
    permission: capability("read")

    return Student.all()
}
```

> **Observation:** The three are near-identical — evidence that `endpoint` + HTTP verb + path is the *right* shape regardless of style. Differences: `=` vs `:` for the permission field, and `::` vs `.` for static access.

---

## Scenario 3 — Registering a WordPress Hook

### Style A — PHP-Inspired

```php
hook init {
    register_post_type("student");
}
```

### Style B — Modern

```rust
hook init {
    registerPostType("student")
}
```

### Style C — Hybrid Natural

```rust
hook init {
    registerPostType("student")
}
```

> **Observation:** Another convergence. The only real choice is **naming convention of called functions**: `register_post_type` (WordPress-native, A) vs `registerPostType` (JS-flavored, B/C). This matters more than keywords — see §Comparison.

---

## Scenario 4 — Database Operations

### Style A — PHP-Inspired

```php
function getStudentsWithBalance(decimal $min): array {
    return Student::where("balance >", $min)
        ->orderBy("balance", "desc")
        ->get();
}

function updateBalance(Student $student, decimal $amount): void {
    $wpdb->update("students",
        ["balance" => $amount],
        ["id" => $student->id]
    );
}
```

### Style B — Modern

```rust
fn getStudentsWithBalance(min: decimal): list<Student> {
    return Student.where(balance > min)
        .orderBy(balance, desc)
        .get()
}

fn updateBalance(student: Student, amount: decimal): void {
    wpdb.update("students",
        { balance: amount },
        { id: student.id }
    )
}
```

### Style C — Hybrid Natural

```rust
fn getStudentsWithBalance(min: decimal): list<Student> {
    return Student.where(balance > min)
        .orderBy(balance: desc)
        .get()
}

fn updateBalance(student: Student, amount: decimal) {
    wpdb.update("students")
        .set(balance: amount)
        .where(id: student.id)
}
```

> **Observation:** Style C's fluent `.set().where()` reads closest to natural English. All three keep queries **prepared by default** (Rule S-1) — raw SQL would require visible `unsafe`.

---

## Scenario 5 — Building a Custom Admin Page

### Style A — PHP-Inspired

```php
adminPage "students" {
    title = "Students";
    capability = "read";
    menu { label: "Students"; position: 20; icon: "dashicons-groups"; }

    content {
        table(Student::all())
            .column("name")
            .column("email")
            .column("balance");
    }
}
```

### Style B — Modern

```rust
adminPage "students" {
    title = "Students"
    permission = capability("read")
    menu { label: "Students", position: 20, icon: "dashicons-groups" }

    content {
        table(Student.all())
            .column(name)
            .column(email)
            .column(balance)
    }
}
```

### Style C — Hybrid Natural

```rust
adminPage "students" {
    title: "Students"
    permission: capability("read")

    menu {
        label: "Students"
        position: 20
        icon: "dashicons-groups"
    }

    content {
        table of Student.all()
        columns: name, email, balance
    }
}
```

> **Observation:** C's `table of …` / `columns:` reads most like instructions; A/B use method-chaining. C trades a little token economy for comprehension.

---

## Scenario 6 — Complex Business Logic

### Style A — PHP-Inspired

```php
function enroll(Student $student, Course $course): Result {
    if ($student->balance < $course->fee) {
        return Result::error("Insufficient balance.");
    }
    if ($course->isFull()) {
        return Result::error("Course is full.");
    }

    $student->balance = $student->balance - $course->fee;
    $student->save();

    Enrollment::create([
        "student" => $student->id,
        "course"  => $course->id,
    ]);

    return Result::ok("Enrolled.");
}
```

### Style B — Modern

```rust
fn enroll(student: Student, course: Course): Result {
    if student.balance < course.fee {
        return error("Insufficient balance.")
    }
    if course.isFull() {
        return error("Course is full.")
    }

    student.balance = student.balance - course.fee
    student.save()

    Enrollment.create({
        student: student.id,
        course: course.id,
    })

    return ok("Enrolled.")
}
```

### Style C — Hybrid Natural

```rust
fn enroll(student: Student, course: Course): EnrollmentResult {
    if student.balance < course.fee {
        return failure("Insufficient balance.")
    }
    if course.isFull() {
        return failure("Course is full.")
    }

    student.balance = student.balance - course.fee
    student.save()

    Enrollment.create(student: student.id, course: course.id)

    return success("Enrolled.")
}
```

> **Observation — important:** In imperative logic, all three styles are nearly interchangeable. **The style war is won or lost in the declarative surface (Scenarios 1–5), not inside function bodies.**

---

## The Container Question (the review's key structural idea)

The review proposed wrapping the application in a `plugin` block. How each style handles it:

### Style A — PHP-Inspired: free-form files (WordPress convention)

```php
// students/plugin.wpx — no container, files loaded like WP loads PHP
```

### Style B — Modern: module files

```rust
// students/mod.wpx
module students
export model Student { … }
```

### Style C — Hybrid Natural: application container

```rust
plugin StudentManager {

    model Student { name: string, email: email, balance: decimal }

    endpoint GET "/students" {
        permission: capability("read")
        return Student.all()
    }

    hook init {
        registerPostType("student")
    }
}
```

> **Assessment:** The container gives WPX a **predictable whole-program structure** (traits: *Structured*, *Predictable*) and gives the compiler an obvious WPIR root. WordPress developers get a map of the plugin in one screen.

---

## Comparison Matrix

Scores: ●●● excellent · ●● good · ● acceptable · ○ weak

| Criterion (priority order) | A: PHP-Inspired | B: Modern | C: Hybrid Natural |
|---|:---:|:---:|:---:|
| **1. Readability / two-second test** | ●● | ●● | ●●● |
| **2. Consistency across constructs** | ●● | ●●● | ●● |
| **3. Reads like app instructions** | ● | ●● | ●●● |
| **4. Maps to WP concepts clearly** | ●●● | ●● | ●●● |
| **5. Familiarity to WP/PHP devs** | ●●● | ● | ●● |
| **6. Familiarity to JS/TS devs** | ● | ●●● | ●● |
| **7. Safety visibility (unsafe marking)** | ●● | ●● | ●●● |
| **8. Room for advanced power** | ●●● | ●● | ●● |
| **9. Predictability / no surprises** | ●● | ●● | ●● |
| — (last) compilability ease | ●● | ●●● | ●● |

---

## Findings

1. **Function bodies barely differ.** Any style works for imperative logic — so we should optimize for the declarative surface where WordPress life actually happens.
2. **`endpoint GET "/path" { }` is a keeper** — all three agree; it's naturally readable.
3. **The real fork is naming convention:** `register_post_type` (WP-native, A) vs `registerPostType` (JS-style, B/C). WordPress APIs are snake_case; JS is camelCase. This needs a deliberate rule (see Open Question OQ-1).
4. **The `plugin { }` container** (C) best serves *Structured + Predictable* and gives beginners "the whole plugin on one page."
5. **Style C reads most like instructions** — matching the review's Reader-First principle — but is the least "PHP-familiar."
6. **No style wins on familiarity for everyone.** C's compromise: conventional syntax *inside* functions (familiar), declarative *outside* (natural).

---

## Recommendation: **Base = Style C, with targeted borrowing**

| Borrow from | Element |
|-------------|---------|
| **From A** | `Result::error`-style explicit results optional; WordPress-native function names (OQ-1); `->` for instance access *if* C drops it |
| **From B** | No `$` sigils, `list<T>` return types, `?` nullability, `const`/`let` where declarations are needed |
| **From C (keep)** | `plugin` container · `endpoint METHOD "path"` · `permission: capability(...)` · instruction-like declarative blocks · conventional function bodies |

**Why:** C alone maximizes the two highest priorities (readability, instruction-like structure) while B's modernity and A's familiarity are *borrowable* rather than foundational.

---

## Open Questions (for decision in 2.2)

| # | Question | Notes |
|---|----------|-------|
| OQ-1 | **Function naming:** `register_post_type` (WP-native) or `registerPostType` (JS-style)? Hybrid rule (WP API calls keep snake_case; WPX-defined functions camelCase)? | Biggest identity question in the language |
| OQ-2 | **`$` on variables:** keep or drop? (Review suggests holding) | Test with full examples in 2.2 |
| OQ-3 | **`fn` vs `function`:** decide by whole-language feel | Held per review |
| OQ-4 | **`plugin { }` container:** required, optional, or `plugin`/`theme`/`block` variants? | Affects Level 1 simplicity |
| OQ-5 | **What is a `model`?** Table, WP entity, or both? | Review's question — 2.2/2.4 |
| OQ-6 | `::` vs `.` for static access (`Student::all()` vs `Student.all()`) | |

---

## Acceptance Criteria — Syntax Exploration

- [x] Three complete styles defined (A PHP-inspired, B Modern, C Hybrid-Natural)
- [x] Six scenarios each: model, REST API, hook, DB ops, admin page, complex logic
- [x] Container (`plugin` block) compared
- [x] Comparison matrix against the five philosophy traits
- [x] Base-style recommendation: **C with borrowing**
- [ ] Reviewed and a base style selected → unblocks 2.2 finalization

---

*Next: owner selects/revises the base style → 2.2 Syntax Design finalizes vocabulary, naming rules (OQ-1), and full grammar candidates.*

*See also: [01-language-philosophy.md](01-language-philosophy.md) · [../../PROGRESS.md](../../PROGRESS.md)*
