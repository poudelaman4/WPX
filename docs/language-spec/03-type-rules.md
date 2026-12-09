# WPX Language Specification — 3.3 Type Rules

**Version:** 0.1 (Approved)
**Phase:** 3 — Language Specification
**Status:** ✅ Approved (v0.1 approved by owner as drafted)
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved) · `02-syntax-exploration.md` v0.6 (evidence) · `03-syntax-design.md` v0.3.3 (approved — locks `find`/`Result`/decimal operators) · **`04-type-system.md` v0.3 (approved — the type system formalized here)** · `05-packages-modules.md` v0.3 (approved — `pub`/visibility consumed here) · `06-native-interop.md` v0.2 (approved — whitelist signatures/adapters consumed here) · **`01-formal-grammar.md` v0.3 (approved — type forms, precedence, block permission)** · **`02-semantics.md` v0.1 (approved — meanings, scopes, pipeline, model/query structure; Appendix B errata)**

> **What this document is:** the **normative type rules** of WPX v0.1 — the closed type set, assignability (the one widening and the refinement), inference and expected-type contexts, nullability and flow narrowing, operator/equality/truthiness typing, decimal scale typing and division-by-zero, conversion intrinsics, call/constructor/method typing, record typing (including the synthesized `validate`/`select`/block-attribute records), `match` typing, query/model-API typing, the frozen core method set, and boundary typing for whitelisted natives and `unsafe php`. It formalizes `04-type-system.md` (§3, D-14…D-33) against the approved grammar (3.1) and semantics (3.2), resolves the type questions those two milestones deferred to here, and allocates the few new codes the formalization needs.
>
> **What it is not:** syntax (**3.1**), runtime/evaluation meaning, scopes, pipeline, or model/query *behaviour* (**3.2**), escaping/sanitizer/capability policy (**3.4**), WPX→PHP output shapes, decimal helper mechanics, integer overflow behaviour, or SQL generation (**3.5**), supported versions (**3.6**). Where a rule belongs to another milestone, this document cites it instead of deciding it twice.

> **v0.1 draft note (decisions taken here, D-90…D-103; Phase 3 review fixes D-156/D-157):**
> 1. **The type set is closed** — no `float`, no `any`, no user generics, no function types; record types are *inferred/synthesized, never written* as annotations (the grammar has no record-type production) (D-90).
> 2. **Assignability is exact modulo three relations:** `int → decimal` widening, `email → string` refinement, and `T → T?` (with `null → T?`); `decimal(p,s)` targets additionally *scale-convert* (round half-up) (D-91).
> 3. **Inference is local:** parameters and returns are annotated, `let`/`const` infer, lists/records/`match` unify by promotion, and context-less literals (`null`, `{}`, `[]`, unannotated `failure(...)`) are E-WPX230 with a hint (D-92).
> 4. **Narrowing is locals/parameters only**, in five stated contexts, invalidated by assignment; using `T?` as `T` is E-WPX231 (D-93).
> 5. **No truthiness** (E-WPX234); comparison/equality operand rules are tabulated, incomparable operands are E-WPX235, arithmetic mismatches E-WPX230 (D-94).
> 6. **Decimal scale typing** is fixed (03 §3.6d): `+`/`-` max, `*` sum, `/` max + half-up; `int` division truncates; constant zero divisor E-WPX232, runtime E-WPX236 (D-95).
> 7. **Fallible conversions return `T?`**; literal arguments are parsed at compile time (invalid literal is E-WPX261); there is no `bool(x)` (D-96).
> 8. **Calls are positional**; wrong argument *count* (including constructors and required-after-optional declarations) is E-WPX260; models are never constructed with `ModelName(…)` (D-97).
> 9. **Records are exact-key structural types**; `validate`/`select`/block attributes synthesize them; `create` has its own record-compatibility rule (not plain assignability); duplicate keys are E-WPX262 (D-98).
> 10. **`match`** subjects/patterns/exhaustiveness/arm unification are fixed; `Result` payloads bind typed, `failure` binds a `{ code, message }` record (D-99).
> 11. **Queries are typed as `Query<T>`/`Predicate<T>`**, field references and `Order` directions are internal types usable only in query positions, and the model API signatures — including both `refresh` receiver forms — are frozen (D-100).
> 12. **The core method set is frozen** (04 §3.11) with indexing/iteration/output-context typing (D-101); whitelist adapter typing and the `unsafe php` boundary are restated as type rules (D-102).
> 13. **E-WPX230–236 are formalized with single meanings; E-WPX259–262 are new** (D-103).
> 14. **Endpoint bodies have an implicit boundary type `EndpointOut`** (internal, unwritable) that accepts either a `Result<T>` or a raw serializable value, making `return failure(...)` and `return <success value>` (and `?`) legal in one body (D-156).
> 15. **Template output excludes `bool`** (no `string(bool)`); the endpoint envelope carries `total: int`; `post_meta` models cannot be queried/locked (E-WPX268, 3.5) and nullable fields may be omitted from `create` (filled `null`); E-WPX236 is the only runtime code in §16 (D-157).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Formalize the approved type system (04) into complete, deterministic type rules — assignability, inference, narrowing, operators, numerics, conversions, calls, records, `match`, queries — sufficient for a checker to accept or reject every v0.1 program, resolving the type items 3.1/3.2 deferred here without adding language surface. |
| **Deliverables** | D-90…D-103 + D-156/D-157 · type universe (§3) · assignability (§4) · inference/contexts (§5) · nullability/narrowing (§6) · operator/equality typing (§7) · decimal scale + div-by-zero (§8) · conversion intrinsics (§9) · calls/constructors (§10) · records/synthesis/`EndpointOut` (§11) · `match` (§12) · queries/model API (§13) · core methods (§14) · boundary typing (§15) · error registry (§16) · valid traces (§17) · failure matrix (§18) · traceability (§19) · deferrals (§20) · acceptance (§21) · Appendix A |
| **Dependencies** | ✅ 01 v0.3 · ✅ 02 v0.6 · ✅ 03 v0.3.3 · ✅ 04 v0.3 · ✅ 05 v0.3 · ✅ 06 v0.2 · ✅ 3.1 v0.3 · ✅ 3.2 v0.1+App.B · 🔨 3.4 v0.1 (draft) · **produces:** 3.4 Security Semantics (guard/escaping typing inputs), 3.5 Compilation Rules (scale/helper generation), Phase 5.3 type checker |
| **Acceptance criteria** | ① every type rule in 04 §3 has a formal statement here ② every type item deferred by 3.1/3.2 is resolved or re-deferred with a destination ③ assignability, inference, narrowing, operator, conversion, record, `match`, and query typing are deterministic (no unspecified choice) ④ the approved examples type-check by the traces in §17 ⑤ every code in §18 is single-meaning and non-colliding ⑥ citations are by section ID only ⑦ no new language surface is added |
| **Testing** | Type rules are checked by **hand traces** (§17, adapted from 04 §4's 12 traces) and the §18 failure matrix, by inspection — **no checker exists yet**. Design-level claims remain **untested** until Phase 5.3 (checker) and Phase 7 (benchmarks). No claim of "verified by execution" is made. |

---

## 1. Scope: Decides vs Defers

**Decides now:** the type universe and notation (§3) · assignability/subsumption incl. decimal scaling (§4) · inference and expected-type contexts (§5) · nullability, `??`/`?` typing, narrowing (§6) · operator, equality, truthiness typing (§7) · numeric/decimal-scale typing, division-by-zero (§8) · conversion intrinsics incl. literal parsing (§9) · call/constructor/method-call typing and arity (§10) · record typing and the synthesized types (`validated()`, `select` rows, envelope, block attributes, `failure` payload) and `create` compatibility (§11) · `match` typing (§12) · `Query<T>`/`Predicate<T>`/field-reference/direction typing and the frozen model API (§13) · core methods, indexing, iteration, template-output typing (§14) · whitelist/`unsafe php` boundary typing (§15) · type-error codes (§16).

**Defers:**

| Topic | Goes to |
|---|---|
| Runtime/evaluation meaning, scopes, pipeline, transactions, model/query *behaviour* | **3.2** (approved) |
| Escape contexts, sanitizer/capability/CSRF policy, block-attribute guard policy | **3.4 Security Semantics** |
| WPX→PHP shapes, `Decimal`/`Util::same` mechanics, integer overflow, SQL generation, `decimal(p,s)` precision enforcement, `string.slice` bounds behaviour, HTTP status selection | **3.5 Compilation Rules** / Phase 6 |
| Whitelist registry contents/signatures beyond the adapter typing in §15 | **06** (approved; registry generation Phase 6) |
| Supported PHP/WordPress versions, migration | **3.6 Compatibility Rules** |
| Variance, user-defined generics, union types beyond `T?`, function types/closures, extra `match` patterns, `for (k, v) in map`, `record.to_map()`, named arguments, string interpolation | post-v0.1 (04 §7) |
| Inheritance and interfaces (one standard: a driving example is required) | post-v0.1 (04 D-25) |
| `datetime` arithmetic, stdlib growth beyond the frozen set (§14) | Phase 6 / post-v0.1 |
| Structural typing beyond exact records, reflection | not planned for v0.1 |

---

## 2. Decision Log — D-90 … D-103, D-156, D-157

| ID | Decision | Chosen | Where |
|----|----------|--------|-------|
| D-90 | Type universe | **closed set (04 D-16/D-22/D-31/D-32) + internal-only types (`Predicate<T>`, field references, directions, `null`, synthesized records); no `float`/`any`/user generics/function types; `T??` = `T?`; records inferred, never written** | §3 |
| D-91 | Assignability | **exact match modulo `int→decimal`, `email→string`, `T→T?`, `null→T?`; `decimal(p,s)` targets scale-convert half-up; nothing else converts implicitly** | §4 |
| D-92 | Inference & contexts | **local inference; params/returns annotated; `let`/`const` infer; homogeneous promotion inside lists/`match`; context-less `null`/`{}`/`[]`/`failure(...)` = E-WPX230 + hint** | §5 |
| D-93 | Nullability & narrowing | **`T?` as `T` = E-WPX231; `??` typing fixed; narrowing only for locals/parameters in five contexts, invalidated by assignment** | §6 |
| D-94 | Operators & equality | **no truthiness (E-WPX234); comparison/equality operand table; incomparable = E-WPX235; arithmetic mismatch = E-WPX230; `Result`/`Query`/`void` have no equality** | §7 |
| D-95 | Numerics & decimal scale | **03 §3.6d scale table as typing; `int` division truncates; const zero divisor E-WPX232, runtime zero divisor E-WPX236** | §8 |
| D-96 | Conversion intrinsics | **fallible ⇒ `T?`; literal args compile-parsed (bad literal E-WPX261); `string(v)` domain fixed; no `bool(x)`** | §9 |
| D-97 | Calls & constructors | **positional only; wrong count/order = E-WPX260; class constructors = fields in declaration order; models not constructible; unknown method/field = E-WPX230** | §10 |
| D-98 | Records & synthesis | **exact-key structural records (no width subtyping); `validate`/`select`/attributes/envelope/`failure` synthesize records; `create` compatibility is a special rule; duplicate key = E-WPX262** | §11 |
| D-99 | `match` typing | **subjects int/string/bool/email/`Result`/`T?` thereof; literal/`_`/`success(x)`/`failure(x)` patterns; expression arms unify, statement arms independent; exhaustiveness E-WPX233** | §12 |
| D-100 | Query & model API typing | **`Query<T>`/`Predicate<T>`/field-ref/direction internal typing; model API frozen incl. `Type.refresh(id)` and `instance.refresh()`** | §13 |
| D-101 | Core methods & value contexts | **04 §3.11 frozen set; list/map indexing ⇒ `V?`/`T?`; map-index assignment only; iteration and template-output typing fixed** | §14 |
| D-102 | Boundary typing | **whitelist entries type as (signature + adapter + status); unverified ⇒ E-WPX211 warning; `unsafe php` interior untyped, crossing ⇒ E-WPX253 warning** | §15 |
| D-103 | Type-error codes | **E-WPX230–236 formalized single-meaning; new E-WPX259 (invalid type form), 260 (argument count/order), 261 (invalid literal conversion), 262 (duplicate record key)** | §16 |
| D-156 | Endpoint boundary type | **endpoint bodies have an internal `EndpointOut` result type: a `Result<T>` *or* a serializable value; `failure(...)` and raw success values coexist; `?` is legal** | §11.6, §17.5 |
| D-157 | Output/envelope/model boundaries | **`bool` is not template-renderable; envelope = `{ items, page, per_page, total }`; `post_meta` query/lock is E-WPX268 (3.5); a nullable model field may be omitted from `create` (fills `null`); E-WPX236 is the only runtime code** | §11.3/§11.5/§14.3/§16 |

**Cost classification:** assignability (D-91), narrowing (D-93), equality/no-truthiness (D-94), decimal scale (D-95), record/`create` typing (D-98), query row typing (D-100) are **locked** — they shape user programs and generated code. Inference details (D-92), the new diagnostic codes (D-103), and boundary-typing restatements (D-102) are **formalization-only**: they pin down what 04 left implicit without changing any approved program's meaning. No decision adds syntax.

---

## 3. Type Universe (D-90)

### 3.1 Written types

A type is formed by the grammar (3.1 §5.8): a base type with any number of `?` suffixes, where `decimal(p, s)` is the scaled form. The v0.1 universe is **closed**:

| Category | Types | Notes |
|---|---|---|
| Primitives | `int`, `string`, `bool` | value semantics |
| Refined | `email`, `datetime`, `decimal`, `decimal(p, s)` | `email` refines `string` (§4); `datetime` immutable (04 D-27); `decimal(p, s)` is a scaled decimal (§8) |
| Nullable | `T?` for any `T` above/below | **`T??` normalizes to `T?`** |
| Generics | `list<T>`, `map<K, V>`, `Result<T>`, `Query<T>` | the only generic forms; wrong arity ⇒ **E-WPX259** |
| Void | `void` | legal **only** as an `fn` return type (explicit or omitted) and as `Result<void>` (§3.3) |
| Instances | class and model type *names* | from declarations in scope (05 §3.3 visibility decides *which* names resolve; unresolved ⇒ scope errors, not type errors) |
| Records | `{ k₁: T₁, … }` | **inferred/synthesized only — never written** (§3.2) |

There is **no `float` and no `any`** (04 D-16). Written `float`/`any` as a type is **E-WPX259** (3.1 §5.8 anticipates this: rejected by 3.3, not by the grammar). There are no function types, no closures, no user-defined generics, and no variance in v0.1 (04 §3.6/§7).

### 3.2 Record types are never written

The grammar's type production (3.1 §5.8) has no record-type form, so a record type can never be annotated. Records arise only by inference or synthesis (§11): record literals, `validated()`, `select` rows, the endpoint envelope, block `attributes`, and the `failure` payload. A synthesized record type is written in this document's prose as `{ name: string, email: email }` for readability; that spelling is **not** source syntax.

### 3.3 Internal-only types

These types exist for checking but have **no user-writable annotation**; writing one in a declaration is **E-WPX259**, using a value of one outside its home context is **E-WPX230**:

| Internal type | Home context | Written by users as |
|---|---|---|
| `Predicate<T>` | the `where(...)` argument (§13) | never |
| field reference `Type.field` | `where`/`select`/`order` arguments, declaration metadata (3.2 §9.6) | only in those positions |
| sort direction | the second `order(...)` argument: `Order.asc` / `Order.desc` | only there |
| `null` (the unit type) | compared/`??`-combined/assigned to a `T?` target (§4–§6) | the literal `null` |
| synthesized records (§11) | their synthesizing construct | never (see §3.2) |

### 3.4 The `void` rule, clarified

04 §3.1's table shorthand ("`void` — legal only as `Result<void>`") means *as a type argument*. Formally: `void` is legal as (a) an `fn` return type — explicit `fn mark_paid(): void` (03 §3.3) or the omitted-return default — and (b) `Result<void>`. Everywhere else (`let x: void`, a `void` parameter or field, `list<void>`, `map<string, void>`, `Query<void>`) is **E-WPX259**. A `void` *value* (the result of `save()?`, a `void` call) may appear only as an expression statement or a `return` in a `void` context; using it as an operand, argument, or initializer is **E-WPX230**.

---

## 4. Assignability (D-91)

"Assignability" is the one relation used at every expected-type position — annotation, argument, return, assignment (variable/field/map-index), record field (in the §11 contexts), list element/push item, and `match`-arm unification (§12). `A` is assignable to `B` iff one of:

| Rule | Statement |
|---|---|
| **Exact** | `A` and `B` are the same type (generics compared structurally: `list<int>` ≠ `list<string>`; instances by nominal identity) |
| **Widening** | `A = int`, `B = decimal` or `decimal(p, s)` — the *one* implicit subsumption (04 D-17) |
| **Refinement** | `A = email`, `B = string` (04 D-27). The reverse, `string → email`, is **never** assignable — it requires `email(v)` or `validate` (§9/§11) |
| **Nullability-in** | `B = T?` and (`A = T`, or `A` assignable to `T`, or `A = null`). `A = T?` is assignable only to `T?` itself |
| **Decimal scaling** | `A` is any decimal type (or `int`, above) and `B = decimal(p, s)`: assignable, with a **scale conversion** (round half-up to `s`) applied on assignment (§8). `B = decimal` (bare) is scale-preserving: the value's carried scale travels unchanged |
| **Records** | both records with **exactly the same keys**, each field assignable (recursively). No width/depth subtyping beyond per-field assignability: extra or missing keys are E-WPX230 outside the §11 special contexts |

Everything else is **not assignable** ⇒ **E-WPX230** (with a hint naming the expected type where the checker can). In particular there is **no** `string → int/decimal/datetime/email` coercion (use the §9 intrinsics), **no** `decimal → int` (no implicit truncation), **no** truthiness coercion (§7), **no** unpacking of `T?` (§6), and **no** record↔map interchange (§11).

`decimal(p, s)` validity: `p ≥ 1` and `0 ≤ s ≤ p`, else **E-WPX259**. Precision `p` is a schema width (model fields); exceeding it is **not** a type error in v0.1 — enforcement, if any, is a 3.5/database matter (§8).

---

## 5. Inference and Expected-Type Contexts (D-92)

### 5.1 Where types come from

| Form | Type source |
|---|---|
| Function/filter parameters | their annotations — **required** (grammar) |
| `fn` return | the annotation; **omitted ⇒ `void`** (03 §3.2). A value-returning `return` in a `void` function, or a bare `return` in a non-void function, is E-WPX230 (a *missing* return on some path is E-WPX225, 3.2 §7.1) |
| `let` / `const` | inferred from the initializer; an annotation, if present, must be assignable-from the initializer (§4) |
| Literals | `int` (INT), `string` (STRING), `bool`, `null` ⇒ the internal null type. **There are no decimal literals** — `1.5` is E-WPX110 (3.1 §3.5); use `decimal("1.5")` (§9) |
| Calls | the callee's declared/registry signature (§10/§15) |
| `success(v)` | `Result<T>` with `T` from `v`; `success()` ⇒ `Result<void>` |
| `failure(code, msg)` | `T` **context-inferred** from the expected type (return/annotation/argument). With no expected `Result<T>`, E-WPX230 + hint *"annotate `let r: Result<T> = …`"* |
| List literal `[a, b, …]` | `list<T>` where `T` is the elements' unified type (§5.2); empty `[]` needs an expected `list<T>` |
| Record literal `{ k: v, … }` | the record of the fields' inferred types; duplicate key ⇒ **E-WPX262** |
| `{}` | context-typed only: an expected `map<K, V>` or record; otherwise E-WPX230 + hint *"annotate"* (04 §3.6) |
| `match` (expression position) | the arms' unified type (§12) |
| Block expression `{ … }` | the type of its last expression-statement, else `void` (3.2 §7.3) |
| `validated()` / `select` rows / envelope / `attributes` / `failure` payload | synthesized records (§11–§13) |
| `input(name)` | `string?` — the raw request value, unconverted (03 §4.3; type fixed here: an absent or non-scalar request value reads as `null`, generation in 3.5). Passing it to a model write is E-WPX212 (3.2 §10.6), a separate check |

### 5.2 Homogeneous promotion

Inside a list literal and across expression-position `match` arms, element/arm types are **unified** rather than required identical: the unified type is the least type (§4) that every element/arm is assignable to, using only these promotions — `int`+`decimal(…)` ⇒ any decimal (§8 for scale), `email`+`string` ⇒ `string`, `T`+`T?` ⇒ `T?`, `T`+`null` ⇒ `T?`. If no such type exists (e.g. `[1, "x"]`, records with different keys in expression arms), the construct is **E-WPX230**. Promotion never applies across a *declared* boundary: `let xs: list<decimal> = [1, decimal("2")]` is fine because the annotation is the expected type and each element is *assignable* to it (§4) — unification is just the inferred-annotation case of the same rule.

### 5.3 Expected-type propagation (summary)

The checker propagates an expected type into: initializers (against annotations), arguments (against parameters), returns, assignments, `match` arms (against each other and any outer expected type), list elements (against an annotated element type), record fields (in §11 contexts), `success(v)`/`failure(…)` (from the expected `Result<T>`), and `{}`/`[]`/`null` (adoption). There is **no other inference**: no generic type inference beyond these constructors, no return-type inference, no unification across statements.

---

## 6. Nullability, `??`, `?`, and Narrowing (D-93)

### 6.1 Using nullable values

`T?` = a `T` or `null`. Using a `T?` where `T` is required — as an argument, operand, member-access receiver, index, or assignment to a `T` target — is **E-WPX231**. There is no implicit unwrap. `Student.find(id): T?` therefore cannot be dereferenced until narrowed (§6.3) — the guard in 03 §3.5's `student_name` trace (§17.1).

### 6.2 `??` and `?` typing

| Form | Typing |
|---|---|
| `a ?? b`, `a: T?`, `b: T` | `T` |
| `a ?? b`, `a: T?`, `b: T?` (or `b: null`) | `T?` |
| `a ?? b`, `a: T` (non-null) | `T` (`b` still type-checked against `T`/`T?`; it is evaluated only if `a` were null — never — per 3.2 §5, but its *type* must still conform) |
| `a ?? b`, `a` not nullable and `b` unrelated | E-WPX230 |
| `e?`, `e: Result<T>` | `T` (legality of context/operand: E-WPX220, 3.2 §8.3) |
| `e?`, `e: Result<void>` | `void` (§3.4) |

`??` is right-associative (3.1 §6). In `a ?? b`, `a` is *narrowed to `T`* on the right-hand evaluation path only in the trivial sense that `b` is reached exactly when `a` is null; no flow fact about `a` survives the expression (use a guard for that, §6.3).

### 6.3 Flow narrowing — the complete list

A `T?` **local variable or parameter** is treated as `T` in exactly these contexts (04 §3.3, formalized):

1. the `else` branch of `if x == null { … } else { … }`, and after such an `if` when the `then` branch exits;
2. the `then` branch of `if x != null { … }`;
3. the right operand of `&&` when the left proves `x != null` (`x != null && p(x)`);
4. the right operand of `||` when the left proves `x != null` (`x == null || p(x)`);
5. the remainder of the enclosing block after a guard whose branch **exits** (`return`, `?`-failure propagation is control flow, `continue`, `break`).

Rules: narrowing is **invalidated by any assignment to `x`** (the new value's type re-derives it: assigning a `T` re-narrows, assigning a `T?` un-narrows). Only locals and parameters narrow — **field accesses (`a.b`), map/list elements (`m[k]`, `xs[i]`), and call results never narrow**, even after a null test on the same expression. `let y = x` does not transfer narrowing to `y` unless `x` was already narrowed at the copy (value semantics, 3.2 §6.4). A `match` on a `T?` value does not narrow the variable in other arms.

---

## 7. Operators, Equality, and Truthiness (D-94)

### 7.1 Boolean contexts — no truthiness

`if`/`while` conditions, `!`, `&&`, and `||` require `bool`; anything else is **E-WPX234** (04 D-20). There is no truthiness coercion from `int`/`string`/`T?` or anything else.

### 7.2 Arithmetic and concatenation

| Operator | Operand types | Result | Else |
|---|---|---|---|
| `a + b` | `int × int` | `int` | — |
| | `decimal/decimal(p,s) × (decimal or int)` (int widens) | decimal, scale per §8 | — |
| | `string × string` (email counts as string, §4) | `string` | — |
| `a - b`, `a * b`, `a / b` | `int × int` | `int` (`/` truncates toward zero, §8) | — |
| | decimal × (decimal or widened int) | decimal, scale per §8 | — |
| any of the above | anything else (`string * int`, `bool + int`, `T?` operands, …) | — | **E-WPX230** + hint |

Nullable operands are never arithmetic operands: `T? + T` is first an E-WPX231 (use `??` or narrow), and the checker reports the more specific code where both could apply. There is no `%` operator in v0.1 (3.1 §3.6) and no unary minus (3.1 §6).

### 7.3 Comparisons and equality

Ordering (`< <= > >=`) is defined for `int`, decimal (with int widening), and `datetime` operands of compatible types; equality (`== !=`) is defined by this table (04 §3.4, extended by D-98 for records):

| Operands | `==`/`!=` | Ordering |
|---|---|---|
| same primitive (`int`/`string`/`bool`) | value equality | `int` only* |
| `decimal × decimal`, `decimal × int` | numeric, scale-insensitive (§8) | allowed |
| `email × string` (either order) | compared **as strings** | E-WPX235 |
| `T? × T`, `T? × null`, `null × null` | allowed; null ≠ any `T`; `null == null` is `true` | E-WPX235 |
| `datetime × datetime` | instant equality | allowed |
| `list<T> × list<T>`, `map<K,V> × map<K,V>` | structural, element-wise (vendored helper, 3.5) | E-WPX235 |
| records with identical keys | structural, field-wise | E-WPX235 |
| class/model instances (same type) | **identity** | E-WPX235 |
| `Result`, `Query`, `void`, functions (none exist) | **no equality** — use `match` | E-WPX235 |

\* String *ordering* (`"a" < "b"`) is not in any approved example; equality is. To keep the checker conservative, ordering on `string`/`email`/`bool` operands is E-WPX235 in v0.1 (recorded in Appendix A.4). Bool ordering likewise.

Any comparison/equality whose operands are not covered above — cross-type (`int == string`), ordering on unordered types, equality on `Result`/`Query` — is **E-WPX235** (never silently `false`, never PHP-loose).

---

## 8. Numerics and Decimal Scale (D-95)

### 8.1 Integers

`int` arithmetic stays `int`; integer `/` truncates toward zero (`7 / 2 = 3`, `-7 / 2 = -3` via `0 - 7`). Overflow behaviour is a 3.5 generation matter, not a type rule (§20).

### 8.2 Decimal scale typing (03 §3.6d, formalized)

Every decimal *value* carries a scale. Where operand static types fix the scales, the static result scale is known; where a bare `decimal` flows, the same rule applies to the carried scales at runtime (generation is 3.5):

| Operator | Result scale | Rounding |
|---|---|---|
| `a + b`, `a - b` | `max(s₁, s₂)` | none (exact) |
| `a * b` | `s₁ + s₂` | none (exact) |
| `a / b` | `max(s₁, s₂)` | **half-up** (away from zero), explicit |
| comparisons | `bool` | none; equality is scale-insensitive (`1.0 == 1.00`) |

An `int` operand widens to scale 0 before the rule applies. Assignment/argument/return conversion to a `decimal(p, s)` target rounds half-up to `s` (§4). An unannotated decimal literal — `decimal("1.50")` — carries scale = digits after the point in the input (§9).

### 8.3 Division by zero

| Case | Verdict |
|---|---|
| divisor is a compile-time-known zero (int `0`, or a literal-parsed `decimal("0")`-style literal) | **E-WPX232** — compile error, anywhere it appears |
| divisor is any other expression | the generated code checks it: zero ⇒ **E-WPX236**, a checked runtime failure at the division site (REST ⇒ 500-class error response; hook/filter/render ⇒ the callback aborts) — mechanics 3.5, policy here (04 §3.5) |

Division-by-zero is a *program error*, not a domain failure: it is never a `Result` (04 D-18). Code that must tolerate a zero divisor guards with `if b == 0` (§6.3 narrowing does not apply — the guard is the visible check).

---

## 9. Conversion Intrinsics (D-96)

The only conversions in WPX are these intrinsics and the §4 relations. There is no `bool(x)` — truth comes from comparisons and predicates only (04 §3.5).

| Intrinsic | Signature | Literal argument | Runtime failure |
|---|---|---|---|
| `int(s)` | `int?` | compile-parsed ⇒ `int` | `null` |
| `int(i)` | `int` (identity) | — | infallible |
| `decimal(s)` | `decimal?` | compile-parsed ⇒ `decimal`, scale from input | `null` |
| `decimal(i)` (`i: int`) | `decimal` scale 0 | — | infallible |
| `decimal(d)` (`d: decimal`) | `decimal` (identity, scale carried) | — | infallible |
| `datetime(s)` | `datetime?` | compile-parsed ⇒ `datetime` | `null` |
| `email(s)` | `email?` | compile-parsed ⇒ `email` | `null` |
| `string(v)` | `string` | infallible for `v ∈ {int, decimal, datetime, email, string}` | — |

Rules:

- **Literal arguments are parsed at compile time.** A string-*literal* argument that parses yields the non-null type (`decimal("0")`, `int("42")`); one that does not parse is **E-WPX261** (invalid literal conversion) at the call site. Only non-literal strings yield `T?`.
- Accepted input *formats*: `int` — an optionally-signed decimal integer with no fraction/exponent; `decimal` — a decimal numeral (optional sign, digits, optional fraction); `datetime` — ISO-8601 with offset or WP `Y-m-d H:i:s`, normalized to UTC (06 §3.9); `email` — valid address format (the exact predicate is 3.4/3.5, the *typing* is here).
- Everything not in the table is E-WPX230: `int(decimal)`, `string(bool)`, `string(list|map|record|instance|Result|Query)`, `email(int)`, `bool(anything)`, `datetime(int)`, etc. (`string(decimal)` uses the value's carried scale, 03 D-10.)
- Intrinsics compose with narrowing/`??` normally: `int(id)?`… no — `let n = int(id)` is `int?`; guard or `?? 0` it (§17.5). The postfix `?` operator is *not* applicable to intrinsic results (they are `T?`, not `Result` — E-WPX220).

`decimal(p, s)` *type* syntax (3.1 §5.8) and the `decimal(v)` *intrinsic* are different productions that share a spelling; context (type position vs expression position) decides, exactly as the grammar states (3.1 §5.4 note).

---

## 10. Calls, Constructors, and Method Resolution (D-97)

### 10.1 Calls

- Arguments are **positional only** (no named arguments, 03 §3.2); each argument must be assignable to its parameter type (§4).
- **Wrong argument count is E-WPX260**: too many, or too few (a missing required parameter). Parameters may have constant-literal defaults (`param = literal`, 3.1 §5.4), trailing-optional; supplying fewer than the required prefix is fine, supplying a *defaulted* parameter positionally is also fine (it overrides).
- **Required-after-optional is E-WPX260** in a parameter list and in a class's field list (04 §3.6/§3.7): a parameter/field with a default may not precede one without.
- Calling a non-callable value (an `int`, a record, …) is E-WPX230. Calling an *unknown bare name* is the symbol-tier diagnostic (E-WPX211 warning / E-WPX254 allowlist failure, §15), not a type error — the checker only type-checks calls it can resolve.

### 10.2 Constructors

- **Class** instances: `ClassName(args…)` — positional in **field-declaration order**; defaulted fields are trailing-optional (omittable from the end). Reordering fields *is* a breaking change to call sites (04 §3.7) — there is no named-argument escape hatch in v0.1.
- **Model** instances are **never** constructed with `ModelName(…)` — E-WPX230 + hint *"use find/create"* (04 §3.7/§3.8). Models come from §13's API.
- A class field default (`= expr`, 3.1 §5.4) is type-checked against the field type in a context with no `self` and no locals; it is evaluated per construction (generation is 3.5). A `const` class field is immutable after construction (assignment E-WPX221, 3.2 §6).

### 10.3 Method and field access

`.` resolves by receiver kind (3.2 §7.2):

| Receiver | `.name` means | Failure |
|---|---|---|
| a **type name** | model API / query starters (§13), `Order.asc\|desc` (§3.3), field references in query positions (§13) | instance method called on the type ⇒ E-WPX230 (needs an instance)* |
| a **value** | field read (typed by the field) or method call (declared signature) | unknown field/method on a known type ⇒ **E-WPX230** |
| a **record** | field read of a synthesized/explicit key | missing key ⇒ E-WPX230 (e.g. reading an unselected `balance`, §13) |

\* User-declared class/model methods are instance methods (`self` receiver); there is no static-method syntax in v0.1 (3.1 §5.4 has no `static`).

Visibility is decided before typing (05 §3.3, 3.2 §4.1): a name the current package cannot see at all is a scope error (E-WPX221/E-WPX245), never a type error. `pub` on a type exports its fields in v0.1 (04 D-24); there is no field-level `pub`.

---

## 11. Records and Synthesized Types (D-98)

### 11.1 Record typing

A record literal's keys are static; its type is inferred field-wise (§5.1). Duplicate keys in one literal are **E-WPX262**. Record assignability is exact-keys (§4). Records are *values*: field assignment on a record-typed local (`r.name = "x"`) is a typed place (§10.3 receiver rules apply to the write; the type must be assignable to the field type). There is no `record.to_map()` in v0.1 (04 §7).

### 11.2 `validate` synthesis

An endpoint `validate` block synthesizes a record type from its declarations (3.2 §10.6/§14): each field's type is `email` if its constraint atoms include `email`, else `string` (the v0.1 constraint atoms produce only those two field types). `validated()` returns exactly that record — `validated().name: string`, `validated().email: email` — and is assignable per §4 (so an `email` field flows into a `string` field position, never the reverse). Model-field `validate` constraints do not change the field's declared type; they are the storage invariant (3.2 §9.2), checked at writes, not a typing input.

### 11.3 `create` compatibility (a special record rule)

`Type.create(record)` does **not** use plain record assignability (§4). Its argument record is compatible iff:

1. every key is a model field that is **neither `primary` nor `auto`** — an unknown/`primary`/`auto` key is E-WPX230 (a typo'd key is a compile error: mass-assignment protection, 04 §3.12);
2. every value is assignable to that field's declared type (§4 — including `int → decimal(p, s)` scaling, and `null` into a `T?` field);
3. every remaining (omitted) field is fillable: it has a `default:`, has an `auto:`, **or is nullable (`T?`) — a nullable field with no default is filled with `null`** — else the call site is E-WPX216 (3.2 §9.3.1).

A dynamic `map<…>` argument is never a valid `create` argument (E-WPX230). `Student.create(validated())` is the canonical case: the synthesized record's keys ⊆ writable fields, types match, the rest fills from `default`/`auto`.

**`post_meta` models (D-157).** The same `create` compatibility applies, but storage is WordPress meta (strings): `decimal(p,s)` precision and `datetime` database typing are not enforced by a column (3.5 §10). A `post_meta` model has **no query/lock surface**: `T.all()`, any `Query<T>` chain, and `T.lock(id)` are **E-WPX268** (a `post_meta` "row" is a post, not a SQL row WPX can filter safely; 3.5 §9/§10). `find`/`find_or_fail`/`create`/`save`/`refresh` remain available. Precision overflow for table models likewise remains a 3.5/database matter, not a type error (§4/§8).

### 11.4 Model field defaults

A model field's `default:` is a **literal** (grammar, 3.1 §5.4) checked against the field type by either of two routes: (a) plain §4 assignability (`"active"` → `string` field; `5` → `decimal` field by widening); or (b) — the extension evidenced by `balance: decimal(10, 2) { default: "0" }` (03 §4.2) — a *string literal* for an `int`/`decimal`/`datetime`/`email` field that **parses** under the corresponding §9 intrinsic (checked at compile time). This parse route is what lets a string literal satisfy an `email` field (plain assignability refuses `string → email`, §4). A literal satisfying neither route is **E-WPX261**.

### 11.5 Other synthesized records

| Construct | Synthesized type |
|---|---|
| `.select(f₁, f₂, …)` row | `{ f₁: T₁, f₂: T₂, … }` from the model fields (§13) |
| endpoint envelope (`paginate:` + `Query`) | `{ items: list<row>, page: int, per_page: int, total: int }` (3.2 §10.7; `total` = unpaginated count, 3.5 §8) |
| block `attributes` | `{ attr₁: T₁, … }` from the `attributes { … }` declarations; a defaulted attribute's type is its declared type (3.2 §12.2) |
| `failure(code, msg)` payload bound in `match` | `{ code: string, message: string }` (§12) |

### 11.6 The endpoint boundary type (`EndpointOut`) (D-156)

An endpoint body is neither a declared function nor a `void` block; it is a special context whose implicit result type is the internal, **unwritable** type `EndpointOut`. A `return e` (or a body that falls through) in an endpoint body is accepted iff `e` is one of:

1. a `Result<T>` where `T` is boundary-serializable (3.5 §8) — `success(v)` or `failure(code, msg)`; or
2. a boundary-serializable value: `int`/`string`/`email`/`decimal`/`datetime`/`bool`, `list<S>`/`map<K,V>`/record of serializable values, a model/class instance, or `Query<T>`; or
3. `null` or `void` (falls through ⇒ empty 200).

`EndpointOut` is **not** assignable to any declared type and cannot be written (`let x: EndpointOut` is E-WPX259). It exists only to type `return` in an endpoint body. This resolves the apparent conflict in §17.5: `return failure("invalid_id", …)` is a `Result<T>` arm (1) and `return Student.find_or_fail(id)?` is a raw serializable value arm (2); both are legal, and `?` is legal because 3.2 §8.3(ii) permits it in an endpoint body. At the boundary, `Result` success serializes its value, `Result` failure becomes a `WP_Error` (status per 3.5 §8), a `Query` is evaluated (with the envelope when `paginate:` is declared), and any other value serializes directly (3.2 §10.7).

---

## 12. `match` Typing (D-99)

### 12.1 Subjects and patterns

Matchable subjects (04 D-28): `int`, `string`, `bool`, `email` (treated as its string base for literal patterns), `Result<T>`, and `T?` of those. Decimal, datetime, instances, lists, maps, records, and `Query` are **not** matchable in v0.1 — using one as a subject is E-WPX230 (use `if`/`==`).

Patterns (grammar 3.1 §5.7): a literal of the subject's base type, `_`, `null` (for `T?` subjects), and the constructor patterns `success(x)` / `failure(x)` — the only destructuring in v0.1. A literal pattern whose type is not comparable to the subject is E-WPX230; a constructor pattern on a non-`Result` subject is E-WPX230.

### 12.2 Bindings

- `success(x)` on `Result<T>` binds `x: T` in that arm only; on `Result<void>`, only `success(_)` is legal (`success(x)` would bind a `void` — E-WPX230).
- `failure(e)` binds `e: { code: string, message: string }` (§11.5) in that arm only.
- `_` binds nothing (3.2 §6.2). Bindings are fresh per arm execution and mutable within the arm (3.2 §6).

### 12.3 Exhaustiveness and arm typing

- Exhaustiveness: `_` is required unless the arms provably cover the subject — provable for `bool` (`true` + `false`) and `Result` (`success` + `failure`). Anything less is **E-WPX233** (04 §3.9).
- **Expression position:** all arms must unify to one type (§5.2 promotion allowed; otherwise E-WPX230). The `match` type is that unified type (or the expected type from context, §5.3).
- **Statement position:** arms may have different types (including `void` blocks, §7.3 of 3.2); the `match` value is `void` and may be discarded as a statement.
- Duplicate/unreachable arms are **allowed** (first match wins, 3.2 §5.4) — no diagnostic in v0.1.

---

## 13. Query and Model-API Typing (D-100)

Behaviour (evaluation positions, laziness, envelope) is 3.2 §9; this section freezes the *signatures*.

### 13.1 The model API

For a model `T` (all ids are `int` — table models have an `int` primary, post-meta identity is the post id, 3.2 §9.2):

| Signature | Type | Notes |
|---|---|---|
| `T.all()` | `Query<T>` | |
| `T.find(id: int)` | `T?` | argument must be `int` (assignable; `int?` ⇒ E-WPX231) |
| `T.find_or_fail(id: int)` | `Result<T>` | |
| `T.create(record)` | `Result<T>` | §11.3 compatibility, not plain assignability |
| `T.lock(id: int)` | `Result<T>` | legality inside `transaction`: E-WPX238 (3.2 §8.4) |
| `T.refresh(id: int)` | `Result<void>` | type-receiver form (see below) |
| `instance.save()` | `Result<void>` | |
| `instance.refresh()` | `Result<void>` | instance-receiver form (see below) |

**`refresh`, both forms (reconciliation).** 03 §3.5's table lists `instance.refresh()` while 03/3.2's hook example calls `Student.refresh(post_id)` (Appendix A.3). Both forms are frozen: the **type form** takes the id and re-reads that row; the **instance form** takes no argument and re-reads the instance's row into it. Each returns `Result<void>`; a missing row is a failure in both.

Business methods declared in the model body are ordinary instance methods (§10.3) — `course.is_full()` (§17.2).

### 13.2 Query chains

`Query<T>` methods (returning `Query<T>`/`Query<record>` unless noted):

| Method | Typing |
|---|---|
| `.where(p: Predicate<T>)` | `p` must be a *predicate* (§13.3); a plain `bool` is E-WPX230 + predicate hint. Returns `Query<T>` |
| `.select(f₁, f₂, …)` | each `fᵢ` a field reference of `T`; duplicate field ⇒ **E-WPX262**; changes the row type to the synthesized record (§11.5). A second `.select` ⇒ E-WPX238 (3.2 §9.4) |
| `.order(field, dir)` | `field` a field reference of the **model `T`** — even after `.select(...)` shortened the row (3.2 §16.4 orders a selected query by an unselected field); `dir` ∈ {`Order.asc`, `Order.desc`}. Returns the current `Query<…>` |
| `.page(page: int, per_page: int)` | both args `int` (not `T?`); returns `Query<row>` |
| `.limit(n: int)` | `n` an `int`; returns `Query<row>` |

`page`+`limit` on one chain, and repeated `page`/`limit`, are E-WPX238 (3.2 §9.4). At an *evaluation position* (3.2 §9.4) `Query<R>` evaluates to `list<R>`; at an endpoint return with `paginate:` it evaluates to the envelope record (§11.5). Reading a field that `select` excluded from a yielded record is E-WPX230 (§10.3) — the §4.8 privacy rule, type-enforced.

### 13.3 Predicates and field references

A `Predicate<T>` is built only by: a comparison whose **left side is a field reference of `T`** (`Student.status == "active"`) — operators `== != < <= > >=` with the right side an ordinary expression assignable/comparable to the field type under §4/§7 (SQL semantics at runtime, 3.2 §9.4) — optionally combined with `&&`/`||` of predicates (parenthesized freely). `!pred` is not a predicate form in v0.1 (E-WPX230 + hint). A field reference used anywhere except a query argument or declaration metadata is E-WPX230 (3.2 §9.6); `Order.<anything-but-asc/desc>` is E-WPX230.

---

## 14. Core Methods, Indexing, Iteration (D-101)

### 14.1 The frozen v0.1 core method set (04 §3.11)

| Receiver | Methods (signatures) |
|---|---|
| `string` | `length(): int` · `slice(start: int, end: int): string` · `trim(): string` · `lower(): string` · `upper(): string` · `contains(needle: string): bool` · `starts_with(prefix: string): bool` · `split(sep: string): list<string>` |
| `list<T>` | `length(): int` · `get(index: int): T?` · `contains(item: T): bool` · `push(item: T): void` |
| `map<K, V>` | `get(key: K): V?` · `has(key: K): bool` · `keys(): list<K>` · `values(): list<V>` |
| `int` | `to_string(): string` |

Frozen for v0.1; growth is post-v0.1 with whole-example justification (04 §3.11). Arguments follow §4 assignability (so `contains` on `list<decimal>` accepts an `int` — it widens). `string.length()` counts **Unicode code points** (consistent with `validate` length, 3.2 §14); `slice` indices are code-point indices (bounds behaviour is 3.5, §20). Calling any other method on these receivers is E-WPX230 (§10.3). Sanitizer chains (`trim.strip_tags`) are typed `string → string` per stage in the `sanitize` block (04 §3.11 note), not method calls.

### 14.2 Indexing

| Form | Type | Rules |
|---|---|---|
| `m[k]` read, `m: map<K, V>` | `V?` (missing key = `null`) | `k` assignable to `K` |
| `m[k] = v` | statement | `k` ≤ `K`, `v` ≤ `V` (§4), else E-WPX230 |
| `xs[i]` read, `xs: list<T>` | `T?` (out of range = `null`, like `get`) | `i: int` |
| `xs[i] = v` | — | **E-WPX230** in v0.1 (list index assignment is not a typed place; use `push` or rebuild — 3.2 §6.4) |
| `s[i]`, record index `r["k"]` | — | E-WPX230 (no string/record indexing in v0.1; use `slice`/`.field`) |

### 14.3 Iteration and output contexts

- `for x in e`: `e` must be `list<T>` (binding `x: T`) or a `Query<R>` evaluated in place (binding `x: R`, 3.2 §9.4). Iterating a `map` directly, a `string`, or any non-list is E-WPX230 — maps iterate via `m.keys()`/`m.values()` (04 §3.6).
- **Template output** (3.2 §12.3): a bare output expression or markup attribute value may be `string`, `email`, `int`, `decimal`, or `datetime` (rendered via the §9 `string(...)` conversion at generation, 3.5). `bool` is **not** renderable: `string(bool)` does not exist (§9), and rendering `true`/`false` as text would be an invented coercion — map it explicitly to a string (e.g. `match flag { true => "Yes", false => "No" }`, §12). Outputting a `bool`, `list`/`map`/record/instance/`Result`/`Query`/`void` is E-WPX230 — serialize explicitly outside the template.

---

## 15. Boundary Typing: Whitelisted Natives and `unsafe php` (D-102)

This section restates the type-facing parts of 06 §3.5–§3.6/§3.10 (approved) as rules a checker applies; it adds no new policy.

### 15.1 Whitelist entries

Each registry entry types as **symbol + signature + adapter + status** (06 §3.5; 04 D-33):

- The **signature** is the call's type (e.g. `get_post_type(int): string?`). Arguments follow §4 assignability against it.
- The **adapter** is part of the entry, per-entry and mandatory: `none` (the declared type is taken as-is) · `false_to_null` (a PHP `false` failure becomes `null` — hence the declared type is `T?`) · `wp_error_to_result` (a `WP_Error` return becomes `Result<T>`). A wrong/absent adapter is a registry defect (E-WPX254/259-class, 06 §3.12), never silently inferred at a call site.
- **Status:** `verified` (recorded audit) types normally. `unverified` (generated/best-effort) emits the existing **E-WPX211** warning at use — a signature is never silently presented as proven (04 §3.5; S-3).
- Guards are nullable-only and non-fatal: for an entry declared `T?`, a runtime type mismatch yields `null`, never a thrown error (06 §3.6). That is *runtime* behaviour; the static type at the call site is simply the declared `T?`.

### 15.2 `unsafe php`

The block interior is **untyped** (3.2 §13): no WPX rule looks inside it. The boundary is typed in exactly one place — the enclosing declaration: a raw PHP `return` crossing the declared return type is **E-WPX253** (warning, unchecked) (06 §3.2). WPX locals bound in keep their declared types *in the documentation sense only*; assignments inside the block never write back and are never checked (3.2 §13.2). This is the one deliberate hole in the checker (C3, 04 §5): `unsafe php` exits the type system, visibly.

---

## 16. Type-Error Registry (D-103)

### 16.1 Codes formalized here (04 D-14…D-33 era, meanings now pinned)

| Code | One meaning | When |
|---|---|---|
| **E-WPX230** | Type mismatch — a value of type `A` used where `B` is expected and `A` is not assignable to `B` (§4), incl. unknown field/method on a known receiver, calling a non-callable, constructing a model, plain-`bool` `where(...)`, non-predicate argument, context-less `null`/`{}`/`[]`/`failure(...)`, `string`-literal into an `email` target | compile |
| **E-WPX231** | Nullable used as non-null — a `T?` where `T` is required (argument, operand, receiver, index, assignment target type) | compile |
| **E-WPX232** | Constant division by zero — compile-time-known zero divisor (§8.3) | compile |
| **E-WPX233** | Non-exhaustive `match` — arms do not provably cover the subject (§12.3) | compile |
| **E-WPX234** | Non-`bool` in a boolean context — `if`/`while` condition, `!`, `&&`, `\|\|` (§7.1) | compile |
| **E-WPX235** | Incomparable comparison/equality operands — cross-type, unordered-type ordering, or equality on `Result`/`Query`/`void` (§7.3) | compile |
| **E-WPX236** | Runtime division by zero — non-constant zero divisor, checked at the arithmetic site (§8.3) | runtime |

**E-WPX236 is the only runtime code in this registry.** Every other type code above (and 259–262) is a compile-time rejection; E-WPX236 is the one checked-at-execution failure and is not reported by the checker. *All* other rows in §18 labelled with a code are compile errors except row 14's runtime consequence.

### 16.2 New codes (3.3)

| Code | One meaning | When |
|---|---|---|
| **E-WPX259** | Invalid type form — unknown type name (incl. `float`/`any` used as types), wrong generic arity, `void` in an invalid position, invalid `decimal(p, s)` (`p < 1` or `s > p`), internal-only type (`Predicate<T>`) written in a declaration | compile |
| **E-WPX260** | Argument count/order mismatch — too many/few call (or constructor) arguments (§10.1); required parameter/field after an optional one | compile |
| **E-WPX261** | Invalid literal conversion — a literal argument that does not parse for a fallible intrinsic (§9), or a model `default:` literal unconvertible to the field type (§11.4) | compile |
| **E-WPX262** | Duplicate record key — a repeated key in a record literal, or a repeated field in `.select(...)` (§11.1/§13.2) | compile |

### 16.3 Existing codes used by this document

These keep their meanings from their owning milestones; 3.3 does not redefine them: E-WPX110/E-WPX117 (decimal-point literal / `extends` — 3.1), E-WPX211 (unverified symbol), E-WPX212 (raw `input()` to model layer), E-WPX213 (unused `Result`), E-WPX216 (`create` cannot fill a field), E-WPX220 (`?` misuse), E-WPX221 (binding/name), E-WPX225 (missing return), E-WPX238 (query-chain misuse), E-WPX241/E-WPX242/E-WPX245 (duplicate/unresolved/non-`pub` names — 05), E-WPX253/E-WPX254/E-WPX256/E-WPX257 (native boundary/`unsafe php` — 06), E-WPX251 (artifact-global collisions — 05), **E-WPX268 (`post_meta` model queried/locked — 3.5 §9/§10)**.

**Range note:** 03 defines 201, 210–220; 04 allocated 230–236; 05 allocated 240–251; 06 allocated 252–258 and left 259+ free; 3.2 filled 221–229 and 237–239. 3.3 formalizes 230–236 without changing any meaning and allocates only 259–262.

---

## 17. Valid Type Traces (design-level, by inspection)

Adapted from 04 §4's 12 hand traces, updated for 3.1/3.2 (no `1.5` literals, `Student.refresh` signatures per §13.1, `int(id)` explicit). All are **untested** — no checker exists (Phase 5.3).

### 17.1 Narrowing (`student_name`, 03 §3.5)

```rust
fn student_name(student_id: int): string? {
    let student = Student.find(student_id)     // Student?
    if student == null {                        // T? × null ✓ (§7.3); condition bool ✓ (§7.1)
        return null                             // null → string? ✓ (§4)
    }
    return student.name                         // narrowed ✓ (§6.3 case 5) → string ≤ string? ✓
}
```

### 17.2 Transaction + records (`enroll`, 03 §7)

```rust
fn enroll(student_id: int, course_id: int): Result<Enrollment> {
    transaction {
        let student = Student.lock(student_id)?        // Result<Student> → Student ✓ (§6.2)
        let course = Course.find_or_fail(course_id)?   // Result<Course> ✓
        if student.balance < course.fee {              // decimal < decimal → bool ✓ (§7.3)
            return failure("insufficient_balance", "Insufficient balance.")
            // failure T inferred from declared Result<Enrollment> ✓ (§5.1)
        }
        student.balance = student.balance - course.fee // decimal − decimal; exact assignment ✓ (§4)
        student.save()?                                // Result<void> → void statement ✓ (§3.4)
        Enrollment.create({ student: student.id, course: course.id })?
        // record { student: int, course: int } vs writable fields ✓ (§11.3); Result<Enrollment> ✓
    }
    return success(Enrollment.of(student_id, course_id))  // user fn (capstone helper), Result<Enrollment> ✓
}
```

### 17.3 Class construction + literal conversion (`Invoice`, 03 §3.3)

```rust
let inv = Invoice("INV-1", decimal("100"))   // positional fields; paid defaulted ✓ (§10.2)
                                             // decimal("100") literal-parsed → decimal ✓ (§9)
inv.mark_paid()                              // (): void ✓; explicit void return ✓ (§3.4)
inv.paid                                     // bool ✓
```

### 17.4 Query select + privacy (03 §4.3)

```rust
endpoint GET "/students" {
    permission: capability("edit_posts")
    paginate: default 20, max 50
    return Student.where(Student.status == "active")          // Predicate<Student> ✓ (§13.3)
        .select(Student.id, Student.name, Student.email)      // Query<{ id: int, name: string, email: email }> ✓
        .order(Student.created_at, Order.desc)                // model fieldref after select ✓ (§13.2)
        .page(page, per_page)                                 // int, int ✓
    // → envelope { items: list<record>, page: int, per_page: int } ✓ (§11.5)
    // reading .balance on a yielded row would be E-WPX230 ✓ (§10.3)
}
```

### 17.5 Path parameter conversion (3.2 §10.3)

```rust
endpoint GET "/students/{id}" {
    permission: capability("edit_posts")
    let student_id = int(id)              // string → int? ✓ (§9); id narrowed by the guard (§6.3)
    if student_id == null {
        return failure("invalid_id", "Student id must be an integer.")
        // ✓ EndpointOut arm (1): context-inferred Result<T> (§11.6)
    }
    return Student.find_or_fail(student_id)?   // int ✓ → Student; EndpointOut arm (2) via §11.6
}
```

### 17.6 `match` constructor patterns (03 §3.5)

```rust
fn describe(student_id: int): string {
    return match Student.find_or_fail(student_id) {   // Result<Student> material ✓ (§12.1)
        success(s) => s.name,                         // s: Student → string ✓ (§12.2)
        failure(e) => "Error: " + e.message,          // e: { code, message } → string ✓
    }                                                 // arms unify string ✓; Result covered ✓ no E-WPX233
}
```

### 17.7 Value semantics + annotated empty map (02 Sc.8)

```rust
fn balance_report(ids: list<int>): Result<map<string, decimal>> {
    let totals: map<string, decimal> = {}        // context-typed {} ✓ (§5.1)
    for id in ids {                              // id: int ✓ (§14.3)
        let student = Student.find(id)           // Student?
        if student == null { continue }          // guard exits → narrowed after ✓ (§6.3 case 5)
        totals[student.name] = student.balance   // map set: K=string, V=decimal ✓ (§14.2)
    }
    return success(totals)                       // Result<map<string, decimal>> ✓
}
```

### 17.8 POST validate typing (03 §4.3)

```rust
endpoint POST "/students" {
    permission: capability("edit_posts")
    csrf: core
    sanitize {
        name: trim.strip_tags
        email: lower.trim
    }
    validate {
        name: required string(2, 100)
        email: required email
    }
    return Student.create(validated())
    // validated(): { name: string, email: email } ✓ (§11.2)
    // keys ⊆ writable ✓; types exact ✓; balance/status → default/auto ✓ (no E-WPX216)
}
```

---

## 18. Failure Matrix (type rules)

Each row is checked by inspection against the rules above; no checker exists yet.

| # | Program fragment | Verdict | Why |
|---|---|---|---|
| 1 | `let x: int = "hi"` | **E-WPX230** | string not assignable to int (§4) |
| 2 | `let x: decimal = 1` | ✅ (widens) | the one widening (§4) |
| 3 | `let x: string = 1` | **E-WPX230** | int→string is never implicit (§4/§9) |
| 4 | `let e: email = validated().name` | **E-WPX230** | string→email refinement reversed (§4) |
| 5 | `let e: string = validated().email` | ✅ | email→string refinement (§4) |
| 6 | `fn f(xs: list<int>): int { return xs.get(0) }` | **E-WPX231** | get returns `int?` (§6.1) |
| 7 | `return xs.get(0) ?? 0` in 6 | ✅ `int` | `??` with `int` fallback (§6.2) |
| 8 | `if student { … }` (student: Student) | **E-WPX234** | no truthiness (§7.1) |
| 9 | `if attempts < MAX_PAGE { … }` (int) | ✅ `bool` | ordering on int (§7.3) |
| 10 | `student.name < "m"` | **E-WPX235** | string ordering undefined (§7.3) |
| 11 | `balance == 0` (decimal × int) | ✅ | widening in equality (§7.3) |
| 12 | `name + 1` (string × int) | **E-WPX230** | arithmetic mismatch (§7.2) |
| 13 | `let x = 1 / 0` | **E-WPX232** | constant zero divisor (§8.3) |
| 14 | `let x = a / b` (b a parameter) | ✅ compiles; zero ⇒ **E-WPX236** at runtime | checked runtime div0 (§8.3) |
| 15 | `let x = int("abc")` | **E-WPX261** | literal does not parse (§9) |
| 16 | `let x = int(some_string)` | ✅ `int?` | non-literal ⇒ fallible (§9) |
| 17 | `let x: float = 1` | **E-WPX259** | no float type (§3.1) |
| 18 | `fn f(): list<void> { … }` | **E-WPX259** | void only as return/`Result<void>` (§3.4) |
| 19 | `Invoice("INV-1")` (2 required fields) | **E-WPX260** | too few constructor args (§10.1) |
| 20 | `Student({ name: "A" })` | **E-WPX230** | models are not constructible (§10.2) |
| 21 | `Student.create({ nam: "A" })` (typo key) | **E-WPX230** | unknown writable key (§11.3) |
| 22 | `Student.create({ name: "A", name: "B" })` | **E-WPX262** | duplicate record key (§11.1) |
| 23 | `match status { "active" => 1 }` (no `_`) | **E-WPX233** | string subject needs `_` (§12.3) |
| 24 | `match Student.find(1) { success(s) => s.name }` | **E-WPX230** | subject `T?` is not `Result` for constructor patterns — wait: `T?` *is* matchable by literals/`_` (§12.1), but `success(...)` needs a `Result` subject |
| 25 | `.select(Student.id, Student.id)` | **E-WPX262** | duplicate selected field (§13.2) |
| 26 | reading `row.balance` after `.select(id, name)` | **E-WPX230** | key not in the synthesized record (§10.3) |
| 27 | `let xs = [1, "x"]` | **E-WPX230** | no unified element type (§5.2) |
| 28 | `let m = {}` (unannotated) | **E-WPX230** + hint | context-less empty literal (§5.1) |
| 29 | `xs[0] = 5` (list index assignment) | **E-WPX230** | not a typed place in v0.1 (§14.2) |
| 30 | `for k in some_map { … }` | **E-WPX230** | no direct map iteration; use `.keys()` (§14.3) |
| 31 | `Student.find(1).name` (no narrowing) | **E-WPX231** | `T?` receiver dereference (§6.1) |
| 32 | `decimal(10, 2) * decimal(10, 2)` assigned to a `decimal(10, 2)` field | ✅ (rounds to scale 2) | result scale 4, target scaling (§8.2) |
| 33 | `td { student.is_full }` (`bool` output) | **E-WPX230** | `bool` is not template-renderable (§14.3) |
| 34 | `PostModel.all().where(PostModel.status == "x")` on a `post_meta` model | **E-WPX268** | `post_meta` has no query surface (§11.3; 3.5 §9) |
| 35 | `PostModel.lock(1)` on a `post_meta` model | **E-WPX268** | `post_meta` has no row lock (§11.3; 3.5 §10) |
| 36 | `T.create({ name: "A" })` where `note: string?` is omitted | ✅ | nullable omitted field fills `null` (§11.3) |

Row 24 is stated carefully: `Student?` **is** a legal `match` subject (literal/`_`/`null` patterns, §12.1) — the error is the `success(...)` pattern on a non-`Result` subject.

---

## 19. Traceability

| Type rule | Source |
|---|---|
| Type set, no float/any, `T??` collapse, value semantics | 04 §3.1 (D-16, D-27) |
| Params/returns annotated, `let` infers, widening as subsumption | 04 §3.2 (D-14, D-15) |
| `T?` misuse, `??`, narrowing contexts/invalidation | 04 §3.3 (D-19, D-30) |
| No truthiness; equality table incl. email/`T?`/decimal-int | 04 §3.4 (D-20, D-21) |
| One widening everywhere; int division; failure categories; div0 232/236; adapters | 04 §3.5 (D-17, D-18, D-33); 03 §3.6d |
| Generics, `Result<void>`, indexing, `{}` context, optional params | 04 §3.6 (D-22, D-23) |
| Positional field constructors; plugin-private/`pub`; no inheritance/interfaces | 04 §3.7 (D-23…D-25) |
| class vs model divider | 04 §3.8 (D-26) |
| Matchable subjects, constructor patterns, exhaustiveness, arm typing | 04 §3.9 (D-28) |
| Conversion intrinsic signatures; literal parsing | 04 §3.10/§3.5 |
| Frozen core method set; sanitize stage typing | 04 §3.11 (D-29) |
| Records; `validate` synthesis; `create` record rule | 04 §3.12 (D-31) |
| `Query<T>`/`Predicate<T>`/`select` rows; evaluation positions; envelope | 04 §3.13 (D-32); 3.2 §9 |
| Structural equality helper cost; vendored helpers (`Result`/`Decimal`/`Util`/`Query` — the last two owned by 3.5) | 04 §3.14; 03 §3.6a; 3.5 §6 |
| Type forms (`decimal(p,s)`, `T??` lexing, no float literal) | 3.1 §3.5/§5.8/§6 |
| Scopes/bindings the checker assumes; `?` legality; model structural rules; pipeline synthesis points | 3.2 §§6–13 |
| Whitelist signature+adapter+status; guards nullable-only; `unsafe` crossing | 06 §3.5/§3.6/§3.10 (§15 here) |
| Codes 230–236 (meanings pinned) | 04 §3.4–§3.6/§3.9/§3.12 |
| Codes 259–262 | **D-103** (this document) |
| Endpoint `EndpointOut`; bool output; envelope `total`; `post_meta` model boundaries | **D-156/D-157** (this document); 3.2 §10.7; 3.5 §8–§10 |

---

## 20. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| Escape contexts, sanitizer whitelist, capability/CSRF typing impact, block-attribute missing-value guard policy | **3.4 Security Semantics** |
| `Decimal` helper generation, `Util::same` mechanics, SQL for predicates/queries, scale-carrying representation, integer overflow, `slice` bounds, `decimal(p, s)` precision enforcement, HTTP/envelope serialization | **3.5 Compilation Rules** |
| E-WPX236 boundary behaviour in every context (REST shape shown in 04 §3.5) | **3.5** |
| Whitelist registry *contents* (generated signatures, audits) | Phase 6 (06 §3.5 process applies) |
| Variance, user generics, unions beyond `T?`, function types, extra patterns, `for (k,v) in map`, `record.to_map()`, named args, interpolation | post-v0.1 |
| Inheritance + interfaces (needs a driving example) | post-v0.1 (04 D-25) |
| `datetime` arithmetic, stdlib growth beyond §14.1 | Phase 6 / post-v0.1 |
| String ordering (`"a" < "b"`) | post-v0.1 (no approved example; §7.3) |
| Parser/checker recovery, diagnostic formatting | Phase 4.3 |
| `post_meta` query surface (SQL-expressible filters on meta) | post-v0.1 (E-WPX268 until then) |
| `decimal(p, s)` precision overflow at writes | Phase 6.4 with migration (3.5 §10) |

---

## 21. Acceptance Status (honest)

| Criterion | Status |
|---|---|
| Type universe + notation (incl. internal types, `void` clarification) | ✅ |
| Assignability (widening/refinement/nullability/scaling/records) | ✅ |
| Inference + expected-type contexts; homogeneous promotion | ✅ |
| Nullability, `??`/`?`, narrowing (5 contexts + invalidation) | ✅ |
| Operator/equality/truthiness tables | ✅ |
| Decimal scale typing + div-by-zero (232/236) | ✅ |
| Conversion intrinsics + literal parsing | ✅ |
| Calls/constructors/arity/method resolution | ✅ |
| Records + all synthesized types + `create` rule + model defaults | ✅ |
| `match` typing | ✅ |
| Query/Predicate/field-ref/direction typing; model API frozen | ✅ |
| Core methods, indexing, iteration, output contexts | ✅ |
| Whitelist/`unsafe php` boundary typing | ✅ |
| 3.1/3.2 type deferrals resolved or re-deferred with destinations | ✅ |
| New codes single-meaning and non-colliding (259–262; 230–236 pinned) | ✅ |
| Valid traces checked against approved docs (by inspection) | ✅ |
| Failure matrix exercises each new/pinned code | ✅ |
| Cited by section ID only | ✅ |
| No new language surface added | ✅ |
| Executed/verified by a checker | ❌ **untested** until Phase 5.3 — no compiler exists |
| Reviewed and approved by owner | ✅ approved by owner (Dec 2026) |
| Milestone 3.3 marked complete | ✅ complete on approval |

---

## Appendix A — Issues found in approved docs (resolved here by decision, or recorded)

1. **04 §3.1 lists `1.5` as a decimal literal; 3.1 §3.5 makes `1.5` E-WPX110** (hint: use `decimal("1.5")`). 3.1 is the later, approved grammar and governs: there are no decimal literals (§5.1). The 04 table entry is a superseded sketch.
2. **04 §3.1's "`void` legal only as `Result<void>`" vs 03 §3.3's explicit `fn mark_paid(): void`.** Read as a statement about *type arguments* (§3.4): `void` returns (explicit or omitted) and `Result<void>` are legal; every other position is E-WPX259.
3. **`refresh` receiver mismatch.** 03 §3.5's added row says `instance.refresh()`; 03 §4.4's hook example and 3.2 §11.5 call `Student.refresh(post_id)`; 3.2 §9.3's table says `instance.refresh()`. §13.1 freezes **both** forms (`Type.refresh(id)` and `instance.refresh()`), each `Result<void>` — the only reading under which all approved examples type-check.
4. **String ordering is undecided in 04** (equality yes, `<` no example). §7.3 makes string/email/bool ordering E-WPX235 in v0.1 — conservative, deferrable post-v0.1 without breaking programs (nothing approved uses it).
5. **Record equality is absent from 04 §3.4's table.** §7.3 adds it (structural, field-wise, like maps) — the only coherent extension of the map rule to fixed-key records.
6. **`string(v)`'s accepted domain is unstated in 04** ("infallible"). §9 fixes it to `{int, decimal, datetime, email, string}`; `string(bool)`/`string(list)` etc. are E-WPX230. Recorded as a 3.3 decision (D-96).
7. **`order(...)` after `select(...)` by an unselected field** (3.2 §16.4 orders by `created_at` after selecting `id/name/email`). §13.2 formalizes field references as *model-level*, independent of the projection — resolves the apparent contradiction in favour of the example.
8. **`decimal(p, s)` precision enforcement is nowhere specified.** §4/§8: `p` validity is a type-form check (E-WPX259 for `p < 1`/`s > p`); precision *overflow* at writes is deferred to 3.5/database semantics, not a type error.
9. **`list` index read (`xs[i]`) joins 04 §3.6's map-index rule by symmetry** (`T?`, like `get`); list index *assignment* is E-WPX230 per 3.2 §6.4's pointer to 3.3 (§14.2). 04 itself only specied map indexing.
10. **Class field defaults** are full `expr` in the grammar (3.1 §5.4) but "constant-literal" for *parameters* (04 §3.6). §10.2 keeps the split: parameters literal-only (grammar), class-field defaults arbitrary expressions typed in an empty context. No approved example distinguishes them beyond literals.
11. **3.2 §9.3.1's `create` fill order** (E-WPX216 at the call site) and **§11.3's compatibility rule** here compose: §11.3 governs *which keys may appear and their types*; 3.2 governs *how missing keys fill*. Neither restates the other.
12. **No claim of zero contradictions or verified execution.** Items 1–11 are recorded, not hidden. All type claims are design-level and untested until a checker exists (Phase 5.3).
13. **Endpoint `return` had no single type.** 3.2 §8.3 permits `?` in endpoints and §10.7 permits raw values and `Result`s, but §17.5 mixed `return failure(...)` with `return <Student>`, which no single declared `Result<T>`/`T` type admits. §11.6 introduces the internal `EndpointOut` type (D-156) — the only reading under which 3.2's boundary table and the approved path-parameter example both type-check. It is unwritable and adds no surface.
14. **`bool` output was admitted into templates by §14.3 while §9 forbids `string(bool)`.** §14.3 now excludes `bool` (D-157); render a string instead. This also aligns 3.4 §8.3's output list.

---

*Next: 3.4 Security Semantics — escape contexts, `raw`/`link` warnings, sanitizer/capability/CSRF policy, admin/block permission requirements, and the `unsafe php` output-warning policy this document cites without deciding.*
