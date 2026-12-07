# WPX Language Design — 2.3 Type System

**Version:** 0.1 (Draft for Review)
**Phase:** 2 — Language Research & Design
**Status:** 🔨 Draft — awaiting review
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved) · `02-syntax-exploration.md` v0.4 (evidence) · `03-syntax-design.md` v0.3 (approved — locks `find`/`Result`/decimal-operator/`==` decisions this document must stay consistent with)

> **What this document decides:** the static type system — type set, inference and annotation rules, nullability and narrowing, equality and truthiness, coercion and numeric semantics, generics, constructors/visibility/interfaces, class-vs-model guidance, and the match rules — resolving the items 03 deferred to 2.3 (03 §1, §8) and closing the type half of **D-05** (module architecture remains for 2.4).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Specify WPX's static type system completely enough that every expression in the approved 03 examples type-checks by hand, with every type-semantic decision (expensive: nullability, equality, coercion, truthiness) locked and every open question either decided or honestly deferred. |
| **Deliverables** | This document · decision log D-14…D-29 with whole-example rationale · type rules (set, inference, nullability, equality, coercion, generics, classes) · hand type-checks of the 03 capstone and reference examples · constraint audit · deferral list |
| **Dependencies** | ✅ 01 v0.3 (traits, constraints, §7 process) · ✅ 02 v0.4 (evidence: annotated signatures, default params, generics in use) · ✅ **03 v0.3 (approved)** — `find(): T?`, `Result<T>` + `?`, decimal operators/scale, strict `==`, endpoint return rule · **produces:** input for 2.4 (visibility/`pub`), 2.5 (whitelist signatures, boundary typing), 3.1 (grammar), 3.5 (compilation) |
| **Acceptance criteria** | ① every type-semantic question deferred by 01/02/03 is decided or listed with a destination ② all decisions D-14…D-29 have whole-example rationale ③ every expression in 03's examples type-checks under these rules (§4 hand traces) ④ no decision contradicts a 03 lock (find/Result/decimal/`==`) ⑤ expensive decisions marked, cheap ones marked ⑥ honest deferral list |
| **Testing** | Hand type-checking of 03 §3.3–§4.7 examples + capstone (§4) · constraint audit (01 §7 step 3) · traceability to 01/02/03 evidence, new items flagged · review cycle (same standard as 01/02/03) |

---

## 1. Scope: What This Document Decides vs. Defers

**Decides now:**

- The type set and literal types (§3.1)
- Inference and annotation rules (§3.2)
- Nullability `T?` and flow narrowing (§3.3)
- Equality and truthiness — the `==` semantics 03 deferred (§3.4)
- Coercion policy and numeric semantics (`int`/`decimal`, `/`, division by zero) (§3.5)
- Generics: which types are generic, user generics (§3.6)
- Constructors, visibility, inheritance/interfaces (§3.7)
- `class` vs `model` guidance (§3.8)
- `match` exhaustiveness rules (§3.9)
- Conversion intrinsics and the internal `any` (§3.10)
- The frozen v0.1 core method set (§3.11)

**Defers** (destinations in §7):

| Topic | Goes to |
|-------|---------|
| Variance rules for `list`/`map`/`Result`, user-defined generics, union types beyond `T?` | post-v0.1 language evolution (reviewed decision) |
| String interpolation | 3.1 Formal Grammar |
| Whitelist entry signatures (`get_option(string): string?`) and interop boundary typing | 2.5 Native Interoperability |
| Partial-row semantics (`select` field subsets — reading an unloaded field) | 3.5 Compilation Rules + Phase 6.4 |
| Query evaluation strategy (eager vs lazy — types are unaffected) | 3.5 Compilation Rules |
| Full standard-library growth beyond the frozen §3.11 set | post-v0.1 language evolution |
| `datetime` arithmetic (durations, intervals) | Phase 6 |
| Structural (duck) typing, reflection, runtime type checks | not planned for v0.1 |

---

## 2. Decision Log — D-14 … D-29

Each decision: **chosen option** · **rationale from whole examples** · **evidence pointer**.

| ID | Decision | Chosen | Evidence |
|----|----------|--------|----------|
| D-14 | Checking model | **static, compile-time; no dynamic user surface** | §3.2 |
| D-15 | Annotation rules | **params typed · `fn` return required · `let`/`const` infer · exact match** | §3.2 |
| D-16 | Type set | **int, string, bool, decimal, datetime, email, list, map, T?, Result, void + instance types — no `float`** | §3.1 |
| D-17 | Coercion | **none implicit except `int → decimal`; explicit conversion intrinsics** | §3.5 |
| D-18 | Numeric semantics | **int ops stay int (`/` truncates); decimal ops per 03 §3.6d; div-by-zero = E-WPX232** | §3.5 |
| D-19 | Nullability | **`T?` + flow narrowing on `== null`; no implicit unwrap — E-WPX231** | §3.3 |
| D-20 | Truthiness | **none — conditions require `bool`** | §3.4 |
| D-21 | Equality | **same-type only (E-WPX230); decimal numeric; list/map structural; `T?` vs `null`** | §3.4 |
| D-22 | Generics | **`Result<T>`, `list<T>`, `map<K,V>` only; user generics post-v0.1** | §3.6 |
| D-23 | Optional parameters | **constant-literal defaults; no required-after-optional** | §3.6 |
| D-24 | Constructors & visibility | **field order = constructor order; `pub` exports; default file-private** | §3.7 |
| D-25 | Inheritance & interfaces | **no subclassing (classes final); nominal interfaces, multiple `implements`, no state** | §3.7 |
| D-26 | class vs model | **model = storage + invariants; class = in-memory; never both** | §3.8 |
| D-27 | datetime & email | **datetime immutable + comparison only; email = validated refinement of string** | §3.1 |
| D-28 | match exhaustiveness | **`_` required unless arms cover the subject's value set (`bool`, `Result`) — E-WPX233** | §3.9, §4.4 |
| D-29 | Core methods | **frozen v0.1 set (§3.11); growth is post-v0.1** | §3.11 |

### 2.1 The expensive decisions here (project rule applied)

| Class | Decisions | Reversibility |
|-------|-----------|---------------|
| **Expensive (semantics)** | D-16 type set (no `float` — 03 D-10 depends on it) · D-17/D-18 coercion + numeric rules (change = rewrite arithmetic in every program) · D-19 nullability (`find(): T?` is a 03 lock; unwrap rules shape every function) · D-20 no-truthiness (relaxing later is additive; tightening would break programs) · D-21 equality (`==` meaning is load-bearing for security checks like `hash_equals`-style comparisons) · D-25 no-inheritance (adding `extends` later is additive; removing it breaks) | **Locked** |
| **Cheap (surface)** | D-15 annotation strictness (a formatter can add/remove annotations) · D-23 optional-param form · D-24 `pub` keyword spelling · D-29 method names | **Migratable** |

---

## 3. Type System Specification

> Every rule below is exercised against real code in §4. Where a rule is **new vs evidence** (not present in 01/02/03), it is flagged — traceability per 01 §7.

### 3.1 The type set and literals (D-16, D-27)

| Category | Types | Literal / construction |
|---|---|---|
| Primitives (value semantics) | `int` · `string` · `bool` | `42` · `"text"` · `true` / `false` |
| Money / fractional | `decimal` — written `decimal(p,s)` in models, **bare `decimal` in signatures = scale-polymorphic** | `1.5` (bare decimal literal, scale 1) · `decimal("0")` intrinsic (scale 0) |
| Temporal | `datetime` (immutable) | `datetime("2026-01-01")` intrinsic · `auto: now` in models |
| Refined text | `email` | produced by `validate`/`params` annotations; literal strings are `string` |
| Collections (reference semantics) | `list<T>` · `map<K, V>` | `[1, 2, 3]` → `list<int>` · `{ student: x, course: y }` → `map<string, V>` (identifier keys become strings) |
| Nullability | `T?` (exactly one level: `int?`, `Student?`, `list<int>?` — no `T??`) | `null` |
| Results | `Result<T>` (03 §3.5 lock) | `success(v)` · `failure(code, msg)` |
| Functions | `void` (no value) | — |
| Instances | class types (`Invoice`), model types (`Student`), interface types | `Invoice(…)` · `Student.find(id)` |

**No `float` — ever (D-16).** 02 §4.2 and 03 D-10 reject float for money; carrying a second fractional type would reintroduce the exact trap the decimal decision removed. Fractional math is `decimal`; integer math is `int`; anything else is `unsafe php`. *(Flagged: "no float" is new as a stated rule; the float rejection for money is 02-evidenced.)*

**`email` is a refinement of `string` (D-27):** an `email` flows **into** any `string` position without ceremony (safe direction); `string → email` requires validation (`validate` block, `params` annotation, or the `email()` intrinsic). This is the one subtyping relation in v0.1 — everything else is nominal. *(Flagged: refinement relation is new.)*

**`datetime` is immutable and comparison-only (D-27):** `< > <= >= ==` work (via a `WPX\DateTime` comparison helper, same pattern as `WPX\Decimal`); date arithmetic (add days, diffs) is deferred to Phase 6 — no half-designed operations in v0.1.

### 3.2 Inference and annotation rules (D-14, D-15)

- **All checking is compile-time** (D-14). There is no `dynamic`, no runtime type checks, no casts. Interop values cross the boundary with declared whitelist signatures (§3.5 note; full treatment in 2.5).
- **Parameters are always typed.** Every `fn` parameter has `name: Type` — evidence: *every* function in 02 (Scenarios 2/6/8/9/11) and 03 annotates all parameters.
- **Return type is required on `fn`** — `: Type`, or `: void` omitted only when there is no return value. Evidence: same — 02's `fn top_students(min: decimal, limit: int): list<Student>`, `fn enroll(…): Result<Enrollment>`; 03's capstone. Rationale: a signature is the contract readers check first (S-4: auditable at a glance); inference would hide it.
- **`let`/`const` infer** from the initializer; an annotation may be added but must **match exactly** — no widening, no narrowing, no implicit conversion at the annotation boundary (D-17 governs conversions).
- **Expression types are compositional** — every expression's type follows from its parts; the interesting cases are §3.3–§3.6.

### 3.3 Nullability and narrowing (D-19)

- `T?` means "value or `null`". `find()` returns `T?` (03 §3.5 lock); `find_or_fail()` returns `Result<T>`.
- **Using a `T?` where `T` is required is a compile error — `E-WPX231`** (passing to a `T` parameter, accessing a member, assigning to a `T` variable). There is no implicit unwrap and no truthiness shortcut.
- **Flow narrowing:** a `T?` variable is treated as `T` where the compiler can see a guard:

```rust
fn student_name(student_id: int): string? {
    let student = Student.find(student_id)     // Student?
    if student == null {
        return null                            // guard exits this branch
    }
    return student.name                        // narrowed to Student ✓ (03 §3.5 example)
}
```

  Rules: narrowing holds (i) in the `else` branch of `if x == null { … }`, and (ii) for the remainder of the enclosing block after a guard branch that **exits** (return/`?`/continue/break). It does **not** propagate across function calls or into closures (a call may reassign — no hidden aliasing assumptions). *(Flagged: flow narrowing is new — 03 assumed it; this document defines it.)*
- `Result` unwrapping is separate and already locked (03 §3.6b): `?` in legal contexts, `match` elsewhere — this document adds no new unwrap form.

### 3.4 Equality and truthiness (D-20, D-21 — the `==` semantics 03 deferred)

**Truthiness: there is none (D-20).** `if`, `while`, `for`-guards, and `match` subjects-in-conditions require `bool`. `!`, `&&`, `||` operate on `bool` only.

```rust
if student.balance < course.fee { … }      // bool ✓
if name != "" { … }                        // explicit — `if name` is E-WPX230
while attempts < MAX_PAGE { … }            // bool ✓
```

**Rationale (whole-example):** every condition in 01/02/03 is already a comparison (verified — no bare-identifier conditions exist in the evidence), so the strict rule costs **nothing** in existing style while deleting PHP's classic `if ("0")` / `if ("false")` traps. Predictable is ranked tradeoff #3 in 01 §3 ("no surprising automatic operations"). **Direction matters:** allowing truthiness later is additive (old code stays valid); *removing* it later would break programs — so v0.1 locks the strict side. *(Flagged: "no truthiness" is new as a stated rule; zero cost to evidence shown.)*

**Equality (D-21):**

| Operands | Rule |
|---|---|
| same primitive type (`int`/`string`/`bool`) | value equality |
| `decimal` × `decimal` | **numeric, scale-insensitive** — `1.0 == 1.00` is `true` (03 §3.6d lock) |
| `T?` vs `null` | always allowed (the narrowing test) |
| `list` × same `list` | **structural**: same length, element-wise `==` |
| `map` × same `map` | **structural**: same keys, values `==` |
| `datetime` × same `datetime` | instant equality |
| class/model instances | **identity** (`Student.find(1) == Student.find(1)` compares references — models are rows in motion) |
| **different types** (e.g. `int` vs `string`) | **compile error — `E-WPX230`**, *not* `false` |

**Rationale:** PHP's cross-type `==` (`"abc" == 0` is `true`) is the single most bug-prone rule in the host language; a wrong-type comparison in WPX is a *build* failure with a message, which is exactly the "never claim to prove what the runtime can change — but do prove what you statically can" posture (01 C1/S-4). Comparing unrelated types is always a programmer error, so erroring is safe. *(Flagged: cross-type-as-error is new; decimal equality was locked in 03.)*

### 3.5 Coercion and numeric semantics (D-17, D-18)

**One implicit conversion: `int → decimal` (D-17).** It is lossless, and mixed money code (`balance + 1`) must not require ceremony. Every other conversion is an explicit intrinsic: `int(x)`, `string(x)`, `decimal(x)`, `bool` has no conversion (see below).

```rust
let total: decimal = student.balance + 1        // int 1 → decimal ✓ (widening)
let bad = student.name + 1                      // E-WPX230 — hint: string(1) or interpolation (3.1)
let n = int("42")                               // explicit
```

- **`+` overloads:** `int+int→int`, `decimal+decimal→decimal` (03 §3.6d), `string+string→string` (03 §3.2). Mixed operands → `E-WPX230` with a conversion hint. No other operator is overloaded across types.
- **`/` on `int` yields `int`, truncating toward zero** (D-18): `7 / 2` is `3`. *Named difference:* this matches PHP's int division and is documented as such; money must use `decimal`, where `/` follows 03 §3.6d scale/rounding rules. Rationale: making `int / int` return `decimal` would silently change the type of the most common arithmetic in loops and counters (predictability cuts both ways).
- **Division by zero — `E-WPX232`:** compile error when both operands are constants (`1 / 0`); otherwise a **runtime failure** raised by the generated code at the arithmetic site. Its propagation behavior (Result contexts → `failure("division_by_zero")`; REST boundary → 500; hooks → logged) is specified in **3.5 Compilation Rules** — the code is reserved here so the design is complete. *(Flagged: behavior-at-boundary detail deferred with destination.)*
- **Overflow:** `int` is PHP `int` (64-bit on supported hosts); overflow behavior is PHP's — documented, not wrapped. No silent promotion to `decimal`.

**Interop note (feeds 2.5):** whitelisted symbols carry **signatures in the whitelist files** — `wp-core-symbols.txt` entries look like `get_option(string): string?`, `current_user_can(string): bool`; `php-core-symbols.txt` like `strlen(string): int`. This is how `get_option("blogdescription")` (03 §4.7) types as `string?` and `strlen(text)` as `int` without `unsafe`. Unknown symbols stay `E-WPX211` warnings (03 D-13). *(Flagged: signatures-in-whitelist is new; the whitelist mechanism itself is 02 §4.5.)*

### 3.6 Generics and optional parameters (D-22, D-23)

- **Three generic types exist in v0.1:** `Result<T>`, `list<T>`, `map<K, V>` (D-22). Evidence: 02 uses all three (`Result<Enrollment>`, `list<Student>`, `map<string, decimal>`). **User-defined generics are post-v0.1** — no `class Box<T>` until a real use case is reviewed (§7).
- Type arguments are invariant for now; **variance rules are post-v0.1** (deferred with generics — declaring them early with no user generics to exercise them would be speculation).
- **Optional parameters (D-23):** `fn f(page: int = 1, per_page: int = 20)`. Defaults must be **constant literals** (no side effects, no evaluation order questions); a required parameter may not follow an optional one (callers would have to name arguments — and there are none, 03 §3.2). Evidence: 02's `params: { page: int = 1 }` shows default-carrying declarations are already part of the style. *(Flagged: function-level defaults are new — only `params`/`attributes` defaults exist in evidence.)*

### 3.7 Constructors, visibility, inheritance, interfaces (D-24, D-25)

**Constructors:** a class's fields **are** its constructor — construction is positional in **field-declaration order**:

```rust
class Point {
    let x: int
    let y: int
    let label: string = "p"          // defaulted field → optional at construction
}

let a = Point(1, 2)                  // label defaults to "p"
let b = Point(1, 2, "origin")        // all fields, declaration order
```

- No separate `init`/`constructor` keyword, no overloads, no named arguments (03 §3.2) — one construction form, order visible in the declaration.
- Fields with `{ default: … }`-style constants are optional; fields without are required. (Model fields follow the 03 §4.2 rules — `default:`/`auto:` — this is the class-side analogue.)

**Visibility (D-24):** every member is **file-private by default**; `pub` exports it to importers (02 §4.9 `import`). Files without `import` see nothing extra — a plugin's internals are private until declared otherwise. *(Flagged: `pub`/file-private is new — 03 deferred it here; evidence only shows cross-file `import`.)*

**Inheritance: none (D-25).** Classes and models are **final** — no `extends`, no `open`. Composition is the mechanism (`Invoice` holds a `decimal`, `StudentManager` composes functions). Rationale: WPX has no evidence of a use case (01/02/03 never show subclassing), and inheritance would interact with model persistence (what does it mean to inherit a table?) — the interaction would be a *designed* system with no driving example, exactly what 01 §7 warns against. Adding `extends` later is additive; the cost of never having it is one `implements` + composition pattern. *(Flagged: no-inheritance is new as a stated rule.)*

**Interfaces (D-25):** nominal contracts — `interface Payable { fn amount_due(): decimal }` + `class Invoice implements Payable`. Multiple `implements` allowed; interfaces have **no fields, no state, no default methods** — method signatures only, checked at compile time. Models may `implements` interfaces (a storage type can satisfy a contract); models may not be `implements`-ed *by* classes as a substitute for their own contract — every `implements` names an interface, never a class.

### 3.8 class vs model guidance (D-26 — 03 §8 item)

| | `model` | `class` |
|---|---|---|
| Purpose | persisted data with a storage declaration | in-memory behavior and values |
| Requires | `storage: table` / `storage: post_meta` (+ `post_type:` pairing) | none |
| Instances come from | `find`, `find_or_fail`, `create`, query chains | `ClassName(…)` |
| May declare | fields (matching its storage schema) + `{ validate }`/`{ default }`/`{ auto }` + storage keys + **business methods** (e.g. 03 §7 `course.is_full()`) | fields, methods, `implements` |
| Lifecycle | rows (activation/dbDelta/uninstall per 03 §4.2) | garbage-collected objects |
| Rule | **never both**: a type is declared as a `model` **or** a `class`, never a `class` that also declares `storage:` | |

**Rule of thumb (carried from 03 §3.3, now official):** *if it has a `storage:` line, it is a `model`; everything else is a `class`.* A `class` never generates SQL; a `model` is always reachable through the persistence API.

### 3.9 `match` rules (D-28)

- Subject is any type with `==` (§3.4).
- **Patterns:** literals of the subject type, and `_`. No destructuring, no ranges, no guards in v0.1 (each would be a designed feature with no evidence — post-v0.1 if a use case appears).
- **Exhaustiveness:** `_` is **required** unless the arms already cover the subject's full value set — the compiler knows that set for `bool` (`true`/`false`) and `Result` (`success`/`failure`); every other subject (strings, ints, instances…) can take unbounded values and needs `_`. Missing `_` where required = **`E-WPX233`**. Rationale: without a provable value set the compiler cannot certify safety, and 01 C1 does not allow "probably exhaustive." *(Amended during the §4.4 hand trace — the hook example's `match` on `Result` legitimately has no `_`.)*
- **Arm typing** (completing 03 §3.4): in **expression position** all arms must have one type; in **statement position** arms may differ (value discarded) — as used by 03 §4.4's hook example.

### 3.10 Conversion intrinsics and the internal `any` (D-17 support)

| Intrinsic | Type | Notes |
|---|---|---|
| `decimal(v)` | `string\|int → decimal` | scale 0 unless annotated context (03 §3.3) |
| `int(v)` | `string → int` | fails at runtime on non-numeric input — returns `int`, **not** `int?`: callers who need safety validate first (`params`/`validate`); the failure behavior is specified in 3.5 *(flagged: runtime-failure detail deferred with destination)* |
| `string(v)` | `int\|decimal\|bool\|email → string` | decimal → string uses the value's scale (JSON rule in 03 D-10) |
| `datetime(v)` | `string → datetime` | ISO-8601 only; invalid = runtime failure (3.5) |

**`any` exists only inside the compiler (D-14).** `validated()` types as `map<string, any>`; `any` may flow **only** into a `create`/`update` argument or into a position where the expected type is known from the model/validate declaration (context typing). It can never be written in an annotation, bound by an unannotated `let`, returned, or passed to an ordinary function. This keeps `create(validated())` (03 §4.3) type-safe *by construction* while giving users no dynamic escape hatch. `input(name): string?` is an ordinary typed function — its danger is the mass-assignment rule (E-WPX212), not its type. *(Flagged: context typing for `any` is new.)*

### 3.11 The frozen v0.1 core method set (D-29)

| Type | Methods |
|---|---|
| `string` | `length(): int` · `slice(start: int, end: int): string` · `trim(): string` · `lower(): string` · `upper(): string` · `contains(needle: string): bool` · `starts_with(prefix: string): bool` · `split(sep: string): list<string>` |
| `list<T>` | `length(): int` · `get(index: int): T?` · `contains(item: T): bool` · `push(item: T): void` |
| `map<K,V>` | `get(key: K): V?` · `has(key: K): bool` · `keys(): list<K>` · `values(): list<V>` |
| `int` | `to_string(): string` (equivalent to `string(x)`, kept for chain readability) |

- Evidence: `text.length()` / `text.slice(0, max)` are used in 03 §3.2; the rest are the minimal set implied by 01/02/03 examples.
- The set is **frozen for v0.1** — additions are post-v0.1 language evolution, each added with a whole-example justification (01 §7). Sanitizer chains (`trim.strip_tags` in 03 §4.3) are **not** methods — they are the `sanitize` block's declared pipeline, a separate documented grammar.

---

## 4. Hand Type-Checks (acceptance test — 03's examples under these rules)

Every trace below must succeed with **zero** unresolved rules; anything that does not is a defect in this document.

**4.1 `student_name` (03 §3.5):**

```rust
fn student_name(student_id: int): string? {        // params typed ✓ D-15, return required ✓
    let student = Student.find(student_id)         // find: (int) → Student?  (03 §3.5) → student: Student?
    if student == null {                           // T? vs null ✓ D-21; condition: bool ✓ D-20
        return null                                // return string? — null allowed ✓ D-19
    }
    return student.name                            // narrowed to Student ✓ D-19 → string ✓ matches string?
}
```
**Result: type-checks.** ✅

**4.2 `enroll` (03 §7):**

```rust
fn enroll(student_id: int, course_id: int): Result<Enrollment> {
    transaction {
        let student = Student.lock(student_id)?     // lock → Result<Student>; '?' legal: fn returns Result ✓ 03 §3.6b
        let course = Course.find_or_fail(course_id)?// find_or_fail → Result<Course> ✓
        if student.balance < course.fee {           // decimal × decimal → bool ✓ D-18/§3.4 (03 §3.6d)
            return failure(...)                     // failure(...) → Result<Enrollment> matches return ✓
        }
        student.balance = student.balance - course.fee  // decimal − decimal → decimal ✓; assignment exact ✓ D-15
        student.save()?                            // Result<void>; '?' legal in Result fn ✓
        Enrollment.create({ student: student.id, course: course.id })?
            // map literal → map<string, int>; create expects map<string, any> (context typing ✓ §3.10)
            // → Result<Enrollment>; consumed by '?' ✓ E-WPX213 clean
    }
    return success(Enrollment.of(student_id, course_id))  // Result<Enrollment> ✓
}
```
**Result: type-checks.** ✅ (also exercises: no named arguments, map literal typing, `?` legality, decimal operators.)

**4.3 Block `render` (03 §4.6):**

```rust
render(attributes) {
    let student = Student.find(attributes.studentId) // attributes.studentId: int (03 declared) → find(int) → Student?
    if student == null { return "" }                 // narrowing guard ✓; "" : string
    return template { div(class: "student-card") { student.name } }  // narrowed Student → string; template : string
}
```
**Result: type-checks.** ✅ (`?` never used here — correct per 03 §3.5; render's return is `string`, not `Result`.)

**4.4 Hook `save_post` (03 §4.4):**

```rust
hook save_post(post_id: int) {
    if get_post_type(post_id) == "student" {         // get_post_type: (int) → string? (whitelist signature §3.5)
        match Student.refresh(post_id) {             // subject: Result<void> — statement position ✓
            success(_) => {},                        // arms may differ in type ✓ D-28 note / 03 §3.4
            failure(e) => { error_log(e.message) },  // error_log: (string) → void-ish; block arm ✓
        }                                            // no '_' needed? subject is Result — not bool → _ required?
    }
}
```
**Defect found by the trace:** under D-28 as written, this `match` (subject `Result`) would need `_`. Two arms already cover `success`/`failure` — the *whole type*. **Refinement adopted:** `_` is required unless the arms **cover the subject's possible values** — for `bool` and for `Result` (exactly `success`/`failure`) the compiler knows the full set; all other subjects need `_`. D-28 amended accordingly (this is why the hand traces exist). ✅ after amendment.

**4.5 GET endpoint (03 §4.3):**

```rust
endpoint GET "/students" {
    permission: capability("edit_posts")            // capability: (string) → permission — construct, §4.3 of 03
    paginate: default 20, max 50                     // binds page: int, per_page: int (clamped) ✓ 03 §4.3
    return Student.where(Student.status == "active") // field ref == literal → query predicate ✓ 03 §4.3
        .select(Student.id, Student.name, Student.email)
        .order(Student.created_at, Order.desc)
        .page(page, per_page)                       // (int, int) ✓
        // chain type: list<Student> (typing rule below) → endpoint return rule: non-Result → 2xx ✓ 03 §4.3
}
```
**Typing rule (stated here because types are this milestone's job):** any query chain rooted at a model `T` (`where/select/order/page/limit/all`) has type **`list<T>`**. Whether evaluation is eager or lazy is a 3.5 detail that does not affect types (§7).

**Result: type-checks.** ✅

**4.6 `Invoice.amount_due` (03 §3.3):** `decimal("0")` → `decimal` scale 0 ✓ (§3.10) — matches bare-`decimal` return (scale-polymorphic) ✓; `self.total` : decimal ✓. **Result: type-checks.** ✅

**Coverage summary:** 6/6 hand traces pass after one amendment (D-28). The 03 capstone requires **no edits** — 2.3 is consistent with the approved locks (acceptance criterion ④).

---

## 5. Constraint Audit (01 §7 step 3 — design-level; claims marked untested)

> Same honesty note as 03 §6: design on paper; nothing executed. Phase 5/7 must confirm.

| Constraint | Design-level check | Verdict |
|------------|--------------------|---------|
| **C1 Safety** | Wrong-type comparisons fail the build (E-WPX230) instead of passing silently · no truthiness → no `if ("0")` class of auth bugs · `T?` never silently unwraps (E-WPX231) · `any` cannot escape the model boundary · no dynamic casts · cross-type coercion deleted except lossless `int→decimal` | ✅ design / ⚠️ untested |
| **C2 Performance** | Types erase completely — zero runtime cost, no type metadata in generated PHP (unlike 03's `Result` class, which is a deliberate, tiny exception); narrowing compiles to nothing | ✅ design / ⚠️ untested |
| **C3 Power (never trapped)** | `unsafe php` exits the type system entirely (03 §4.1) — typed WPX and raw PHP interleave by explicit boundary; whitelist signatures keep interop typed without `unsafe` | ✅ design / ⚠️ untested |
| **C4 Feasibility (veto)** | Every rule is checkable by a straightforward compiler pass (unification on literals/args, flow table for narrowing) — no inference engine, no constraint solver; the trickiest piece (context typing for `any`) is local to `create`/`update` call sites | ✅ design / ⚠️ untested |

---

## 6. Traceability (01 §7 — every decision → evidence, new items flagged)

| Decision / rule | Evidence | New vs 01/02/03? |
|---|---|---|
| Params + returns always annotated (D-15) | 02 Sc. 2/6/8/9/11 signatures; 03 §3.2 | ✅ evidenced |
| `Result<T>`/`list<T>`/`map<K,V>` generics (D-22) | 02 Sc. 6/8 (`Result<Enrollment>`, `map<string, decimal>`) | ✅ evidenced |
| Default-carrying declarations (D-23) | 02 `params: { page: int = 1 }`; 03 `attributes { studentId: int = 0 }` | function-level form **new** (flagged §3.6) |
| No float (D-16) | 02 §4.2 "never float"; 03 D-10 | rule **new**, policy evidenced (flagged §3.1) |
| `find(): T?` + narrowing (D-19) | 03 §3.5 (approved lock) | narrowing rules **new** (flagged §3.3) |
| Decimal numeric equality (D-21) | 03 §3.6d (approved lock) | — |
| Strict conditions / same-type equality (D-20/21) | 01 §3 Predictable; verified: **zero** bare-identifier conditions in 01/02/03 | rules **new** (flagged §3.4) |
| `int / int → int` (D-18) | PHP-familiar; 02 §4.2 keeps money on decimal | **new** (flagged §3.5) |
| No inheritance; nominal interfaces (D-25) | no subclassing anywhere in 01/02/03; 03 §3.3 promised "interfaces in 2.3" | **new** (flagged §3.7) |
| `pub` / file-private (D-24) | 03 §3.3 promised "visibility in 2.3"; 02 §4.9 `import` | **new** (flagged §3.7) |
| class vs model (D-26) | 03 §3.3/§8 rule of thumb; 02 §4.7 | promoted to law |
| `match` exhaustiveness (D-28) | 01 C1 (prove what you statically can); 02 Sc. 8 `match` | refined by §4.4 trace |
| Core methods (D-29) | 03 §3.2 `length()`/`slice()`; set frozen | remainder **new** (flagged §3.11) |
| Whitelist signatures (§3.5) | 02 §4.5 mechanism | signature format **new** (feeds 2.5) |

---

## 7. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| Variance, user-defined generics, union types beyond `T?`, destructuring/range/guard patterns in `match` | post-v0.1 language evolution (reviewed decision each) |
| String interpolation | 3.1 Formal Grammar |
| Whitelist entry signature format; interop boundary typing; WP object types | 2.5 Native Interoperability |
| Partial-row semantics (`select` subsets — reading an unloaded field) | 3.5 Compilation Rules + Phase 6.4 |
| Query evaluation strategy (eager vs lazy; types are `list<T>` regardless) | 3.5 Compilation Rules |
| Runtime-failure behavior for `int()`/`datetime()` conversion failures and `E-WPX232` division-by-zero at boundaries | 3.5 Compilation Rules |
| Standard-library growth beyond §3.11; `datetime` arithmetic | post-v0.1 evolution / Phase 6 |
| Structural typing, reflection, runtime type checks | not planned for v0.1 |
| Module resolution details (2.4 consumes `pub`) | 2.4 Module & Package System |

---

## 8. Acceptance Status (honest) + Citation Verification

| Criterion (from §0) | Status |
|---|---|
| Every type question deferred by 01/02/03 decided or listed with destination (§1, §7) | ✅ |
| D-14…D-29 with whole-example rationale (§2) | ✅ |
| All 03 examples type-check — 6 hand traces, 1 defect found and fixed (D-28 amended) (§4) | ✅ |
| No contradiction with 03 locks (find/Result/decimal/`==`) — 03 needed **no edits** (§4) | ✅ |
| Expensive vs cheap marked (§2.1) | ✅ |
| Constraint audit C1–C4 design-level, untested marked (§5) | ✅ |
| Traceability with new items flagged (§6) | ✅ |
| Deferral list with destinations (§7) | ✅ |
| **Citation spot-checks vs governing docs** | ✅ — below |
| **Reviewed and approved by owner** | ❌ not yet |
| Milestone 2.3 marked complete | ❌ not until approval |

**Citation spot-checks (this document's claims about 01/02/03):**

| Claim | Check | Result |
|---|---|---|
| "Predictable is ranked tradeoff #3, 'no surprising automatic operations'" | 01 §3 ranked table + trait definition | ✅ |
| "02 functions always annotate params + return" | 02 Sc. 6 `fn enroll(student_id: int, course_id: int): Result<Enrollment>`, Sc. 8 `fn balance_report(ids: list<int>): Result<map<string, decimal>>` | ✅ |
| "default-carrying declarations exist in evidence" | 02 `params = { page: int = 1 }` | ✅ |
| "zero bare-identifier conditions in 01/02/03" | grep across all three docs for `if <ident> {` / `while <ident> {` — no matches | ✅ |
| 03 locks cited (`find(): T?`, decimal equality, `?` contexts, endpoint return rule) | 03 §3.5/§3.6d/§3.6b/§4.3 (approved v0.3) | ✅ |
| Error codes 230–233 don't collide | 03 §3.5 registry ends at E-WPX220 | ✅ |

---

*Next: review cycle on this document → 2.4 Module & Package System (consumes `pub`/file-private, `import` resolution) → 2.5 Native Interoperability (consumes whitelist signatures).*

*See also: [01-language-philosophy.md](01-language-philosophy.md) · [02-syntax-exploration.md](02-syntax-exploration.md) · [03-syntax-design.md](03-syntax-design.md) · [../../PROGRESS.md](../../PROGRESS.md)*
