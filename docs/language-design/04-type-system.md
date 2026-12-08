# WPX Language Design — 2.3 Type System

**Version:** 0.3 (Approved)
**Phase:** 2 — Language Research & Design
**Status:** ✅ Approved — governing for records/Query/visibility consumed by 2.4+
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved) · `02-syntax-exploration.md` v0.6 (evidence) · `03-syntax-design.md` v0.3.3 (approved — locks `find`/`Result`/decimal-operator/`==` decisions this document must stay consistent with)

> **Post-approval edits (v0.3, 2.5 review):** adapter names are **ASCII** (`false_to_null`, `wp_error_to_result` — D-54); the `verified` status now requires a **recorded audit** and entries are **generated** from stubs/reflection (§3.5); guards are **nullable-only and non-fatal** (mismatch → `null`); `datetime` parsing accepts **ISO-8601 or WP's `Y-m-d H:i:s`**, with a UTC `Y-m-d H:i:s` boundary form (§3.5, §3.10 — 2.5 D-57); line-number citations replaced by section IDs.

> **What changed in v0.2 (review items 1–N):**
> 1. **Fallible conversions now return `T?`** — `int(string): int?`, `decimal(string): decimal?`, `datetime(string): datetime?`, `email(string): email?`; **literal arguments are parsed at compile time** (so 03's `decimal("0")` stays infallible). Division by zero split into two codes with a stated policy: **E-WPX232** (constant operands, compile) and **E-WPX236** (runtime, checked — boundary behavior defined). Two failure categories stated: **domain failures → `Result`** (D-8), **program errors → checked runtime failure** (documented, never a silent wrong value) (§3.5, §3.10).
> 2. **`any` deleted entirely.** New **record type** (D-31): a `validate` block **synthesizes a record type** from its declarations; `validated()` returns it — so an endpoint reads its own fields in typed form (`validated().name : string`); `create` takes a **record argument** (keys must be model fields with matching types — typo'd keys are compile errors, which is mass-assignment protection at the type level). Heterogeneous literals `{ name: "A", balance: 5 }` are records — the §4.2 trace now genuinely tests mixed types (§3.12).
> 3. **Decimal conflicts resolved.** Every decimal **value carries its scale**; the 03 §3.6d operator rules apply to carried scales; where types are annotated the result scale is compile-time known (03's claim), where a bare `decimal` flows the *rule* is still fixed — only the number travels with the value. **Mixed `int`/`decimal` widening applies to every decimal operator** (`- * / < > ==`, incl. `balance == 0`), not just `+`. D-15 vs D-17 reconciled: widening is the **one subsumption** allowed at annotations, arguments, and returns — `let x: decimal = 1` works. Assignment to `decimal(p,s)` rounds half-up (03 §3.6d restated) (§3.5).
> 4. **Equality respects the subtype and nullability** — `email == string` compares as strings; `T? == T` is allowed (null ≠ any `T`); `decimal == int` via widening. Cross-type otherwise = **E-WPX235** (own code) (§3.4).
> 5. **`match` fixed** — **constructor patterns `success(x)` / `failure(x)` are explicit** (the only destructuring in v0.1); subjects are the *pattern-bearing* types (int, string, bool, Result) — not "types with `==`" (Result isn't in the equality table and doesn't need to be) (§3.9).
> 6. **03-comparison claims corrected.** The hook trace mirrors **03 v0.3 as written** (verified: the `match` + `error_log` example is in 03 §4.4 — the reviewer saw v0.2). But **`Student.refresh` has no signature anywhere in 03** — flagged as a real gap for 03's next revision (`refresh(id): Result<void>`), not silently assumed. The "03 needs no edits" claim is replaced by this honest version (§4.4, §8).
> 7. **Whitelist signatures carry adapters + verification status** — each entry declares how PHP failure values map (`get_post_type(int): string?` with adapter `false_to_null`), and `status: verified | unverified`; unverified entries emit the existing **E-WPX211** warning, so no signature is silently claimed as proven (S-3) (§3.5).
> 8. **`list`/`map` are value types** — matching PHP arrays (copy-on-write, cheap); `push`/`[]=` mutate the binding's own value. Structural `==` compiles to a small per-plugin vendored helper — the cost is **admitted** and the **C2 claim fixed** (three documented helpers, not "zero cost everywhere") (§3.1, §3.4, §5).
> 9. **Visibility = plugin-private** (evidence: 02 §4.9 "declarations join the enclosing plugin namespace") — multi-file imports within a plugin work unchanged; `pub` exports a type; **in v0.1 `pub` exports its fields too**; field-level visibility → 2.4 (§3.7).
> 10. **Query chains typed soundly** — new `Query<T>` type: `where(p: Predicate<T>)` (predicate type defined), `select(...)` **changes the row type to a record of the selected fields** (reading an excluded `balance` is now a compile error — privacy enforced at the type level), evaluation positions stated, and endpoint return = **pagination envelope** when `paginate:` is declared (matches 03's generated PHP) (§3.13).
> 11. **Smaller items:** `T??` collapses to `T?`; `Result<void>`/`success()`/`failure()` inference defined; `[]` get/set typed; map iteration via `.keys()`/`.values()` (no direct-iteration example exists in 01/02/03 — flagged); empty `{}` is context-typed (evidence: 02's annotated `let totals: map<string, decimal> = {}`); narrowing extended (`!=` else-branch, `&&`, assignment invalidation, **locals and parameters only**); **`??` added** (D-30, cheap and additive); defaulted **fields** must follow required ones; constructor-order fragility acknowledged as a tradeoff; **interfaces deferred alongside inheritance under one standard** (no driving example → not designed) (D-25); error codes split — E-WPX230 (type mismatch) / **234** (non-bool condition) / **235** (cross-type compare) / **232 vs 236** (div-by-zero compile vs runtime); dangling refs fixed (`bool` wording, `email()` added to intrinsics, decimal-scale citation corrected from "03 §3.3" → **03 §3.6d**); hand traces expanded from 6 to **12** (balance_report, describe-match, filter, class construction, for/while, admin `as student`, POST validate typing).
> 12. **Verification done directly:** the bare-identifier-condition grep was **run by me against 01/02/03** (no matches); three lock citations spot-checked (§8).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Specify WPX's static type system completely enough that every expression in the approved 03 examples (plus 02's balance_report) type-checks by hand, with every type-semantic decision (expensive: nullability, equality, coercion, truthiness, records, queries) locked and every open question either decided or honestly deferred. |
| **Deliverables** | This document · decision log D-14…D-33 with whole-example rationale · type rules · **12 hand type-checks** · constraint audit · deferral list |
| **Dependencies** | ✅ 01 v0.3 · ✅ 02 v0.4 (evidence: annotated signatures, `params: { page: int = 1 }`, `let totals: map<string, decimal> = {}`, plugin namespace) · ✅ **03 v0.3 (approved)** — `find(): T?`, `Result<T>` + `?`, decimal operators/scale, strict `==`, endpoint return rule · **produces:** input for 2.4 (visibility/`pub`, records in modules), 2.5 (whitelist signatures/adapters), 3.1 (grammar), 3.5 (compilation) |
| **Acceptance criteria** | ① every type-semantic question deferred by 01/02/03 decided or listed with destination ② D-14…D-33 have whole-example rationale ③ **12 hand traces pass** — with the honest 03-gap note (§4, §8) ④ no contradiction with 03 locks ⑤ expensive vs cheap marked ⑥ honest deferral list |
| **Testing** | Hand type-checking of 03 §3.3–§4.7 examples + 02 Scenario 8 (§4) · constraint audit (01 §7 step 3) · traceability with new items flagged · review cycle |

---

## 1. Scope: What This Document Decides vs. Defers

**Decides now:** type set incl. records (§3.1) · inference/annotation rules (§3.2) · nullability, narrowing, `??` (§3.3) · equality and truthiness (§3.4) · coercion, numerics, fallible conversions, div-by-zero policy, whitelist adapters (§3.5) · generics + `Result<void>` + indexing/iteration/empty literals (§3.6) · constructors, visibility, inheritance/interfaces (§3.7) · class vs model (§3.8) · `match` incl. constructor patterns (§3.9) · intrinsics (§3.10) · core methods (§3.11) · **records & validate typing** (§3.12) · **query typing** (§3.13) · value semantics (§3.14)

**Defers** (destinations in §7):

| Topic | Goes to |
|-------|---------|
| Variance, user-defined generics, union types beyond `T?`, extra `match` patterns | post-v0.1 language evolution |
| String interpolation | 3.1 Formal Grammar |
| Whitelist signature format details beyond §3.5, interop boundary typing, WP object types | 2.5 Native Interoperability |
| **Field-level visibility (`pub` on fields)** | 2.4 Module & Package System |
| **Inheritance and interfaces (one standard: need a driving example)** | post-v0.1 — revisit both together |
| Query evaluation mechanics (eager vs lazy — types unaffected) | 3.5 Compilation Rules |
| Runtime boundary behavior of E-WPX236 in every context | 3.5 Compilation Rules |
| `for (k, v) in map` direct iteration, `record.to_map()` | post-v0.1 (no example exists today) |
| `datetime` arithmetic | Phase 6 |
| Structural typing, reflection | not planned for v0.1 |

---

## 2. Decision Log — D-14 … D-33

| ID | Decision | Chosen | Evidence |
|----|----------|--------|----------|
| D-14 | Checking model | **static, compile-time; no dynamic surface — `any` deleted** | §3.2, §3.12 |
| D-15 | Annotation rules | **params typed · `fn` return required · `let`/`const` infer · exact match except D-17 widening** | §3.2 |
| D-16 | Type set | **int, string, bool, decimal, datetime, email, record, list, map, T?, Result, void + instance types — no float; `T??` = `T?`** | §3.1 |
| D-17 | Coercion | **one implicit widening `int → decimal`, at every position and every decimal operator; else intrinsics (fallible ones → `T?`)** | §3.5 |
| D-18 | Numerics & failure category | **int ops stay int; domain failures → `Result`, program errors → checked runtime failure; div-by-zero = E-WPX232/E-WPX236** | §3.5 |
| D-19 | Nullability | **`T?` + `??` + extended narrowing (locals/parameters only)** | §3.3 |
| D-20 | Truthiness | **none — conditions require `bool` (E-WPX234)** | §3.4 |
| D-21 | Equality | **same-type + email/string + `T?`/`T` + decimal/int + structural list/map + identity; else E-WPX235** | §3.4 |
| D-22 | Generics | **`Result<T>`, `list<T>`, `map<K,V>` only; nullable idempotent; `Result<void>`; `failure` context-inferred** | §3.6 |
| D-23 | Optional parameters & fields | **constant defaults; no required-after-optional — applies to params AND fields** | §3.6, §3.7 |
| D-24 | Visibility | **plugin-private default; `pub` exports type + fields (v0.1)** | §3.7 |
| D-25 | Inheritance & interfaces | **neither in v0.1 — one standard: no driving example → not designed** | §3.7 |
| D-26 | class vs model | **storage line = the divider** | §3.8 |
| D-27 | datetime & email | **datetime immutable + comparison; email = refinement of string, equality with string allowed** | §3.1, §3.4 |
| D-28 | match | **pattern-bearing subjects (int, string, bool, Result); literal / `_` / constructor patterns — E-WPX233** | §3.9 |
| D-29 | Core methods | **frozen v0.1 set** | §3.11 |
| D-30 | `??` operator | **added — `a ?? b` coalescing (cheap, additive, relieves `string?` pain)** | §3.3 |
| D-31 | Records | **fixed-key structural type; validate synthesizes one; `create` takes a record; heterogeneous literals** | §3.12 |
| D-32 | Query typing | **`Query<T>` · `Predicate<T>` · `select` → record rows · envelope at endpoints** | §3.13 |
| D-33 | Whitelist typing | **signature + adapter (`false_to_null`) + verified/unverified status** | §3.5 |

### 2.1 The expensive decisions here (project rule applied)

| Class | Decisions | Reversibility |
|-------|-----------|---------------|
| **Expensive (semantics)** | D-16 type set + records · D-17/D-18 coercion, numerics, **failure categories** · D-19 nullability + `??` · D-20 no-truthiness · D-21 equality · D-25 no-inheritance/no-interfaces · D-28 match patterns · D-31 record/validate/create typing (shapes every endpoint) · D-32 query row typing (privacy is a type-level guarantee) · D-33 adapter semantics (wrong adapter = wrong null handling) | **Locked** |
| **Cheap (surface)** | D-15 annotation strictness · D-23 optional-param form · D-24 `pub` spelling · D-29 method names · D-30 `??` spelling (additive) | **Migratable** |

---

## 3. Type System Specification

> Every rule is exercised in §4. New-vs-evidence items are flagged — traceability per 01 §7.

### 3.1 The type set and literals (D-16, D-27)

| Category | Types | Literal / construction |
|---|---|---|
| Primitives (**value semantics**) | `int` · `string` · `bool` | `42` · `"text"` · `true` / `false` |
| Money / fractional | `decimal` — `decimal(p,s)` in models, **bare `decimal` in signatures = scale-preserving** (§3.5) | `1.5` · `decimal("0")` (literal → compile-parsed, §3.10) |
| Temporal | `datetime` (immutable) | `datetime("2026-01-01")` · `auto: now` |
| Refined text | `email` | from `validate`/`params`; `email(v)` intrinsic |
| **Record** (fixed keys, per-field types) | `{ name: string, email: string }` | `{ name: "A", balance: 5 }` → record (heterogeneous ✓) · `{}` = context-typed |
| Collections (**value semantics**) | `list<T>` · `map<K, V>` (dynamic keys) | `[1, 2, 3]` · `let m: map<string, decimal> = {}` (evidence: 02 Sc.8) |
| Nullability | `T?` — **idempotent: `T??` is `T?`** | `null` |
| Results | `Result<T>` (03 lock) | `success(v)` · `failure(code, msg)` |
| Query descriptions | `Query<T>` · `Predicate<T>` (§3.13) | `Student.where(…)` |
| Functions | `void` — legal **only** as `Result<void>` in v0.1 | — |
| Instances | class / model types | `Invoice(…)` · `Student.find(id)` |

- **No `float` — ever** (02 §4.2, 03 D-10 reject it for money; a second fractional type would reintroduce the trap) *(rule new, policy evidenced)*.
- **`email` is a refinement of `string`:** flows into any `string` position freely; `string → email` requires validation (§3.10). It participates in **string equality** (§3.4).
- **Records vs maps:** records = *fixed, known keys with per-field types* (what `validate` and `select` produce); maps = *dynamic keys, one value type* (what counters/accumulators are). `{ identifier: v, … }` literals are records; `{}` alone is context-typed (annotated `{}` is evidence-backed: 02 Sc.8).
- **`list`/`map` are value types (D-16, fixing v0.1's "reference semantics"):** assignment, argument passing, and `=` copy the value — exactly like PHP arrays, whose copy-on-write makes this cheap until mutation. `push`/`m[k] = v` mutate the *binding's own* value; there is no aliasing. *(v0.1's reference claim was wrong and contradicted C2 — corrected.)*

### 3.2 Inference and annotation rules (D-14, D-15)

- **All checking is compile-time; there is no `any` anywhere** (D-14 — v0.1's internal-`any` for `validated()` is deleted; §3.12 replaces it).
- **Parameters always typed; return type required on `fn`** — evidence: every function in 02 (Sc. 2/6/8/9/11) and 03 annotates both.
- **`let`/`const` infer**; an annotation must match **exactly, except the single D-17 widening** (`let x: decimal = 1` ✓; `let x: int = 1.0` ✗ E-WPX230). The widening is a **subsumption**, not a conversion: it applies identically at annotations, **argument positions, and returns** — D-15 and D-17 no longer conflict: *exact match modulo the one allowed widening.*
- **Construction:** `success(v)` infers `T` from `v`; `failure(code, msg)` is **context-inferred** — its `T` comes from the expected type (return type, annotation, or `?` consumption); `let r = failure(...)` unannotated = E-WPX230 *with hint: annotate `let r: Result<int> = …`*. `success()` with **zero arguments** builds `Result<void>` (§3.6).

### 3.3 Nullability and `??` (D-19, D-30)

- `T?` = value or `null`; **`T??` collapses to `T?`** (idempotent — so `map<string, int?>.get()` returns `int?`, not `int??`).
- Using `T?` where `T` is required = **E-WPX231** (parameters, member access, assignment to `T`). No implicit unwrap.
- **`??` (D-30):** `a ?? b` where `a: T?` — result `T` (if `b: T`) or `T?` (if `b: T?`); right-associative; compiles to an explicit null check (generated, documented, S-4). Added because strict `T?` + whitelist `string?` signatures would otherwise be painful at every call site; it is additive (relaxing later never breaks).
- **Flow narrowing — full rules (v0.2):** a `T?` **local variable or parameter** is treated as `T` when:
  1. in the `else` branch of `if x == null { … }`, **and** in the `then` branch of `if x != null { … }`;
  2. after the right operand of `&&` in `if x != null && p(x)` (short-circuit proves it);
  3. for the remainder of the enclosing block after a guard branch that **exits** (return / `?` / continue / break);
  - **Invalidated** by any assignment to `x` (re-derive from the new value's type);
  - **Only locals and parameters narrow** — field accesses (`a.b`) and map elements (`m[k]`) never narrow.
- `Result` unwrapping is separate and already locked (03 §3.6b); this document adds no unwrap form.

### 3.4 Equality and truthiness (D-20, D-21)

**Truthiness: none.** `if`/`while`/guards require `bool`; `!`, `&&`, `||` are `bool`-only. Violation = **E-WPX234** (own code). Evidence: the bare-identifier-condition grep was **run directly against 01/02/03** — zero matches (§8). Predictable is ranked tradeoff #3 (01 §3); relaxing later is additive, tightening would break — so v0.1 locks strict.

**Equality (v0.2 — respecting subtype and nullability):**

| Operands | Rule |
|---|---|
| same primitive (`int`/`string`/`bool`) | value equality |
| `decimal` × `decimal` | numeric, scale-insensitive (03 §3.6d lock) |
| `decimal` × `int` | allowed — `int` widens (§3.5): `balance == 0` ✓ |
| **`email` × `string`** | allowed — compared **as strings** (the refinement participates in its base type's equality; v0.1's table wrongly made this E-WPX230) |
| **`T?` × `T`** (e.g. `int? == int`) | allowed — `T` widens to `T?`; if the `T?` is `null` the result is `false` (not an error) |
| `T?` vs `null` | always allowed (narrowing test) |
| `list` × same `list` | structural, element-wise (order-sensitive) — compiles to the **vendored equality helper** (§3.14) |
| `map` × same `map` | structural: same keys, values `==` — same helper |
| `datetime` × `datetime` | instant equality |
| class/model instances | **identity** (rows are in motion) |
| anything else (e.g. `int` × `string`) | **compile error — E-WPX235** (own code; cross-type `==` never silently `false`, never PHP-loose) |

### 3.5 Coercion, numerics, fallible conversions, whitelist adapters (D-17, D-18, D-33)

**One implicit widening: `int → decimal` — applied everywhere (v0.2 fix):** at annotations, arguments, returns, **and every decimal operator**:

| Expression | Meaning |
|---|---|
| `student.balance - 1`, `balance * 2`, `balance / 2` | `int` operand widens → `WPX\Decimal::sub/mul/div(balance, …)` |
| `student.balance < 1`, `balance >= 0`, **`balance == 0`** | widening → `Decimal::lt/gte/eq(balance, Decimal::from_int(0))` |
| `student.name + 1` | **E-WPX230** — hint: `string(1)` or interpolation (3.1) |

`+` overloads: `int+int→int`, `decimal+decimal→decimal`, `string+string→string` (03 §3.2); mixed otherwise = E-WPX230.

**`/` on `int` yields `int`, truncating toward zero** (`7 / 2` = `3`) — named difference from expectations, matches PHP; money uses decimal (03 §3.6d).

**Two failure categories (D-18 — the category decision):**

| Category | Examples | Mechanism |
|---|---|---|
| **Domain failures** — the *world* can refuse (missing row, insufficient balance) | `find_or_fail`, `save`, `create`, `lock` | **`Result<T>`** — typed, visible, D-8 |
| **Program errors** — the *code* is wrong (dividing by an unchecked value) | division by zero; `unsafe php` throws (03 D-8 boundary note) | **checked runtime failure** — never a silent wrong value; behavior at boundaries stated below |

- **Division by zero:** constant operands (`1 / 0`) → **E-WPX232, compile error** (folded). Non-constant → the generated code checks the divisor and raises **E-WPX236** at the arithmetic site: at REST → 500 error response; in hooks/filters/render → the callback aborts with the message logged. It is *not* a `Result` because arithmetic is not domain-fallible-by-design — code that must handle a zero divisor checks `if b == 0` first (the guard is visible; the crash of an unchecked one is loud, documented, and never `∞`/`null` garbage). Mechanics in 3.5; the *policy* is decided here.

**Fallible conversions return `T?` (v0.2 fix):**

| Intrinsic | Type | Failure |
|---|---|---|
| `int(v: string)` | `int?` | `null` when not an integer |
| `decimal(v: string)` | `decimal?` | `null` when unparseable |
| `datetime(v: string)` | `datetime?` | `null` unless ISO-8601 or WP `Y-m-d H:i:s` |
| `email(v: string)` | `email?` | `null` when format invalid |
| `decimal(v: int)` / `string(v)` | `decimal` / `string` | infallible |

- **Literal arguments are parsed at compile time** — `decimal("0")` (03 §3.3), `int("42")` with a literal are checked at build (invalid literal = compile error); only *runtime* strings yield `T?`. This keeps 03's `amount_due()` valid without an edit.
- **No `bool(x)` conversion exists** — truth is produced by comparisons and predicates, never converted from data (v0.1's dangling "see below" removed).

**Whitelist signatures: adapters + status (D-33, format finalized in 2.5):**

Each whitelist entry = **symbol + signature + adapter + status** (generated from `wordpress-stubs`/reflection; `unverified` until a recorded audit — 2.5 D-53/D-55):

```
get_post_type(int): string?     adapter: false_to_null       status: verified
current_user_can(string): bool  adapter: none (false is a value, not a failure)   status: verified
some_new_fn(...): string?       adapter: false_to_null       status: unverified
```

- **Adapters are mandatory and per-entry, ASCII-named:** `none` · `false_to_null` · `wp_error_to_result` (2.5 D-54). PHP's `false`-on-failure becomes `null` via a generated explicit check (documented, S-4) — so `get_post_type(x) == null` *is* the failed-lookup test and 03's guard (`!= "student"` → early return on `null`) behaves correctly (§4.9 trace).
- **Guards never crash:** only entries declared nullable are guarded, and a type mismatch yields **`null`** (never a thrown `TypeError`) — 2.5 §3.6. Non-nullable entries are asserted total by their audit.
- **Status:** `verified` = checked against the WP/PHP reference by a **recorded** audit; `unverified` = generated/best-effort. Unverified entries emit the existing **E-WPX211** warning — **a signature is never silently presented as proven** (S-3). Format details → 2.5 §3.5.

### 3.6 Generics, `Result<void>`, indexing, iteration, empty literals (D-22, D-23)

- **Three generic types:** `Result<T>`, `list<T>`, `map<K,V>` (02 evidence). User generics and variance: post-v0.1 (§7).
- **Nullability is idempotent** — `V?` where `V` is already nullable stays one level (`T?? = T?`).
- **`void` is a legal type argument only as `Result<void>`** (no `list<void>`): `instance.save(): Result<void>`; `success()` (zero args) constructs it; `save()?` yields `void`. **`failure(...)`'s `T` is context-inferred** (§3.2) — unannotated `let r = failure(...)` is an error with a hint, not an inference hole.
- **Indexing:** `m[k]` on `map<K,V>` → **`V?`** (missing key = `null` — typed, not a crash); `m[k] = v` sets (key: `K`, value: `V` — mismatch = E-WPX230). Evidence: 02 Sc.8 `totals[student.name] = student.balance`.
- **Map iteration:** supported forms are `for k in m.keys()` and `for v in m.values()` (methods §3.11). **No example in 01/02/03 iterates a map directly** (verified by search) — `for (k, v) in m` is post-v0.1 if a use case appears.
- **Empty literal:** `{}` is **context-typed** — it types as `map<K,V>` or a record only where the expected type says so (evidence: 02 Sc.8 `let totals: map<string, decimal> = {}`); unannotated `let x = {}` = E-WPX230 *with hint: annotate*.
- **Optional parameters:** constant-literal defaults; no required-after-optional (callers are positional). Evidence: 02 `params: { page: int = 1 }`.

### 3.7 Constructors, visibility, inheritance, interfaces (D-23, D-24, D-25)

**Constructors:** fields are the constructor — positional in **field-declaration order**; defaulted fields are trailing-optional.

- **The required-after-optional rule applies to fields too (v0.2):** a field with a default may not precede a required field — otherwise a positional call could not omit the optional without also omitting the required. (03's `Invoice` and the §3.1 examples already satisfy it; the rule is now stated.)
- **Fragility acknowledged (honest tradeoff):** reordering fields **is a breaking change** to every constructor call site (documented as such), and swapped same-type arguments (`Invoice("INV-1", decimal("100"))` vs reversed) compile silently — the mitigation is that generated docblocks list field names in order, and this is the accepted cost of **no named arguments** (03 §3.2, a reviewed decision). Named-argument syntax remains post-v0.1 if real bugs justify it.

**Visibility (D-24 — v0.2 revised):** the default is **plugin-private**, not file-private.

- Evidence: 02 §4.9 — *"declarations join the enclosing plugin namespace"* (verified): every file of one plugin shares one namespace, so a file-private default would break the approved multi-file `import` pattern (03 §4.1) — v0.1's rule was wrong.
- Members are visible to **all files of the same plugin** (via `import` or not). **`pub` exports a type outside the plugin** (matters for 2.4 packages). **In v0.1, `pub` on a type exports its fields too** — there is no field-level `pub` yet; field-level granularity → **2.4**, where cross-package use makes it matter.

**Inheritance and interfaces — one standard (D-25):** **neither exists in v0.1.** v0.1 rejected inheritance for having no driving example in 01/02/03; interfaces (which I introduced in v0.1 with only an invented `Payable`) were held to a different standard — the reviewer is right, and the standard is now single: **no driving example → not designed.** Composition only; both `extends` and `implements` are revisited together post-v0.1, each requiring a real use case (01 §7). *(03 §3.3's "interfaces specified in 2.3" is answered by this documented deferral with destination — §7.)*

### 3.8 class vs model (D-26)

| | `model` | `class` |
|---|---|---|
| Divider | **has a `storage:` line** | everything else |
| Instances from | `find`, `find_or_fail`, `create`, query chains | `ClassName(…)` |
| May declare | fields matching its storage schema + `{ validate }`/`{ default }`/`{ auto }` + **business methods** (03 §7 `course.is_full()`) | fields, methods |
| Generates SQL? | yes (activation/dbDelta per 03 §4.2) | never |

A type is a `model` or a `class` — never both. (Promoted from 03 §3.3's rule of thumb.)

### 3.9 `match` (D-28 — v0.2 fixed)

- **Pattern-bearing subjects:** `int`, `string`, `bool`, `Result`, and `T?`-of-those. Decimal, instances, lists, maps are **not matchable** in v0.1 (use `==`/`if`). *(v0.1's "subject must have `==`" was wrong — Result has no equality and needs none.)*
- **Patterns:** literals of the subject type · `_` · **constructor patterns `success(x)` / `failure(x)`** — the *only* destructuring in v0.1; `x` binds with the constructor's type (`success(s)` on `Result<Student>` binds `s: Student`). 03 §3.5 `describe` and 02 Sc.8 `fee_of` use exactly these — they are now defined, not accidental. *(v0.1 said "no destructuring" while using constructor patterns — contradiction fixed.)*
- **Exhaustiveness:** `_` required unless the arms cover the subject's value set — provable for `bool` and `Result`; everything else needs `_`. Missing = **E-WPX233**. (Amended during v0.1's trace; unchanged.)
- **Arm typing:** expression position → all arms one type; statement position → arms may differ (03 §3.4/§4.4).

### 3.10 Conversion intrinsics (v0.2 — fallible set from §3.5)

| Intrinsic | Type | Notes |
|---|---|---|
| `int(s)` | `int?` | literal arg → compile-parsed |
| `decimal(s)` / `decimal(int)` | `decimal?` / `decimal` | `decimal("0")` (03 §3.3) = literal → infallible; scale = digits in the input |
| `datetime(s)` | `datetime?` | ISO-8601 or WP `Y-m-d H:i:s` (UTC); literal → compile-parsed |
| `email(s)` | `email?` | format check (was missing from v0.1's table) |
| `string(v)` | `string` | infallible; decimal → string uses carried scale (03 D-10) |
| *(no `bool(x)`)* | — | truth comes from comparisons/predicates only |

### 3.11 The frozen v0.1 core method set (D-29)

| Type | Methods |
|---|---|
| `string` | `length(): int` · `slice(start: int, end: int): string` · `trim(): string` · `lower(): string` · `upper(): string` · `contains(needle: string): bool` · `starts_with(prefix: string): bool` · `split(sep: string): list<string>` |
| `list<T>` | `length(): int` · `get(index: int): T?` · `contains(item: T): bool` · `push(item: T): void` |
| `map<K,V>` | `get(key: K): V?` · `has(key: K): bool` · `keys(): list<K>` · `values(): list<V>` |
| `int` | `to_string(): string` |

Frozen for v0.1; growth is post-v0.1 with whole-example justification. Sanitizer chains (`trim.strip_tags`) are the `sanitize` block's declared pipeline — typed `string → string` per stage — not methods.

### 3.12 Records and `validate` typing (D-31 — replacing `any`)

**A record is a fixed-key structural type:** `{ name: string, email: string }` — keys known, per-field types, structural (same fields = same type).

**`validate` synthesizes a record type** from its declarations (types come from the declared types; constraints like `length(2,100)` are validation, not types):

```rust
validate {
    name: required string(2, 100)     // → field name: string
    email: required email             // → field email: email
}
// validates to: { name: string, email: email }
```

- **`validated()` returns exactly that record** — an endpoint reads its own validated fields in typed form: `validated().name : string` (v0.1's `map<string, any>` is gone; D-14's "no `any`" now holds absolutely).
- **`create` takes a record argument** with this rule: **every key must be a model field that is neither `primary` nor `auto`, and every value must type-check against that field's type (widening allowed); missing keys fall to `default:`/`auto:` (03 §4.2 / E-WPX216); an unknown key is E-WPX230** — a typo'd field name is a compile error, which is mass-assignment protection at the type level (D-11.3 reinforced).
- **Worked example (the reviewer's case):**

```rust
Student.create({ name: "A", balance: 5 })
// record { name: string, balance: int }
// name: string  vs model field name: string  ✓
// balance: int  vs model field balance: decimal(10,2) → int→decimal widening ✓ (D-17)
// status, created_at … → default/auto ✓  E-WPX216 clean
```

- **Records vs maps:** `{ a: 1, b: "x" }` (heterogeneous, fixed keys) = record; dynamic-key accumulators stay `map<K,V>` (02 Sc.8). Explicit `record.to_map()` → post-v0.1 (no example needs it).

### 3.13 Query typing (D-32 — sound chains)

- **`Query<T>` is its own type.** `Student.all(): Query<T>`; `where`, `order`, `page`, `limit` are **methods on `Query<T>`** (v0.1 wrongly typed the chain as `list<T>`, where `where` doesn't exist — §3.11 is list methods only).
- **`where(p: Predicate<T>)`** — a predicate is a comparison whose left side is a field reference of `T` (`Student.status == "active"`), optionally combined with `&&`/`||` of such comparisons. A plain `bool` argument = E-WPX230 *with hint: comparisons on field references build predicates* (§3.4 of 03).
- **`select` changes the row type:** `.select(Student.id, Student.name, Student.email)` → **`Query<{ id: int, name: string, email: string }>`** — a record of the selected field types. Reading an **excluded** field (`row.balance`) is then a **compile error** — the 02 §4.8 privacy rule is now *type-enforced*, not just a naming convention. Selecting `Student.balance` explicitly is the deliberate opt-in.
- **Evaluation positions:** a `Query<T>` is evaluated to `list<T>` (or `list<record>`) where a list is expected — `let`, `for`, arguments, `table of`, view bodies. This is documented behavior (S-4), visible because the query line itself is in the source.
- **Endpoint return (matching 03's generated PHP):** returning a `Query` from an endpoint with `paginate:` declared → evaluated to the **envelope record** `{ items: list<row>, page: int, per_page: int }`; without `paginate:` → plain `list<row>` (03's non-paginated shape). v0.1's "`list<T>`" never matched the envelope — fixed.

### 3.14 Value semantics and structural equality cost (fixing C2)

- `list`/`map` value semantics (§3.1) match PHP arrays — assignment/argument passing is copy-on-write, cheap until mutation; `push`/`[]=` affect only the local binding.
- **Structural `==` compiles to a small per-plugin vendored helper** (`<Slug>\WPX\Util::same(a, b)`): PHP's `===` on arrays is order-sensitive for values but loose-typed (and `"1.0" != "1.00"` as strings), and decimal elements must compare numerically — so a helper is required. It is a **deliberate, accounted cost** under the small-helper rule (02 §4.2), not free.
- **C2 claim corrected (v0.1's "types erase completely, zero runtime cost" was false):** types erase to **zero cost except three documented vendored helpers** — `Result`, `WPX\Decimal`, `WPX\Util::same` — all covered by the small-helper rule and all tiny.

---

## 4. Hand Type-Checks (acceptance test — 12 traces)

Every trace must succeed with zero unresolved rules. Anything that fails is a defect **in this document** (and one defect in 03, flagged — see 4.4).

**4.1 `student_name` (03 §3.5):**

```rust
fn student_name(student_id: int): string? {       // typed params, required return (D-15)
    let student = Student.find(student_id)        // (int) → Student?  (03 §3.5 lock)
    if student == null {                          // T? × null ✓ D-21; condition bool ✓ D-20
        return null                               // string? accepts null ✓ D-19
    }
    return student.name                           // narrowed ✓ D-19 → string ✓
}
```
✅

**4.2 `enroll` (03 §7):**

```rust
fn enroll(student_id: int, course_id: int): Result<Enrollment> {
    transaction {
        let student = Student.lock(student_id)?        // Result<Student>; '?' legal (Result fn) ✓ 03 §3.6b
        let course = Course.find_or_fail(course_id)?   // Result<Course> ✓
        if student.balance < course.fee {              // decimal × decimal → bool ✓ (03 §3.6d)
            return failure("insufficient_balance", "Insufficient balance.")
            // failure T inferred from return type Result<Enrollment> ✓ D-22/§3.2
        }
        student.balance = student.balance - course.fee  // decimal − decimal; assignment exact ✓ D-15
        student.save()?                                // Result<void> consumed by '?' ✓
        Enrollment.create({
            student: student.id,                       // record { student: int, course: int } ✓ D-31
            course: course.id,                         // both keys model fields, types match ✓
        })?                                            // Result<Enrollment> → '?' ✓ E-WPX213 clean
    }
    return success(Enrollment.of(student_id, course_id))  // Result<Enrollment> ✓
}
```
✅ (exercises: record argument, `failure` context-inference, `Result<void>`, `?` legality, decimal ops)

**4.3 Block `render` (03 §4.6):**

```rust
render(attributes) {
    let student = Student.find(attributes.studentId)  // studentId: int (03) → Student?
    if student == null { return "" }                  // narrowing guard ✓; "" : string
    return template { div(class: "student-card") { student.name } }  // narrowed ✓ → string
}
```
✅ (no `?` — render's return is `string`, per 03 §3.5)

**4.4 Hook `save_post` (03 §4.4) — with the flagged 03 gap:**

```rust
hook save_post(post_id: int) {
    if get_post_type(post_id) == "student" {          // get_post_type: (int) → string? (adapter false_to_null) §3.5
        match Student.refresh(post_id) {              // ← assumed signature: refresh(id): Result<void>
            success(_) => {},
            failure(e) => { error_log(e.message) },   // error_log: php-core-symbols §3.7
        }                                             // arms cover Result → no '_' needed ✓ D-28
    }
}
```

> **Honest note (v0.2):** this body mirrors **03 as written** (verified — the `match` example is in 03 §4.4). **03 had no `Student.refresh` signature** — flagged as a gap and, per the 2.4 review, now **closed in 03 v0.3.1** (`refresh(): Result<void>` added to the §3.5 persistence table). The trace assumes exactly that signature.
✅ (with the flagged gap)

**4.5 GET endpoint (03 §4.3):**

```rust
endpoint GET "/students" {
    permission: capability("edit_posts")
    paginate: default 20, max 50                    // binds page: int, per_page: int (03 §4.3)
    return Student.where(Student.status == "active") // where(Predicate<Student>) ✓ D-32
        .select(Student.id, Student.name, Student.email)  // → Query<{id:int,name:string,email:string}>
        .order(Student.created_at, Order.desc)      // Query<record> ✓
        .page(page, per_page)                       // (int, int) ✓
        // endpoint + paginate: → envelope { items: list<record>, page: int, per_page: int } ✓ 03's generated PHP
}
```
✅ (row privacy: `items[0].balance` would be **E-WPX230** — balance wasn't selected)

**4.6 `Invoice` class (03 §3.3):**

```rust
let inv = Invoice("INV-1", decimal("100"))   // positional: number, total; paid defaulted last ✓ D-23 fields rule
                                             // decimal("100") literal → compile-parsed ✓ §3.10
inv.mark_paid()                              // (): void ✓
inv.paid                                     // bool ✓  (let fields mutable ✓)
fn amount_due(): decimal { … decimal("0") … } // literal → decimal (scale 0) → bare-decimal return ✓ (03 §3.3)
```
✅

**4.7 `balance_report` (02 Sc.8 Style C):**

```rust
fn balance_report(ids: list<int>): Result<map<string, decimal>> {
    let totals: map<string, decimal> = {}          // annotated empty literal ✓ D-16 (evidence: 02 Sc.8)
    for id in ids {                                // for over list<int> ✓
        let student = Student.find(id)             // Student?
        if student == null { continue }            // narrowing; guard exits ✓ D-19
        totals[student.name] = student.balance     // map set: string key, decimal value ✓ D-16/§3.6
    }
    return success(totals)                         // T = map<string, decimal> ✓
}
```
✅

**4.8 `describe` — constructor patterns in expression position (03 §3.5):**

```rust
fn describe(student_id: int): string {
    return match Student.find_or_fail(student_id) {   // subject Result<Student> — pattern-bearing ✓ D-28
        success(s) => s.name,                         // constructor pattern; s: Student ✓
        failure(e) => "Error: " + e.message,          // e.message: string ✓
    }                                                 // expression position → arms unify: string ✓
}
```
✅

**4.9 `filter the_title` (03 §4.4):**

```rust
filter the_title(title: string, post_id: int): string {   // return required on filter (03 §4.4)
    if get_post_type(post_id) != "student" {              // string? != string → allowed (T? × T) ✓ D-21
        return title                                      // adapter false_to_null: failed lookup → null ≠ "student"
    }                                                     // → early return = safe direction ✓
    return title + " (Student)"                           // string + string ✓
}
```
✅

**4.10 Admin view (03 §4.5):**

```rust
content {
    table of Student.all()                               // Query<Student> → list<Student> (evaluation position) ✓
        .order(Student.created_at, Order.desc)
        .limit(50) as student                            // as binds student: Student ✓ (declared, 03 §4.5)
    columns {
        td { student.name }                              // string in HTML context ✓
        td { student.email }
    }
}
```
✅

**4.11 POST endpoint — validate typing (03 §4.3):**

```rust
endpoint POST "/students" {
    permission: capability("edit_posts")
    csrf: core
    sanitize { name: trim.strip_tags; email: lower.trim }   // each stage: string → string ✓ (§3.11 note)
    validate {                                              // synthesizes record { name: string, email: email } ✓ D-31
        name: required string(2, 100)
        email: required email
    }
    return Student.create(validated())                      // validated() : { name: string, email: email }
    // keys ⊆ writable model fields ✓ · types exact ✓ · balance/status → default/auto ✓ E-WPX216 clean
    // → Result<Student> → boundary unwraps (03 §4.3) ✓
    // typed read available: validated().name : string ✓
}
```
✅

**4.12 Control flow (03 §3.4):**

```rust
let attempts = 0                                   // int, inferred ✓
while attempts < MAX_PAGE {                        // int < int → bool ✓ D-20
    attempts = attempts + 1                        // assignment — invalidates any narrowing of attempts (not nullable anyway) ✓ D-19
}
let label = match status {                         // subject string (pattern-bearing) ✓
    "active"  => "Active",
    "pending" => "Pending",
    _         => "Unknown",                        // '_' required for string ✓ D-28/E-WPX233
}
```
✅

**Coverage: 12/12 pass.** The v0.1 defects the reviewer found (record typing of `create`, mixed-value literals, hook trace) are fixed; **03 required no edits for typing except the one flagged `refresh` signature gap (4.4).**

---

## 5. Constraint Audit (01 §7 step 3 — design-level; claims marked untested)

> Design on paper; nothing executed. Phase 5/7 must confirm.

| Constraint | Design-level check | Verdict |
|------------|--------------------|---------|
| **C1 Safety** | wrong-type comparisons fail the build (E-WPX235) · no truthiness (E-WPX234) · `T?` never silently unwraps (E-WPX231) · **no `any` exists at all** · `create`'s record rule rejects unknown keys at compile time (mass assignment) · `select` row types make excluded fields unreadable · whitelist adapters make `null`-tests honest · no dynamic casts | ✅ design / ⚠️ untested |
| **C2 Performance** | types erase to **zero cost except three documented vendored helpers** — `Result`, `WPX\Decimal`, `WPX\Util::same` (v0.2 correction: v0.1's "zero runtime cost everywhere" was false) · value-semantics copies are PHP copy-on-write (cheap until mutation) · narrowing compiles to nothing | ✅ design / ⚠️ untested |
| **C3 Power (never trapped)** | `unsafe php` exits the type system entirely (03 §4.1) · adapters keep interop typed *without* `unsafe`, and unverified signatures warn (S-3) | ✅ design / ⚠️ untested |
| **C4 Feasibility (veto)** | rules are straightforward passes: literal unification, one widening, a flow table for narrowing, record-key checking at `create` — no inference engine; context typing exists only inside `validate`/`create`/`select` | ✅ design / ⚠️ untested |

---

## 6. Traceability (01 §7 — evidence, new items flagged)

| Decision / rule | Evidence | New? |
|---|---|---|
| Annotated signatures; `Result`/`list`/`map` generics (D-15/22) | 02 Sc. 2/6/8/9/11 | ✅ evidenced |
| `{}` empty literal needs annotation (D-16) | **02 Sc.8** (read directly) | ✅ evidenced |
| Map indexing `m[k] = v` (D-16/§3.6) | 02 Sc.8 | ✅ evidenced |
| Plugin namespace → plugin-private (D-24) | **02 §4.9** (read directly) | v0.1's file-private was **wrong** — corrected |
| `find(): T?` + narrowing (D-19) | 03 §3.5 (lock) | narrowing rules new (flagged) |
| Decimal equality, assignment rounding (D-21/§3.5) | 03 §3.6d | — (v0.1's "03 §3.3" citation was wrong → corrected) |
| No truthiness (D-20) | 01 §3 Predictable; **grep run by me across 01/02/03 — zero bare-identifier conditions** | rule new (flagged) |
| Constructor patterns (D-28) | 03 §3.5 `describe`, 02 Sc.8 `fee_of` use them | v0.1 denied them — corrected |
| Records for validate/create (D-31) | 03's `validate` blocks declare types; `create(validated())` needs it | **new** (flagged) |
| `Query<T>`/`Predicate<T>`/row records (D-32) | 03's chains + generated envelope; 02 §4.8 privacy | **new** (flagged) |
| Whitelist adapters/status (D-33) | 02 §4.5 mechanism; PHP `false`-returns are facts | **new** (flagged) |
| Value semantics (D-16) | PHP arrays are value types (host-language fact) | corrects v0.1 |
| `??` (D-30) | additive; 03 `string?` returns create the need | **new** (flagged) |
| Interfaces+inheritance deferred together (D-25) | no example in 01/02/03 (03 §3.3 promised interfaces → now a documented deferral) | v0.1's inconsistency fixed |
| Core methods (D-29) | 03 §3.2 `length()`/`slice()` | remainder new (flagged) |

---

## 7. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| Variance, user-defined generics, union types beyond `T?`, extra `match` patterns | post-v0.1 language evolution |
| **Field-level visibility (`pub` on fields)** | **2.4 Module & Package System** |
| **Inheritance + interfaces (one standard: driving example required)** | post-v0.1 — revisit both together |
| String interpolation | 3.1 Formal Grammar |
| Whitelist signature format details; interop boundary typing; WP object types | 2.5 Native Interoperability |
| Query evaluation mechanics (eager vs lazy) | 3.5 Compilation Rules |
| E-WPX236 boundary behavior in every context (REST shown in §3.5) | 3.5 Compilation Rules |
| `for (k, v) in map` direct iteration; `record.to_map()` | post-v0.1 (no example exists) |
| Named arguments (constructor-swap tradeoff noted §3.7) | post-v0.1 if real bugs justify |
| `datetime` arithmetic; stdlib growth beyond §3.11 | Phase 6 / post-v0.1 |
| Structural typing, reflection | not planned for v0.1 |
| Module resolution details (2.4 consumes `pub`) | 2.4 Module & Package System |

---

## 8. Acceptance Status (honest) + Verification

| Criterion (from §0) | Status |
|---|---|
| Every type question from 01/02/03 decided or listed with destination (§1, §7) | ✅ |
| D-14…D-33 with whole-example rationale (§2) | ✅ |
| **12 hand traces pass**; v0.1 defects fixed; one flagged 03 gap (`refresh`) (§4) | ✅ |
| No contradiction with 03 locks — 03 needs no *typing* edits; `refresh` gap flagged, not assumed silently (§4.4) | ✅ |
| Expensive vs cheap marked (§2.1) | ✅ |
| Constraint audit design-level, C2 claim corrected (§5) | ✅ |
| Traceability, new items flagged (§6) | ✅ |
| Deferral list with destinations (§7) | ✅ |
| **Verifications run directly for this review** | ✅ — below |
| **Reviewed and approved by owner** | ✅ approved (Dec 2026) |
| Milestone 2.3 marked complete | ✅ |

**Verifications run for this review round:**

| Check | Method | Result |
|---|---|---|
| "Zero bare-identifier conditions in 01/02/03" | **grep run by me** — pattern `(if\|while\|else if) <ident> {` and `if !<ident>` across all three files | ✅ **no matches** (claim holds; not self-graded) |
| 03 lock: `find_or_fail → Result<T>` | 03 §3.5 table, read directly | ✅ |
| 03 lock: decimal scale from static type + assignment rounding | 03 §3.6d, read directly — also confirms v0.1's "03 §3.3" citation was wrong (§3.3 is Classes) → corrected throughout | ✅ |
| 02 §4.9 "declarations join the enclosing plugin namespace" | §4.9 read directly — confirms the file-private conflict and the plugin-private fix | ✅ |
| 02 Sc.8 annotated empty map literal | Sc.8 read directly | ✅ |
| 03 hook example contains the `match`+`error_log` body | 03 §4.4 read directly — trace mirrors 03 v0.3 as written (reviewer saw v0.2) | ✅ |
| `Student.refresh` signature | grep across 03: **single occurrence in §4.4, no definition** | ❌ **real gap in 03 — flagged for its next revision** |
| Error-code collisions | 03 registry ends at E-WPX220; this doc uses 230–236 with distinct meanings | ✅ |

---

*Next: review cycle on this document → 2.4 Module & Package System (consumes `pub`, records in modules, field-level visibility) → 2.5 Native Interoperability (consumes D-33 whitelist adapters).*

*See also: [01-language-philosophy.md](01-language-philosophy.md) · [02-syntax-exploration.md](02-syntax-exploration.md) · [03-syntax-design.md](03-syntax-design.md) · [../../PROGRESS.md](../../PROGRESS.md)*
