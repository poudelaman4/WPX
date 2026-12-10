# WPX Language Specification — 3.2 Language Semantics

**Version:** 0.1 (Approved)
**Phase:** 3 — Language Specification
**Status:** ✅ Approved (v0.1 approved by owner as drafted)
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved) · `02-syntax-exploration.md` v0.6 (evidence) · `03-syntax-design.md` v0.3.3 (approved — construct meaning, endpoints, lifecycle) · `04-type-system.md` v0.3 (approved — values, nullability, queries, equality) · `05-packages-modules.md` v0.3 (approved — imports, module level, lifecycle ownership) · `06-native-interop.md` v0.2 (approved — `unsafe php`, adapters) · **`01-formal-grammar.md` v0.3 (approved — block `permission` production)**

> **Errata pointer:** approved text is unchanged. Where a Phase 3 review refinement contradicts a row below, **Appendix B** supersedes that row (it does not reopen the milestone). Read Appendix B alongside §§4, 8–12.

> **What this document is:** the **normative semantics** of WPX v0.1 — what every approved construct *means*, in what order it evaluates, what a declaration does at load versus at request time, how scopes and bindings work, how the endpoint pipeline runs, how queries and persistence behave, and the semantic checks the grammar deliberately leaves out. It resolves the items 3.1 deferred: path-parameter binding/typing (D-72), template v0.1 limits (D-74), the canonical `validate` spelling, and the semantic gaps recorded in 3.1 §11.
>
> **What it is not:** type checking, inference, `==`/truthiness typing, record/query typing (**3.3 Type Rules**), escaping contexts, sanitizer/capability/CSRF policy, `unsafe php` output warnings (**3.4 Security Semantics**), WPX→PHP output shapes, generated file layout, serialization formats, HTTP status code selection (**3.5 Compilation Rules**), supported versions and migration policy (**3.6 Compatibility Rules**). Where a rule belongs to another milestone, this document cites it instead of deciding it twice.

> **v0.1 approval note (decisions taken here, D-76…D-89):**
> 1. **Evaluation is strict left-to-right, once**, with `&&`/`||` short-circuiting and `??` lazy; no observable reordering or memoisation (D-76).
> 2. **Scopes are lexical**; nested shadowing is allowed, same-scope redeclaration is an error; function parameters are mutable; `_` binds nothing (D-77).
> 3. **Path parameters bind as immutable `string` locals**; `{name}` matches one non-empty path segment; conversion is explicit (`int(id)`), never implicit (D-78).
> 4. **`params:` binds typed request locals** from `WP_REST_Request::get_param`; only types with a defined conversion intrinsic are bindable; missing/default/nullable/400 rules are fixed (D-79).
> 5. **The endpoint pipeline is fixed:** core authentication → `permission` → `csrf` → `params`/`paginate` → `sanitize` → `validate` → body → boundary (D-80).
> 6. **Hook/filter parameters are boundary assertions**, not converted; a filter must return on every path; hooks are `void` at the boundary (D-81).
> 7. **Templates evaluate in document order**; `table of` evaluates its expression once and its paired `columns` block runs once per row; v0.1 has no `if`/`for` inside a template (D-82).
> 8. **`Query<T>` is a lazy description** evaluated at list positions; `select` yields records, not model instances; `create`/`save`/`lock`/`refresh` semantics and model structural rules are fixed (D-83/D-84).
> 9. **Module-level bindings are load-time constants**; registrations run in import order, depth-first; lifecycle follows 03 §4.2/§4.8 (D-85).
> 10. **`transaction` commits only on normal completion**; every early exit (`return`, `?`, `failure`) rolls back; a raw PHP `return` inside `unsafe php` in owned flow is E-WPX256 (D-86).
> 11. **`unsafe php` is snapshot-in / no-write-back**; values leave only by `return` (D-87).
> 12. **`validate` spellings are equivalent; the canonical formatter form is space-joined** (`required string(2, 100)`), with the dotted form accepted (D-88).
> 13. **New semantic codes E-WPX221–229 and 237–239** are allocated; no existing code changes meaning (D-89).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Define what every approved WPX v0.1 construct means and how it executes or compiles, resolve the semantic items 3.1 deferred, and define the semantic checks/error codes needed for a compiler to accept or reject a program deterministically. |
| **Deliverables** | D-76…D-89 · execution model (§3) · declarations vs. runtime (§4) · evaluation order and short-circuit (§5) · scopes/bindings/assignment (§6) · functions/control flow/`match` (§7) · `Result`/`?`/`transaction` (§8) · models/queries/persistence (§9) · endpoints/path params/`params`/pipeline (§10) · hooks/filters (§11) · admin/blocks/templates (§12) · `unsafe php` semantics (§13) · canonical `validate` spelling (§14) · semantic error registry (§15) · valid examples and failure matrix (§16–§17) · traceability (§18) · deferrals (§19) · acceptance (§20) · Appendix A |
| **Dependencies** | ✅ 01 v0.3 · ✅ 02 v0.6 · ✅ 03 v0.3.3 · ✅ 04 v0.3 · ✅ 05 v0.3 · ✅ 06 v0.2 · ✅ 3.1 v0.3 · **produces:** 3.3 Type Rules, 3.4 Security Semantics, 3.5 Compilation Rules, 3.6 Compatibility Rules, Phase 4.1 architecture, Phase 5 compiler, Phase 6 runtime |
| **Acceptance criteria** | ① every construct in 03 §3–§4 and every import/visibility rule in 05 §3.2–§3.3 has a defined meaning ② 3.1 §11's semantic deferrals are resolved or explicitly re-deferred with a destination ③ evaluation order, scope rules, registration order, and endpoint pipeline are deterministic ④ path parameters and `params` binding are fully specified ⑤ query/model/persistence meaning is complete enough to implement ⑥ every new error code is single-meaning and outside existing ranges ⑦ valid examples trace to approved docs; the failure matrix exercises each new code ⑧ citations are by section ID only ⑨ no new language surface is added |
| **Testing** | Semantics are checked by **inspection and traces** against 03/04/05/06 and 3.1 (no compiler exists yet). Walk §5's evaluation-order traces, §6's scope traces, §8's transaction trace, §10's pipeline trace, §12's template trace, and §16's examples; run the §17 failure matrix by hand. Design-level claims remain **untested** until Phase 5 (compiler) and Phase 7 (benchmarks). No claim of "verified by execution" is made. |

---

## 1. Scope: Decides vs Defers

**Decides now:** the execution model and phases (§3) · declarations vs. runtime and lifecycle (§4) · evaluation order/short-circuit (§5) · scopes, shadowing, bindings, assignment (§6) · function/call/control-flow/`match` meaning (§7) · `Result`, `?`, `transaction` semantics (§8) · model structural rules, queries, persistence (§9) · endpoint pipeline, path parameters, `params`, `paginate`, `sanitize`/`validate` meaning, response boundary (§10) · hooks/filters (§11) · admin pages, blocks, templates (§12) · `unsafe php` binding/return semantics (§13) · canonical `validate` spelling (§14) · semantic error codes E-WPX221–229, 237–239 (§15).

**Defers:**

| Topic | Goes to |
|---|---|
| Type checking, inference, widening, nullability narrowing, `==`/truthiness typing, record/query typing, match arm unification | **3.3 Type Rules** |
| Escape contexts, `raw`/`link` warnings, sanitizer whitelist, capability checks, CSRF combinations, admin/block permission requirements, `unsafe php` output warning policy | **3.4 Security Semantics** |
| WPX→PHP output shapes, serialization formats, HTTP status selection, HTML table structure, `updated_at` automatic maintenance, query SQL generation, row-lock SQL, `post_meta` mapping details | **3.5 Compilation Rules** |
| Supported PHP/WordPress versions, migration policy, multisite, backwards-compatibility guarantees | **3.6 Compatibility Rules** / Phase 6 |
| Parser recovery, diagnostic formatting, source maps | Phase 4.3 |
| Lexer/parser/compiler implementation | Phase 4.1 / 5.1 |
| Gutenberg `edit` half | Phase 8 (D-12) |
| Typed WP object wrappers (`Post`, `User`, `Term`) | Phase 6 (06 D-52) |
| Template branching (`if`/`for` inside a template) and call-shaped output expressions | post-v0.1 (D-74) |
| String interpolation, block comments, non-empty map literals, named arguments, named constraint arguments | post-v0.1 (3.1 §11) |

---

## 2. Decision Log — D-76 … D-89

| ID | Decision | Chosen | Where |
|----|----------|--------|-------|
| D-76 | Evaluation order and short-circuit | **strict left-to-right, each operand once; `&&`/`\|\|` short-circuit; `??` lazy and right-associative; no reordering/memoisation** | §5 |
| D-77 | Scopes and bindings | **lexical block scopes; nested shadowing allowed; same-scope redeclaration error; parameters/loop/match/row bindings are fresh and mutable; module bindings package-scoped; endpoint-provided locals immutable; `_` binds nothing** | §6 |
| D-78 | Path parameters | **`{name}` binds an immutable `string` local; one non-empty path segment; no regex paths; conversion explicit; duplicate/collision errors** | §10.3 |
| D-79 | `params` binding | **typed request locals from WP `get_param`; only types with a conversion intrinsic; missing → default/`null`/400; malformed → 400; no `page`/`per_page` when `paginate` owns them** | §10.4 |
| D-80 | Endpoint pipeline | **core auth → `permission` → `csrf` → `params`/`paginate` → `sanitize` → `validate` → body → boundary; `sanitize` before `validate`** | §10.2 |
| D-81 | Hook/filter boundary | **positional WP arguments, declared arity; no coercion; hook boundary is `void`; filter must return on every path; `?` illegal** | §11 |
| D-82 | Template semantics | **document order; `table of` evaluates once; paired `columns` runs once per row; no `if`/`for`; output escaped by 3.4; `table of`/`columns` mismatch is an error** | §12.3 |
| D-83 | Query and persistence meaning | **`Query<T>` is a lazy description; evaluation positions fixed; `where` is SQL; `select` yields records; `page`/`limit` exclusive; `create`/`save`/`lock`/`refresh` meanings fixed** | §9 |
| D-84 | Model structural rules | **`storage` required; `table`/`primary` for tables; `post_type` for post-meta; `auto` is create-time only; model `validate` runs on every write** | §9.2 |
| D-85 | Module/load/lifecycle order | **module bindings are pure constants initialized before registrations; registrations in import order, depth-first; lifecycle per 03 §4.2/§4.8** | §4 |
| D-86 | `Result`/`?`/`transaction` exits | **`Result` must be consumed; `?` returns early on failure; transaction commits only on normal completion; every early exit rolls back; thrown PHP → rollback + failure (Result context) or rethrow** | §8 |
| D-87 | `unsafe php` binding/return | **snapshot-in, no write-back; values leave only by `return`; raw return in transaction/template is E-WPX256; crossing a declared type is E-WPX253** | §13 |
| D-88 | Canonical `validate` spelling | **dotted and space-joined forms are equivalent AND-lists; canonical formatter form is space-joined; constraint set fixed** | §14 |
| D-89 | Semantic error codes | **E-WPX221–229 and 237–239 allocated; existing codes keep their meanings** | §15 |

**Cost classification:** evaluation order (D-76), scopes (D-77), endpoint pipeline (D-80), query/persistence meaning (D-83/D-84), transaction exits (D-86), and `unsafe php` binding (D-87) are **locked** — changing them changes generated code, user programs, or security assumptions. Path-parameter string typing (D-78) is **locked for v0.1**; widening it later (e.g., a typed path parameter form) would be additive, but silently changing `string` to `int` would break programs. The canonical `validate` spelling (D-88) is **formatter-only**. The error codes (D-89) are stable identifiers. No decision adds syntax.

---

## 3. Execution Model

### 3.1 No WPX runtime engine

WPX compiles to PHP that runs inside WordPress. There is **no WPX interpreter and no WPX runtime engine** (NFR-01; 03 §3.6). Type information is compile-time; after lowering, values are PHP values (06 §3.8). The only emitted helpers are the small per-artifact `Result`, `Decimal`, and `Util::same` classes (03 §3.6a; 04 §3.14; 05 §3.5). Consequently:

- "Semantics" below means **compile-time checks plus the behaviour of the generated PHP**, not an abstract machine.
- A construct that has no runtime behaviour (a type, a model declaration, a function declaration) still has meaning: it populates the compile-time symbol table and, for registrable constructs, produces a load-time registration.
- Nothing is implicit at runtime: request values enter only through `params`, path parameters, `input()`, and `validated()` (03 §4.3); environment/native access is through whitelisted symbols or visibly `unsafe php` (06 §3.2).

### 3.2 Phases

| Phase | When | What happens |
|---|---|---|
| **Build** | Compiler run | Parse (3.1) → name resolution → type checking (3.3) → semantic checks in this document → lower to PHP (3.5) → emit the artifact. Imports are resolved depth-first from `entry`; output file order is sorted for determinism (05 §3.2/§3.5). |
| **Load** | WordPress includes the plugin bootstrap | Requirement gate first (05 §3.6): missing/incompatible required plugin → registration is skipped and an admin notice is shown (vanilla load), or activation is blocked. Then module-level bindings initialize (pure constants, §4.2), then registrable constructs register in import order (§4.3). |
| **Activation** | `register_activation_hook` (generated) | After the requirement check, `dbDelta` runs for every `storage: table` model in the build graph (app + libraries), idempotently (03 §4.2; 05 §3.1 D-48). No user-written activation code exists. |
| **Request** | REST request | The endpoint pipeline of §10.2 runs. |
| **Hook/filter** | WordPress action/filter | The registered callback runs (§11). |
| **Admin/block render** | Admin page view / block render | The `content`/`render` template runs (§12). |
| **Update** | Plugin update | Activation hooks do **not** run; `dbDelta` does not re-run. Post-launch schema changes are unsupported until migration lands (03 §4.2/§4.8; Phase 6.4). |
| **Deactivation** | Deactivation hook | No-op; data is preserved (03 §4.2/§4.8). |
| **Uninstall** | Generated `uninstall.php` | Reads `drop_on_uninstall` from the root header: `true` drops the build graph's tables/data; `false` (default) keeps them. `register_uninstall_hook` is not used (03 §4.2). |

### 3.3 What "executes"

- **Declarations** (types, functions, models, `postType`, `endpoint`, `hook`, `filter`, `admin_page`, `block`) have no statement-level runtime effect. They populate the symbol table and, for registrable constructs, register a callback/route at load.
- **Module-level bindings** (`const`/`let` at module level) initialize once at load from constant expressions (§4.2).
- **Function bodies** run only when called (by WPX code, an endpoint, a hook/filter, or a template).
- **Model declarations** are schema; model operations (`find`, `create`, `save`, …) are ordinary generated calls (§9).
- **Templates** render when their enclosing construct runs (§12).

### 3.4 Determinism

Evaluation order (§5), registration order (§4.3), and output file order (05 §3.5) are fixed. The compiler must not reorder side-effecting expressions, speculate calls, or memoise results. Two builds of the same sources and locks produce the same registrations and the same sorted output (05 §3.4/§3.5).

---

## 4. Declarations vs. Runtime

### 4.1 Declarations are package-scoped and order-independent

Top-level declarations belong to the **package** (05 §3.3), not to a file or to textual order. Within one package:

- A function/type/model declared anywhere is visible to every declaration in the package (subject to `pub` across packages, 05 §3.3). Calling a function declared later in the same file or in another file of the package is legal; recursion is legal.
- A file sees its **own declarations plus its imports**; there is no implicit same-directory visibility (05 §3.2).
- A library's non-`pub` declarations are invisible to consumers (E-WPX245, 05 §3.2/§3.3). A `pub` model exposes field access in v0.1; there is no field-level `pub` (04 D-25).
- Duplicate top-level names in one package are E-WPX241; duplicate/ambiguous imports are E-WPX241 (05 §3.2/§3.3). Cycles are E-WPX240.

Because modules are declaration-only and module initializers are constant expressions, declaration order has no runtime consequence (05 §3.7). This is what makes the order-independence true rather than conventional.

### 4.2 Module-level bindings

05 §3.7 permits `const` and `let` at module level **only with constant-expression initializers** — literals and pure intrinsics over literals (`const MAX_PAGE = 100`, `const TAX = decimal("0.07")`). No function calls, model access, or environment reads are allowed. A non-constant module initializer is **E-WPX237**.

- `const` is immutable; assignment to it is an error (E-WPX221).
- `let` at module level is a **package-scoped mutable binding** initialized once at load. It is visible to all code in the package. A function may assign to it; that is documented package-global state, not hidden magic. There is no module-level statement that assigns it at load.
- All module bindings initialize **before** registrations and before any request/hook can run. Because initializers are pure, their relative order does not matter (05 §3.7); the compiler may initialize in declaration order for reproducibility.
- Module level holds **no statements**; a statement at file top level is E-WPX114 (3.1 §5.2; 05 D-47). `unsafe php` at module level is also E-WPX114 (3.1 §5.10; 06 §3.2).

### 4.3 Registrations

Registrable constructs take effect at **load**, in deterministic order:

1. Imports are resolved **depth-first in import order** from `entry`; a file is included once (first occurrence wins) (05 §3.2).
2. Within each file, registrations occur in **declaration order**.
3. The registration kinds are: REST routes (`endpoint`), WordPress actions (`hook`), filters (`filter`), post types (`postType`), admin pages (`admin_page`), and blocks (`block`). Models do not register; their tables are created at activation (§3.2).
4. **Named imports bind only; bare imports register** (05 §3.2 D-36). Named-importing a file that declares registrable constructs emits **E-WPX248** (warning). A file that is unreachable from `entry` emits **E-WPX249** (warning). Bare + named on the same file is legal and idempotent.
5. Artifact-global names (table names, `postType` slugs, block `namespace/name`, REST paths, admin menu slugs) are unique across the whole build; a collision is **E-WPX251** (05 §3.3 D-46).

Registration order is the order in which side effects happen (e.g., the order of `add_action` calls). Output file order is sorted separately and must not be used to infer registration order (05 §3.2/§3.5). The requirement gate (05 §3.6) runs before any registration; if it fails, all registrations are skipped and the site keeps working with an admin notice.

### 4.4 Lifecycle

- **`storage: table`** models own a custom table. Activation runs `dbDelta` for every such model in the build graph, including library models (the root app owns lifecycle, 05 §3.1 D-48). `dbDelta` is idempotent; re-activation is safe.
- **`storage: post_meta`** models map a row to a post of the explicitly linked `postType` plus post meta (03 §4.2). Their identity is the post id; no `primary` field is declared (§9.2).
- **Plugin update** does not run activation hooks, so schema changes after launch are unsupported until migration lands (Phase 6.4; 03 §4.2/§4.8).
- **Deactivation** is a no-op.
- **Uninstall** drops tables/data only when the **root** app's `drop_on_uninstall` is `true` (default `false`); libraries cannot make this decision (05 §3.1 D-48).
- **Multisite** is deferred (03 §4.2/§4.8; 3.6).
- The top-level `plugin { }`/`header { }` shape and package kinds are 03 §4.1/05 §3.1; a library with a header or a registrable construct is E-WPX250.
- **Required header content:** `name`, `slug`, `version`, `requires` (with both `php` and `wordpress`), and `api` must be present and non-duplicated; `drop_on_uninstall` is optional (default `false`). A missing/invalid required entry is **E-WPX226** (§15; Appendix A.10).

### 4.5 Nothing runtime happens at module level

There are no module-level side effects beyond registration and pure binding initialization. Environment reads, model queries, native calls, and request access are impossible at module level (05 §3.7). All runtime work lives in functions, endpoints, hooks/filters, admin `content`, and block `render`.

---

## 5. Evaluation Order and Short-Circuit (D-76)

### 5.1 General rule

Expressions evaluate **left-to-right**, and **each subexpression evaluates once**, except where short-circuiting skips an operand (§5.2). The compiler must preserve this order for observable effects (function calls, native calls, `input()`/`validated()` reads, errors).

| Construct | Order |
|---|---|
| Binary operator `a OP b` | `a`, then `b`; then the operation |
| Method call `recv.m(a, b)` | `recv`, then `a`, then `b`; then the call |
| Function call `f(a, b)` | `a`, then `b`; then the call |
| Index `base[index]` | `base`, then `index`; then the lookup |
| List literal `[a, b]` | `a`, then `b` |
| Record literal `{ k: a, j: b }` | entries in source order: `a`, then `b` (keys are static) |
| Member read `base.field` | `base`; then the read |
| `match subject { … }` | `subject` once; then arms in source order until one matches |
| `a ?? b` | `a`; evaluate `b` only if `a` is `null` |
| `a && b` | `a`; evaluate `b` only if `a` is `true` |
| `a \|\| b` | `a`; evaluate `b` only if `a` is `false` |

### 5.2 Short-circuit and `??`

- `&&` and `||` are **boolean-only** and short-circuit (04 §3.4). The right operand is not evaluated when the left determines the result.
- Flow narrowing proven by the left operand applies to the right operand: in `x != null && p(x)`, `x` is narrowed to its non-null type inside `p(x)` (04 §3.3). In `x == null || p(x)`, the same applies when `x` is non-null.
- `??` is lazy and right-associative (04 §3.3): `a ?? b ?? c` is `a ?? (b ?? c)`. The right side is evaluated only when the left is `null`.
- There is no truthiness (04 §3.4): `if`, `while`, `!`, `&&`, and `||` require `bool`; a non-`bool` condition is a type error owned by 3.3.

### 5.3 Assignment order

Assignment is a **statement**, not an expression (3.1 §5.6). For `place = rhs`:

1. Evaluate the place's base and index expressions left-to-right (`m[key()]` evaluates `m` then `key()`; `self.f` evaluates `self`).
2. Evaluate `rhs`.
3. Store the value into the place.

Assignment yields no value. `f() = 1` and `1 = x` are syntax errors with a target hint (3.1 §5.6).

### 5.4 Construct order

- `if` evaluates its condition once, in order; only the selected branch runs. `else if` chains are tested top-to-bottom.
- `while` evaluates its condition before every iteration; the body runs only when the condition is `true`.
- `for x in e` evaluates `e` **once**, then iterates the resulting list in index order (§7.4).
- A block used as an expression evaluates its statements in order; its value is the last expression-statement (§7.3).
- `match` evaluates the subject once; arms are tested in source order; the first matching arm runs; there is no fallthrough (§7.5).
- Decimal operators evaluate both operands, then call the vendored `Decimal` helper with the compile-time scale (03 §3.6d). The helper call is not reordered.
- String `+` is left-associative and evaluates operands left-to-right (03 §3.2).

### 5.5 Errors are ordered too

A checked runtime failure occurs at its evaluation site and stops the expression/statement at that point. For example, a non-constant division by zero raises **E-WPX236** when the division is evaluated; later operands are not evaluated (04 §3.5). A `?` failure returns immediately when its operand is evaluated (§8.3). An exception thrown inside a native call propagates from the call site (§13).

### 5.6 Evaluation trace (design-level)

```rust
fn trace(): int {
    let a = side_effect("a")       // 1st
    let b = side_effect("b")       // 2nd
    return a + b                   // a then b (already values); sum
}

fn short(x: int?): bool {
    return x != null && is_positive(x)   // is_positive runs only when x != null; x is narrowed
}
```

The trace is checked by inspection; no compiler exists yet. The rule is order, not merely result: swapping `side_effect` calls would be a different program.

---

## 6. Scopes, Bindings, and Assignment (D-77)

### 6.1 Scope kinds

| Scope | What it contains | Visibility |
|---|---|---|
| **Package** | top-level declarations, module bindings, imported names | whole package (subject to `pub` across packages) |
| **File** | imports (before declarations) | the file; imports bind names into the file/package symbol table (05 §3.2) |
| **Function** | parameters and the function body block | the function body |
| **Block** | `{ … }` in a statement position (`if` branch, loop body, bare block, `match` arm block) | from declaration to the end of that block |
| **Loop body** | the `for` variable and body locals | one fresh scope per iteration |
| **Match arm** | constructor-pattern bindings and the arm expression | that arm only |
| **Template body** | the template's own scope; `table of … as r` binds `r` for its paired `columns` block | the template body / columns block |
| **Class/model body** | fields and methods (declarations) | the type; `self.` for instance access |

Function bodies, class/model bodies, and template bodies are **not** statement blocks in the grammar; they do not accept arbitrary statements. The distinction is fixed by 3.1 §5.6/§5.9 and is not reopened here.

### 6.2 Visibility

- A **local** binding is visible from the end of its declaration statement to the end of its enclosing block. It is not visible before its declaration and not visible outside its block.
- A **function parameter** is visible throughout the function body.
- A **loop variable** is visible only in the loop body; a **match pattern binding** only in its arm; an `as` row variable only in its paired `columns` block.
- **Top-level declarations and module bindings** are package-scoped and visible regardless of textual order (§4.1–§4.2).
- **Model/class fields are never bare identifiers.** Read via `self.field` or `instance.field`; query field references use `Type.field` in the documented query positions (§9.6). A bare field name is a name-resolution error (E-WPX221).
- **Endpoint-provided locals** are in scope in the endpoint body: path parameters, `params` names, and (when declared) `page`/`per_page`. `validated()` is in scope only when the endpoint declares `validate`; `input()` is always in scope in an endpoint body (03 §4.3). A use of an out-of-scope synthetic name is E-WPX221.
- **`self`** is bound in instance methods and refers to the current instance. It is not bound in functions, static-like contexts (none exist in v0.1), or module level. Bare `self` is not assignable (E-WPX221); `self.field = …` is legal.
- **`_`** is not a value and not an identifier. It is legal only as `let _` and as a pattern payload (`success(_)`); using it as a value is E-WPX221 (3.1 D-73).

### 6.3 Declaration, shadowing, and immutability

- `let name = expr` declares a mutable local; `const NAME = expr` declares an immutable local. Both require an initializer (3.1 §5.6); there are no uninitialized locals.
- **Same-scope redeclaration** of a local — two `let`/`const` declarations with the same name in one scope — is **E-WPX221**. This includes redeclaring a function parameter or a synthetic endpoint local at the endpoint body's top level.
- **Shadowing in a nested scope is allowed**: an inner block, loop body, match arm, or nested function-local may declare a name that shadows an outer local, parameter, or module binding. The inner binding is distinct; the outer binding is restored when the inner scope ends.
- `const` is immutable: assignment to it is **E-WPX221**. `let`, parameters, loop variables, match bindings, and `as` row variables are mutable bindings.
- **Endpoint-provided locals are immutable**: path parameters, `params` locals, and `page`/`per_page` cannot be assigned (E-WPX221). Copy to a new local to transform them. This preserves the documented clamp and keeps request-derived names honest.
- `let _ = expr` declares **no binding**; it evaluates `expr` for its effects and discards the value. It is the explicit discard for a `Result` (D-73; §8.2). `_` cannot be read.
- A field declaration duplicates are handled by the model/class rules (§9.2), not as local redeclaration.

### 6.4 Assignment

- `name = expr` assigns to a mutable local binding; `self.field = expr` assigns an instance field; `instance.field = expr` assigns through an instance; `m[key] = expr` sets a map entry; `list[index] = expr` is not a place (the grammar's `place` permits `self`/`IDENT` chains and indexing; list index assignment is not in the frozen method set and is a type error in 3.3).
- Assignment updates the **binding's own value**. `list`/`map` are value types: assignment, argument passing, and `=` copy-on-write; `push`/`m[k] = v` affect only the local copy (04 §3.1/§3.14). There is no aliasing.
- Assigning a decimal to a `decimal(p, s)` target rounds to `s`, half-up (03 §3.6d); assigning an `int` to a `decimal` target widens (04 §3.5). Other mismatches are E-WPX230 (3.3).
- Field assignment changes the **in-memory instance**; persistence requires `save()` (§9.3). Assignment does not write to the database.
- Module-level `let` assignment from a function updates the package-global binding (§4.2); it does not re-run the initializer.

### 6.5 Name resolution summary

Name resolution uses: local scopes (§6.1), the package symbol table (declarations + module bindings), and explicit imports (§4.1/05 §3.2). There is no implicit request scope and no implicit field scope. The semantic error for a name that is not in scope, a bare field, `_` as a value, or a same-scope redeclaration is **E-WPX221**. Type mismatches remain 3.3's errors.

---

## 7. Functions, Calls, Control Flow, and `match`

### 7.1 Functions

- Form: `fn name(params): ReturnType { … }`. Parameters are typed; the return type is required (04 §3.2). An omitted return type means `void` (03 §3.2).
- Parameters are **mutable local bindings** scoped to the function body; assignment to a parameter is legal and invalidates null narrowing (04 §3.3).
- Calls are **positional only**; there are no named arguments (03 §3.2; 3.1 §5.7). `f({ x: 1 })` passes one record value.
- Recursion is permitted. There are no closures, nested function declarations, overloads, or default parameter values beyond the approved constant-literal defaults (04 §3.6; 3.1 §5.4).
- A `void` function may fall off the end or `return` with no value. A non-`void` function must produce a value on every reachable path; otherwise **E-WPX225**.
- **Definite-return analysis** is conservative and structural: an `if` returns only if both the `then` and `else` branches return (or the function has a later return); a `while`/`for` may run zero times, so it never by itself guarantees a return; a `transaction` is a statement and does not guarantee a return; a `return` inside a block returns from the function, not the block. Unreachable statements after a guaranteed return are allowed (no error is assigned in v0.1).
- `render` and `filter` are non-void and follow the same rule (§11/§12). An endpoint body is exempt: falling off an endpoint returns an empty 2xx response (§10.7).

### 7.2 Calls and receivers

- Evaluate the receiver (if any) and then the arguments left-to-right (§5.1); then invoke.
- `.` resolves by receiver kind: on a **type** name it is a static/model call (`Student.find(1)`, `Order.desc`); on a **value** it is an instance field/method access (`student.name`, `invoice.mark_paid()`). Single `.` for both is the approved law (03 §5).
- Class instances are constructed positionally in **field-declaration order**; defaulted fields are trailing-optional (04 §3.7). Model instances are **not** constructed with `ModelName(…)`; they come from `find`/`find_or_fail`/`create`/queries (04 §3.8).
- `success(v)`/`failure(code, msg)` are ordinary calls typed by context (04 §3.2); `success()` builds `Result<void>` (04 §3.6).
- Built-ins (`validated()`, `input(name)`) and whitelisted symbols are calls; their meaning is fixed here/03 §4.3 and 06 §3.5–§3.6. Unknown symbols are E-WPX211 (warning) or E-WPX254 (allowlist failure), not silent.

### 7.3 Blocks as expressions

A `{ … }` block in expression position evaluates its statements in order; its value is the value of its **last expression-statement** (03 §3.4). An empty block is `void`. A block whose last statement is a declaration, `return`, `if`, loop, `transaction`, or assignment has no value (`void`). This is what lets a `match` arm perform a side effect:

```rust
match result {
    success(s) => s.name,
    failure(e) => { error_log(e.message) },   // block arm, no useful value
}
```

The arm-typing rules (all arms one type in expression position; may differ in statement position) are 04 §3.9 and 3.3, not re-decided here.

### 7.4 Control flow

- `if`/`else if`/`else`: the condition must be `bool`; the first true branch runs; otherwise the `else` branch. No truthiness (04 §3.4).
- `while`: condition before each iteration; `break` exits the loop; `continue` starts the next iteration.
- `for x in list`: the iterable is evaluated once and must be a `list<T>` (or a `Query` evaluated to a list per §9.4); iteration is in index order (0…n−1). `x` is a fresh mutable binding per iteration. Maps are not iterable directly; use `m.keys()` or `m.values()` (04 §3.6).
- `break` and `continue` are legal only inside a loop; elsewhere **E-WPX224**.
- `return` exits the enclosing function (or endpoint/hook/filter/render body); `return` with no value is legal in a `void` context; a value in a `void` context is a type error (3.3). A `return` inside a loop exits the function, not just the loop.
- There is no `try`/`catch` in WPX (03 D-8; 06 §3.10); native exceptions are handled inside `unsafe php`.

### 7.5 `match`

- The subject is evaluated **once**. Arms are tested in source order; the first matching arm runs; there is no fallthrough.
- Patterns are exactly 04 §3.9: literals of the subject type, `_`, and `success(x)`/`failure(x)` (the only destructuring). `success(_)`/`failure(_)` discard the payload.
- The subject set is `int`, `string`, `bool`, `Result`, and `T?` of those; decimal, instances, lists, and maps are not matchable in v0.1 (04 §3.9).
- Exhaustiveness: `_` is required unless the arms provably cover the subject; missing coverage is **E-WPX233** (04 §3.9). `Result` and `bool` are provable.
- Expression-position `match` requires all arms to share one type; statement-position `match` may have differing arm types. The typing is 3.3; the evaluation meaning is fixed here.
- Constructor-pattern bindings are scoped to their arm and are fresh per match execution (§6.1).
- A `match` arm that is a block follows §7.3.

---

## 8. `Result`, `?`, and `transaction` (D-86)

### 8.1 `Result` values

`Result<T>` is a value that is either `success(v)` or `failure(code, message)` (03 §3.6a). `Result<void>` is written `success()`; `save()?` yields `void` (04 §3.6). `failure` wraps a `WP_Error` and its `T` is context-inferred; an unannotated `let r = failure(...)` is E-WPX230 with a hint (04 §3.2). A `Result` value is not an exception and is never silently unwrapped.

### 8.2 Consumption and E-WPX213

An expression of type `Result` must be consumed by exactly one of:

- `?` (unwrap or propagate, §8.3);
- `match` (exhaustive success/failure handling, §7.5);
- a binding (`let`/`const`) or assignment — so it can be handled later;
- `return` (return it as the function's `Result`);
- `let _ = expr` — the explicit discard (D-73/3.1 §5.6).

A bare `expr_stmt` whose value is a `Result` is **E-WPX213** (03 §3.5). `let _` satisfies E-WPX213 because the discard is visible; it is not a silent bare call. A `Result` value is a normal value otherwise: it can be stored, passed, and matched.

### 8.3 `?`

`expr?`:

1. Evaluates `expr` once.
2. If it is `success(v)`, the value of the expression is `v`.
3. If it is `failure(e)`, the enclosing function/endpoint returns that failure immediately (a `Result` value; at an endpoint boundary it becomes a REST error response, 03 §4.3).
4. Inside a `transaction`, a failure also rolls back the transaction before returning (§8.4).

`?` is legal **only** in (i) a function declared to return `Result<T>` and (ii) an endpoint body (03 §3.6b/§4.3). Everywhere else — hooks, filters, `render`, templates, `void` functions — it is **E-WPX220**. `?` on a non-`Result` operand is also E-WPX220. Hooks/filters/render/templates consume a `Result` with `match` or `if` (03 §3.5/§4.4/§4.6).

### 8.4 `transaction`

`transaction { … }` is a statement in a function/endpoint body (03 §3.6c). It is not an expression and not legal at module level or inside a template (3.1 §5.6/§5.9).

| Event inside the block | Outcome |
|---|---|
| Body completes normally | **COMMIT** |
| `return X` (including `return failure(...)`) | **ROLLBACK**, then return `X` from the enclosing function |
| `?` sees a failure | **ROLLBACK**, then return the failure from the enclosing function |
| A thrown PHP exception (e.g. from `unsafe php`) | **ROLLBACK**; then, if the enclosing body returns `Result`/is an endpoint, return `failure("transaction_failed", message)` (03 §3.6c); otherwise rethrow (06 §3.10). |
| `break`/`continue` targeting a loop **outside** the transaction | Not legal: a transaction is not a loop; loop control cannot cross it (E-WPX224). |

Rules:

- **Nested `transaction` blocks are forbidden — E-WPX219** (03 §3.6c).
- **Every exit is covered.** Normal completion commits; every early exit rolls back. This is why a successful result is returned **after** the block, not inside it: an early `return success(...)` inside a transaction rolls back the writes (see the approved enroll pattern, 02 Scenario 6 / 03 §7).
- **Rollback propagation requires a `Result` context.** Returning a failure from the wrapper is legal only where the enclosing function returns `Result` (or the endpoint boundary converts it) — the same rule as `?` (03 §3.6c). If the enclosing body is `void`, a thrown exception is rethrown (06 §3.10).
- **`Type.lock(id)` is legal only inside a transaction** (03 §3.5); outside it is **E-WPX238**. A lock fetches the row inside the transaction with a row lock (02 Scenario 6).
- **InnoDB is required** for transactional models; the build warns on a detected MyISAM table (02 Scenario 6; 3.5/3.6).
- **A raw PHP `return` inside `unsafe php` in a transaction is E-WPX256** (06 §3.2/§5): it would bypass the commit/rollback tuple. A WPX `return` is compiler-owned and is handled by the table above.
- **A `return` directly inside a template is E-WPX256** (3.1 §5.9; §12.3): it would exit mid-render. A raw PHP `return` inside `unsafe php` in a template is also E-WPX256 (06 §5).

### 8.5 Transaction trace (design-level)

```rust
fn enroll(student_id: int, course_id: int): Result<Enrollment> {
    transaction {
        let student = Student.lock(student_id)?       // failure → rollback + return
        let course = Course.find_or_fail(course_id)?  // failure → rollback + return

        if student.balance < course.fee {
            return failure("insufficient_balance", "Insufficient balance.")
        }

        student.balance = student.balance - course.fee

        student.save()?                               // Result<void> consumed by ?
        Enrollment.create({
            student: student.id,
            course: course.id,
        })?
    }                                                 // normal end → COMMIT

    return success(Enrollment.of(student_id, course_id))
}
```

`Enrollment.of(...)` is illustrative (the capstone's helper; not part of the frozen core method set). The semantic point is the exit table: the two `return failure` paths roll back, the `?` paths roll back, and only normal completion commits. The approved 02 Scenario 6 sketch's bare `save()`/`create()` predate E-WPX213 and are not valid under 03 §3.5 (Appendix A.2).

---

## 9. Models, Queries, and Persistence (D-83, D-84)

### 9.1 What a model means

A `model` is persisted data with explicit storage (D-9; 04 §3.8):

- `storage: table` → one row per instance in a custom database table.
- `storage: post_meta` → one "row" per post of the explicitly linked `postType`, with fields stored as post meta (03 §4.2).
- A model may declare fields and **business methods** (`fn is_full(): bool`); methods are ordinary functions with `self`.
- **Relationships are by id** (05 §3.7): `Enrollment` holds `student: int`, `course: int`; there are no implicit joins, lazy loading, or hidden queries. Any related-row read is an explicit `find`/query.
- A model is not a class and a class is not a model; the divider is `storage:` (04 §3.8). Model instances come from the model API, not `ModelName(…)` (04 §3.7/§3.8).

### 9.2 Model structural rules (D-84)

These are semantic checks; the codes are in §15.

- **Exactly one `storage:`** entry, `table` or `post_meta` (D-9). Missing/duplicate → **E-WPX227**.
- **`storage: table`**:
  - requires exactly one `table: "name"` string; missing/duplicate/empty → **E-WPX227**. Table names are artifact-global; collisions → E-WPX251 (05 §3.3).
  - requires exactly one `primary` field, typed `int`; a table model without a primary, with more than one, or with a non-`int` primary → **E-WPX227**.
  - `primary` may not declare `default`, `auto`, or `validate` (it is the identity, generated on insert) → **E-WPX227**.
  - `post_type:` is forbidden → **E-WPX218** (03 §4.2).
- **`storage: post_meta`**:
  - requires exactly one `post_type: "slug"` naming a declared `postType`; missing or undeclared → **E-WPX217** (03 §4.2).
  - `table:` and `primary` are forbidden (identity is the post id) → **E-WPX227**.
- **Field names are unique** within a model → **E-WPX227**. `default` and `auto` are mutually exclusive on one field → **E-WPX227**. `auto: now` requires `datetime`; `auto: uuid` requires `string` (the type check is 3.3; the structural pairing is here). A field's `default` literal is type-checked by 3.3.
- **`auto` is a create-time fill.** 03 §4.2 frames `default`/`auto` under "how `create` fills non-validated fields": `auto: now` writes the current time and `auto: uuid` a generated UUID **on insert**. `save()` does **not** rewrite `auto` fields in v0.1. Consequently, automatic `updated_at` maintenance is **not** provided yet; it is deferred to the model milestone (Phase 6.4) with a recorded gap (Appendix A.3). Authors update `updated_at` explicitly if needed.
- **Model `validate` is a storage invariant**, re-checked on every write path — endpoints and server-side calls (`create` and `save`) — before persistence (03 §4.3). It does not replace the endpoint's boundary `validate`; both apply (§10.6).
- **`post_meta` mapping** (the full generated shape is 3.5): a row is a post of the linked type plus meta; `find(id)` reads the post and its meta; `create` creates the post and meta; `save` updates the meta; `id` is the post id.

### 9.3 Lookup and persistence meaning

| Call | Meaning | Type |
|---|---|---|
| `Type.find(id)` | Read one row by primary/post id; missing → `null` | `T?` |
| `Type.find_or_fail(id)` | Read one row; missing → a failure (03 §3.5) | `Result<T>` |
| `Type.create(record)` | Insert one row from a record; fill fields per §9.3.1; re-check model `validate`; return the created instance | `Result<T>` |
| `instance.save()` | Update the row with all non-primary fields of the instance; re-check model `validate`; one prepared UPDATE/INSERT (03 §3.5–§3.6) | `Result<void>` |
| `Type.lock(id)` | Fetch the row **inside** a transaction with a row lock; outside → E-WPX238 | `Result<T>` |
| `instance.refresh()` | Re-read the row into the same instance; missing row → failure | `Result<void>` |

#### 9.3.1 `create` fill order

1. Evaluate the argument record (left-to-right; §5.1).
2. Check keys: every key must be a model field that is **not** `primary` and **not** `auto`; an unknown key is **E-WPX230** (3.3). `create` takes a record, not a dynamic map; a map argument is a type error in 3.3.
3. For each model field, in declaration order:
   - if supplied by the record → use it;
   - else if it has `default:` → use the literal default;
   - else if it has `auto:` → generate `now`/`uuid`;
   - else → **E-WPX216**, a compile-time error at the call site (03 §4.2).
4. Run model `validate` on the assembled values; failure → `failure(code, message)` (no insert).
5. Insert; the primary id is generated; return the instance with all fields (including defaults/auto values).

`Student.create(validated())` therefore takes the validated client fields and fills the rest from `default`/`auto`; a model field that is neither client-writable nor defaulted must be supplied explicitly (E-WPX216).

### 9.4 Queries

`Query<T>` is a **lazy description** of a database read (04 §3.13). It is created by `Type.all()` and transformed by chain methods; it executes when evaluated at a list position.

| Method | Meaning |
|---|---|
| `.where(pred)` | Add an AND condition. A predicate is a comparison whose left side is a field reference of `T`, optionally combined with `&&`/`\|\|`; it compiles to **SQL**, not a runtime boolean (03 §4.3; 04 §3.13). Multiple `.where` calls AND in call order. A plain `bool` argument is E-WPX230 with the predicate hint (04 §3.13). |
| `.select(f1, f2, …)` | Project fields; the row type becomes a **record** of the selected field types (04 §3.13). At most one `.select` per chain; a second is **E-WPX238**. Reading an unselected field is a type error (3.3). |
| `.order(field, direction)` | Add a sort key; `direction` is `Order.asc`/`Order.desc`. Multiple `.order` calls sort by call order (first is primary). The direction is required (its signature/type is 3.3). |
| `.page(page, per_page)` | Paginate: rows `[(page−1)×per_page, page×per_page)`, 1-based; `page`/`per_page` are clamped to at least 1. |
| `.limit(n)` | At most `max(n, 0)` rows (`n ≤ 0` yields none). |

- **No clause mini-language:** queries are ordinary method chains (03 §4.3/§5).
- **`page` and `limit` are mutually exclusive** on one chain; both is **E-WPX238**. Multiple `where`/`order` accumulate; multiple `select`/`page`/`limit` do not.
- **`where` predicates use SQL comparison semantics**, including the database's collation and type rules — this is a named difference from WPX runtime `==` (03 §4.3; 3.5). `&&`/`||` preserve WPX precedence. No function calls or arbitrary expressions are predicates (04 §3.13).
- **Evaluation positions:** a `Query<T>` is evaluated to `list<T>` (or `list<record>`) where a list is expected — an unannotated `let`/`const`, a `for` subject, a `table of` subject, a view body, or an argument whose parameter type is a list (04 §3.13). A `Query<T>` annotation/parameter preserves the description; evaluating it again executes again. There is no caching or identity across evaluations.
- **Endpoint return:** returning a `Query` from an endpoint with `paginate:` declared yields the envelope record `{ items: list<row>, page: int, per_page: int }`; without `paginate:` it yields a plain `list<row>` (04 §3.13; §10.7). The endpoint body is responsible for applying `.page(page, per_page)`; `paginate` declares and clamps the locals, it does not silently rewrite the query.
- **Bounded lists:** an endpoint, admin view, or `table of` that produces a list must be bounded by `paginate`/`.page`/`.limit`; an unbounded list is **E-WPX214** (03 §4.3/§4.5).

### 9.5 Selected records vs. model instances

- Without `.select`, a query yields **model instances** (`T`): fields and business methods are available.
- With `.select`, it yields **records** (`{ … }`): fixed keys and per-field types, no model methods. Reading a field not selected is a type error (04 §3.13), which enforces the privacy rule at the type level.
- Serialization includes exactly the fields present in the yielded row; `.select` is the explicit opt-in/opt-out (02 §4.8; 04 §3.13). `.select(Student.balance)` is the deliberate way to serialize a sensitive field.
- The serialized shape (JSON keys, decimal strings, datetime format) is 3.5/06 §3.9, not re-decided here.

### 9.6 Field references

`Type.field` is a **field reference descriptor**, useful only in query arguments (`where`/`select`/`order`) and declaration metadata. It is not a runtime value; using it where a value is expected is a type error (3.3). A runtime field read is `instance.field`; a field write is `instance.field = …`. Bare field names are never implicit (03 §4.2; §6.2).

---

## 10. Endpoints: Pipeline, Path Parameters, `params` (D-78, D-79, D-80)

### 10.1 Registration and route

An `endpoint METHOD "/path"` registers one REST route at load (§4.3). The path is a WordPress route; `{name}` placeholders are WPX path parameters (§10.3). Method/path pairs are artifact-global; duplicates are **E-WPX251** (05 §3.3). The REST namespace is `<slug>/<api>` from the header (03 §4.1; 02 §4.6). Endpoint bodies run only after the request reaches the registered callback.

### 10.2 Pipeline order (D-80)

Regardless of the source order of the metadata lines, an endpoint request runs in this order:

| # | Step | Failure behaviour |
|---|---|---|
| 0 | **WordPress core authentication** (cookie/nonce/App Password) | core decides; WPX does not re-authenticate |
| 1 | **Route match + path-parameter binding** | no route → 404 (WordPress) |
| 2 | **`permission`** (`public` or `capability("…")`) | false → **403**; missing declaration is **E-WPX201** at compile (deny-by-default, 03 §4.3) |
| 3 | **`csrf`** (mutating methods; `core`/`form`/`ajax`/`custom` + `action`) | failure → **403**; missing on POST/PUT/PATCH/DELETE is **E-WPX215** at compile (03 §4.3) |
| 4 | **`params` binding + `paginate` locals** (§10.4–§10.5) | missing non-nullable/no-default → **400**; malformed value → **400** |
| 5 | **`sanitize`** in declaration order (§10.6) | a sanitizer failure is a 3.4/3.5 concern |
| 6 | **`validate`** on the **sanitized** values; collect all field errors (§10.6) | any error → **400** with field messages |
| 7 | **Endpoint body** statements in source order | `?`/returned failure → REST error; other values → 2xx (§10.7) |
| 8 | **Boundary serialization** | §10.7 |

**Sanitize runs first, validate second on the cleaned values** (03 §4.3). This is the approved security semantic: validation checks exactly what would be stored, and a value sanitization empties or mangles fails loudly (400) instead of silently storing modified data. 02 Scenario 7 Style C's numbered comments (validation before sanitization) are a superseded sketch (Appendix A.1).

Authorization (`permission`) and CSRF run **before** any parameter binding, sanitization, or validation. An unauthorized or CSRF-failing request never gets its input processed. `params`/`paginate` binding runs before sanitize/validate because both need the request values; `validated()` is available only after step 6.

### 10.3 Path parameters (D-78)

- `{name}` in a path binds an **immutable `string`** local named `name` in the endpoint body (and in the pipeline steps after route matching).
- A placeholder matches **one non-empty path segment**; the generated route uses a per-segment pattern (the exact WP regex is 3.5). WordPress percent-decodes the matched value before WPX sees it.
- WordPress regex paths (`"/students/(?P<id>\\d+)"`) are **not** WPX (3.1 §5.5 D-72). A malformed placeholder, a duplicate placeholder name, or a placeholder whose name collides with a `params`/`paginate` local is **E-WPX223**.
- Path parameters are **always `string`** — a URL segment is text, and the grammar carries no type. Convert explicitly with the conversion intrinsics (04 §3.10):
  ```rust
  endpoint GET "/students/{id}" {
      permission: capability("edit_posts")
      let student_id = int(id)
      if student_id == null {
          return failure("invalid_id", "Student id must be an integer.")
      }
      return Student.find_or_fail(student_id)?
  }
  ```
  `int(id)` returns `int?`; the null guard narrows it. There is **no implicit `string → int`** (04 §3.5). The 3.1 §7.1.14 example that passed `id` directly to `find_or_fail(int)` was illustrative and is superseded by this typing (Appendix A.4).
- A missing/empty segment does not match the route (404), so a bound path parameter is never empty.
- Path parameters are not optional and not nullable. To allow "absent", use separate routes or a query `params` entry.

### 10.4 `params` binding (D-79)

`params: { name: Type = default, … }` declares request parameters and binds them as **immutable locals under the same names** (03 §4.3). Binding reads WordPress's merged REST request params (`WP_REST_Request::get_param(name)` — URL/query/body as WordPress merges them; the exact source precedence is 3.5).

**Bindable types (v0.1):** `string`, `int`, `decimal`, `datetime`, `email`, and nullable variants of these. These are exactly the types with a defined conversion intrinsic (04 §3.10): `string` is identity; `int`, `decimal`, `datetime`, and `email` use their fallible conversions. `bool` is **not bindable** (there is no `bool(x)` conversion, 04 §3.10); `list`, `map`, records, and model/class instances are not bindable in v0.1. An unbindable type is **E-WPX222**.

Binding rules:

| Request state | Result |
|---|---|
| Present and convertible | The converted value, typed as declared |
| Absent, non-nullable, has a default | The default literal |
| Absent, nullable, no default | `null` |
| Absent, non-nullable, no default | **400** (missing required parameter) |
| Present but unconvertible | **400** — never the default, never `null` for a non-nullable type |

- **Defaults are literals only** (3.1 §5.4 `const_expr = literal`) and are used **only when the parameter is absent**. A present-but-invalid value is a client error, not a reason to substitute the default.
- An empty string is a **present** value: it is a valid `string`, but an unconvertible `int`/`decimal`/`datetime`/`email` → 400.
- Names must be unique, must not be `page`/`per_page` when `paginate` is declared (E-WPX222), must not collide with a path parameter (E-WPX223), and must not use the reserved endpoint names `input`/`validated` (E-WPX222).
- `params` locals are request-derived values, not the validated writable set. Passing them to a model write bypasses the endpoint `sanitize`/`validate` gate; the sanctioned writable set remains `validated()` (03 §4.3). This is a security-review point for 3.4, not a permission granted here.
- `params` values are not sanitized or validated by the `sanitize`/`validate` blocks; those blocks operate on the declared body fields (§10.6).

### 10.5 `paginate` (list endpoints)

`paginate: default N, max M` owns and clamps two `int` locals:

- `N` and `M` are integer literals; `N ≥ 1`, `M ≥ 1`, `N ≤ M`; otherwise **E-WPX228**.
- `page`: absent → `1`; `< 1` → `1`; a non-integer → **400**.
- `per_page`: absent → `N`; `< 1` → `1`; `> M` → `M`; a non-integer → **400**.
- `page` and `per_page` are immutable locals (§6.3); the clamp is the declaration (03 §4.3). `params` must not redeclare them (E-WPX222).
- `paginate` is required for a list-returning endpoint that does not otherwise bound its result; an unbounded list is **E-WPX214** (03 §4.3). `paginate` does **not** rewrite the query automatically: the body applies `.page(page, per_page)` (03 §4.3's example) and the return envelope uses the same locals (§10.7).
- `paginate` may be declared on a non-list endpoint; it then simply binds the locals (no envelope unless a Query/list is returned).

### 10.6 `sanitize` and `validate`

**`sanitize`** is an ordered pipeline per field: `name: trim.strip_tags` means apply `trim`, then `strip_tags`, each typed `string → string` (04 §3.11). Stages run left-to-right, in declaration order, on the raw request string. The sanitizer whitelist and the exact WordPress mapping are 3.4/3.5.

**`validate`** runs **after** sanitize, on the cleaned values. It defines the client-writable set and synthesizes a record type (04 §3.12):

```rust
sanitize {
    name: trim.strip_tags
    email: lower.trim
}
validate {
    name: required string(2, 100)
    email: required email
}
// validated(): { name: string, email: email }
```

Rules:

- `validate` field types in v0.1 are `string` and `email` (the constraint atoms). Numeric/date client inputs are `params` values and are combined explicitly into a record, or converted in the body; `validate` does not implicitly convert.
- All `validate` fields are checked; errors are **collected** (field → messages), not fail-fast, so the 400 response can report every bad field (03 §4.3's "field-by-field validation errors").
- `validated()` returns the synthesized record; it is in scope only when `validate` is declared. A use without `validate` is E-WPX221. It is a value; mutating a local copy does not change request state.
- A `sanitize` key that is not also in `validate` is **E-WPX239**: its cleaned value cannot reach `validated()` and the pipeline is dead. A duplicate key in either block is also E-WPX239. Unknown/arity-wrong constraints are E-WPX239 (§14).
- `input(name)` reads the raw request value and is available in any endpoint body; passing it to a model call (`create`/`save`/`update`) is **E-WPX212** (03 §4.3). It is not a substitute for `validated()`.

### 10.7 Return boundary

| Body returns | Boundary behaviour |
|---|---|
| `Result<T>` | `success(v)` → 2xx + `v` serialized; `failure(code, msg)` → `WP_Error` → REST error response (03 §4.3) |
| `Query` with `paginate:` | Envelope `{ items: list<row>, page: int, per_page: int }` (04 §3.13) |
| `Query` without `paginate:` | Plain `list<row>` |
| Any other value (list, page, map, record, scalar) | 2xx + value serialized |
| Falls off the end (no `return`) | Empty 2xx response (a `void` endpoint body is legal) |

- `?` in an endpoint body uses the same boundary: an early failure becomes a REST error response (03 §4.3/§3.6b).
- Permission failure → 403; CSRF failure → 403; `validate` failure → 400; `params` missing/malformed → 400; no route → 404. The exact `WP_Error`/HTTP construction is 3.5; the **order and meaning** are fixed here.
- Serialization shape (field order, decimal strings, datetime format, selected-only keys) is 3.5/06 §3.9. The value serialized is exactly the value returned/selected (§9.5).

---

## 11. Hooks and Filters (D-81)

### 11.1 Registration and arity

- `hook name(params) { … }` registers a WordPress **action** (`add_action`); `filter name(params): T { … }` registers a **filter** (`add_filter`) (03 §4.4).
- Registration happens at load in import order (§4.3). The v0.1 generated call uses priority `10` and `accepted_args = number of declared params`; configurable priority/accepted-args are deferred to Phase 6.2 (03 §4.4); the Phase 6 addendum D-171 (07 doc) adds an optional leading `priority: INT` line (default 10), accepted-args remain declared arity.
- `hook init { … }` (no params) is legal (3.1 §5.5); arity is 0/1 as WordPress expects for that hook.

### 11.2 Parameters

- WordPress passes the hook/filter arguments **positionally**; WPX binds them to the declared parameters in order. Extra WordPress arguments beyond the declared arity are not requested (accepted_args limits them); missing arguments are a boundary defect.
- The declared parameter types are **assertions**, not conversions. WPX does not coerce, sanitize, or guard hook/filter arguments in v0.1; the value is taken as the declared type. Type-mismatch policy at native/hook boundaries belongs to 3.4/3.6, not here.
- Parameters may be scalars and typed WPX values; **WP object types (`WP_Post`, `WP_User`, `Term`) are not bindable** in v0.1 (03 §4.4; 06 §3.4). Use ids (`int`) across the boundary.
- A hook/filter body may use `let`/`const`, control flow, model calls, whitelisted symbols, and `unsafe php` (with §13's rules).

### 11.3 Return obligations

- A **hook** is an action: its boundary return is `void`. A `return` with no value is legal; a value is discarded by WordPress (and a value in a `void` context is a type error in 3.3). No return is required.
- A **filter** must return the declared type on **every** path; a path that falls off is **E-WPX225** (03 §4.4). The returned value replaces the filtered value.
- `?` is **not legal** in a hook/filter (E-WPX220); a fallible call is consumed with `match` or `if` (03 §3.5/§4.4). A bare `Result` call is E-WPX213.
- A raw PHP `return` inside `unsafe php` returns from the hook/filter; crossing the declared type is E-WPX253 (warning) (06 §3.2).

### 11.4 Execution and errors

Hooks/filters run when WordPress invokes them; they do not run the endpoint pipeline. A `Result` must be consumed; an unconsumed `Result` is E-WPX213. Native exceptions propagate to WordPress (06 §3.10); a failure converted to `Result` must be handled. A `transaction` inside a hook/filter follows §8.4; rollback propagation requires the hook/filter to return `Result`, which it does not, so a thrown exception is rethrown (06 §3.10) — use `match` for domain failures instead.

### 11.5 Example (03 §4.4)

```rust
hook save_post(post_id: int) {
    if get_post_type(post_id) == "student" {
        match Student.refresh(post_id) {
            success(_) => {},
            failure(e) => { error_log(e.message) },
        }
    }
}

filter the_title(title: string, post_id: int): string {
    if get_post_type(post_id) != "student" {
        return title
    }
    return title + " (Student)"
}
```

The hook's `match` consumes the `Result` (E-WPX213 clean); the filter returns on both paths (E-WPX225 clean). `get_post_type` is a whitelisted `string?` symbol whose `false` becomes `null` (06 §3.5).

---

## 12. Admin Pages, Blocks, and Templates (D-82)

### 12.1 `admin_page`

`admin_page "slug" { … }` registers an admin page at load (03 §4.5):

- `title`, `permission`, `menu`, and `content` are the approved metadata/template items. `content` is a template body; it is rendered when the page is viewed.
- A `content` template is evaluated in a scope containing the module bindings and the row variables introduced by `table of … as r`; it has no function parameters and no `let` inside the template (§12.3).
- Lists in `content` must be bounded (`.limit`/`.page`); `Student.all()` unbounded is E-WPX214 (03 §4.5).
- Permission/capability enforcement and required-metadata policy are security semantics (3.4); the page's `permission` is checked by WordPress/3.4 before rendering. The 3.2 meaning is: the page exists only if it registers; `content` runs only for an authorized view.
- Markup is escaped by 3.4; `content` is a template, not a string builder (03 §4.5).

### 12.2 Blocks

`block "namespace/name" { … }` registers a Gutenberg block's **render** half at load (03 §4.6; `edit` is Phase 8, D-12):

- The block namespace is the plugin's header slug in v0.1 (03 §4.6); the full `namespace/name` is artifact-global and collisions are E-WPX251. A namespace that does not match the slug is a 3.4/3.5 validation detail; the semantic requirement is that the registered name is the declared one.
- `attributes { name: Type = literal, … }` is the block's typed attribute schema. WordPress supplies the attributes; `render(attributes)` receives a **record** whose fields are the declared attributes (WP-defined camelCase names are exempt from WPX naming, 03 §5).
- An attribute's `= literal` default is registered with WordPress and used when the attribute is absent. An attribute **without** a default is not given an invented zero value: it is a boundary assertion, like a hook parameter. If WordPress omits it, that is a boundary defect handled by 3.4 (guard policy), not by WPX synthesizing a value.
- `render` returns markup (`template { … }` or a string like `""`); it cannot use `?` (E-WPX220); handle `find`'s `null` with `if` (03 §4.6). Markup escaping is 3.4.
- Attributes are read via the `attributes` record; block fields are not bare identifiers. There is no implicit `self` in `render`.

### 12.3 Templates (D-82)

A `template { … }` is an **expression** whose value is rendered markup (3.1 §5.7). `content { … }` is a template body attached to an admin page. The v0.1 template grammar is fixed by 3.1 §5.9 (D-70): `table of`, `columns`, markup elements `tag(attrs) { children }`, output expressions, `raw(...)`, `link(...)`.

**Evaluation order:**

1. Template items evaluate in **document order**.
2. A bare output expression is evaluated once, in order, and rendered in its context (HTML text/attribute/URL) with 3.4's escaping.
3. A markup element evaluates its attribute expressions left-to-right, then renders its children in order, then closes.
4. `table of expr as r` evaluates `expr` **once** (a Query is evaluated to a list here, §9.4) and pairs with the **next `columns` block** in the same template body. That `columns` block is rendered **once per list element, in list order (index 0…n−1)**, with `r` bound to the element. `r` is a fresh mutable binding per row, scoped to the `columns` block.
5. `columns` without a preceding `table of`, a `table of` without its `columns`, or more than one `columns` for one `table of` is **E-WPX229**. `as` is optional: without it, no row variable is bound (never implicit, 03 §5); a `columns` block that references a row needs `as`.
6. `raw(x)` and `link(x)` evaluate `x` once; their escaping meanings are 3.4.
7. The template produces markup; an empty template produces empty output.

**Limits:** there is **no `if`/`for`/`while`/`let`/`transaction` inside a template** (D-74; 3.1 §5.9). `table of` is the iteration form; branching and computation belong in the enclosing function body. A call-shaped item inside a template is **markup**, not a function call (D-74): `format_money(x)` is an element named `format_money`; compute `let total = format_money(x)` outside and output `total` inside. This is a v0.1 limit, not an error code.

**Other rules:** `unsafe php` inside a template is allowed but is **E-WPX257** (warning; bypasses escaping) and still compiles (06 §3.2/§5). A `return` directly inside a template (or a raw PHP `return` in `unsafe php` inside a template) is **E-WPX256** (3.1 §5.9; 06 §5). The HTML structure (`<table>`/`<tr>`/`<td>`, attribute rendering) is 3.5; the evaluation/iteration order is fixed here.

### 12.4 Example

```rust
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
```

`Student.all()…limit(50)` is bounded (E-WPX214 clean); `as student` introduces the row binding; `columns` is the per-row body; `table of` and `columns` pair one-to-one. `content` references no undeclared identifier.

---

## 13. `unsafe php` Semantics (D-87)

### 13.1 Meaning and position

`unsafe php { … }` contains **raw PHP**, passed through verbatim (02 §4.1; 06 §3.2). WPX does not parse, type-check, or rewrite the interior except for the two class-reference rewrites in 06 §3.3. It is a **statement**, legal only inside a function/hook/endpoint body; it is not an expression and not legal at module level (06 §3.2; 3.1 §5.10). Inside a template it is allowed but warns E-WPX257 (§13.4).

### 13.2 Binding in and out

- **Binding in:** every WPX local in scope becomes a PHP variable named `$` + the WPX name (`amount` → `$amount`). Nothing else is implicit (06 §3.2).
- **Snapshot semantics:** each bound variable is a copy of the WPX value at block entry. PHP's copy-on-write makes list/map copies cheap until mutation. Assigning to `$name` inside the block **does not write back** to the WPX local; there is no binding out (06 §3.2).
- **No declarations out:** the block cannot declare a WPX-visible function/type/model/constant (06 §3.2).
- Values leave the block only by `return` (§13.3) or by side effects the PHP code performs (I/O, WordPress calls). WPX state does not change through the block's variables.

### 13.3 Return

A raw PHP `return` returns from the **enclosing WPX function** (02 §4.1; 06 §3.2). The declared return type is the contract; crossing it is **E-WPX253** (warning, unchecked) (06 §3.2/§5). A raw `return` inside an `unsafe php` block that is lexically inside a **transaction** or **template** is **E-WPX256** (compiler-owned flow; 06 §3.2/§5) — it would skip the commit/rollback tuple or exit mid-render. (A WPX `return` inside a transaction is different: it is compiler-owned and follows §8.4.)

### 13.4 Restrictions and diagnostics

| Situation | Result |
|---|---|
| `unsafe php` in output/template position | **E-WPX257** (warning; bypasses escaping; still compiles) (06 §5) |
| `unsafe php` at module level | **E-WPX114** (3.1 §5.10) |
| `unsafe php` in expression position | **E-WPX115** (3.1 §5.10) |
| raw `return` inside a transaction/template | **E-WPX256** (06 §5) |
| unqualified class name | **E-WPX255** (warning; use `\Foo\Bar`) (06 §3.3) |
| value crossing a declared WPX type | **E-WPX253** (warning) (06 §3.2) |
| block exists | `WPX-WARNING: unverified native code (file:line)` (02 §4.1) |

Strict types: generated files declare `declare(strict_types=1)`; the block inherits it, so calls inside the block are checked against the callee's parameter types (06 §3.10). Exceptions propagate: outside a transaction they reach WordPress; inside a transaction they roll back and either become `failure("transaction_failed", …)` in a `Result` context or are rethrown (§8.4; 06 §3.10).

### 13.5 Example

```rust
fn legacy_bonus(amount: decimal): decimal {
    unsafe php {
        // WPX-WARNING: unverified native code (bonus.wpx:8:5)
        $legacy = new \LegacyCalculator();
        return $legacy->compute($amount);   // WPX local 'amount' → PHP $amount
    }
}
```

`$amount` is a snapshot; assigning `$amount = …` inside would not change the WPX `amount`. The raw `return` returns from `legacy_bonus`; if the value is not a `decimal`, E-WPX253 warns (it is not silently trusted).

---

## 14. Canonical `validate` Spelling (D-88)

### 14.1 Accepted forms

The grammar accepts a constraint as a sequence of atoms separated by `.` or by whitespace (`constraint = c_atom { [ "." ] c_atom }`, 3.1 §5.5). The following are **equivalent**:

```rust
validate: required.length(2, 100)     // dotted
validate: required length(2, 100)     // space-joined
validate: required.string(2, 100)     // dotted
validate: required string(2, 100)     // space-joined
validate: required.email              // dotted
validate: required email              // space-joined
```

**Canonical formatter form: space-joined** (`required string(2, 100)`, `required length(2, 100)`, `required email`). The dotted form is accepted on input and normalized by the formatter; it is not a different constraint. 03's model-field examples use the dotted form, and 02 Style C/04 §3.12 use the space-joined form; the two are the same AND-list (Appendix A.7). This is a **formatting** decision, not a change to any approved example's meaning.

### 14.2 Semantics of constraints

A constraint is an **AND-list evaluated left-to-right**; every atom must hold. The v0.1 set is:

| Atom | Meaning |
|---|---|
| `required` | The sanitized string is non-empty |
| `email` | The sanitized string is a valid email format (3.4/3.5) |
| `string(min, max)` | Length is between `min` and `max` inclusive |
| `length(min, max)` | Synonym for `string(min, max)` |

- `min`/`max` are integer **literals**; `0 ≤ min ≤ max`; a non-literal, wrong arity, negative bound, or inverted bound is **E-WPX239**.
- `required` and `email` take no arguments; `string`/`length` take exactly two.
- Length is measured in **Unicode code points** (not bytes); 3.4/3.5 must implement the same unit. This is a semantic decision, recorded here.
- An unknown constraint name is **E-WPX239**. Duplicate atoms are redundant but not an error.
- `optional` and named constraint arguments are **not** v0.1 surface (3.1 Appendix A.2); they are post-v0.1 if a reviewed decision adds them.

### 14.3 Model vs. endpoint `validate`

Both use the same constraints and the same AND semantics, at different gates (03 §4.3):

- **Endpoint `validate`** is the boundary: it defines the client-writable field set and runs on sanitized request values; `validated()` is its record (§10.6).
- **Model `validate`** is the storage invariant: it is re-checked on **every** write path, including server-side `create`/`save` (§9.2/§9.3). Both run; neither replaces the other.

---

## 15. Semantic Error Registry (D-89)

### 15.1 New codes (3.2)

| Code | One meaning | When |
|---|---|---|
| **E-WPX221** | Invalid binding or name — same-scope redeclaration; assignment to `const`/`self`/immutable endpoint local; use of `_` as a value; a name not in scope (including a bare field or an unavailable endpoint built-in) | compile |
| **E-WPX222** | Invalid `params` declaration — unbindable type; duplicate name; reserved name (`input`/`validated`); redeclares `page`/`per_page` when `paginate` owns them | compile |
| **E-WPX223** | Endpoint parameter binding conflict — malformed/duplicate path placeholder; path parameter collides with a `params`/`paginate` local | compile |
| **E-WPX224** | Illegal loop control — `break`/`continue` outside a loop (including crossing a `transaction` boundary) | compile |
| **E-WPX225** | Missing return — a non-`void` function/filter/`render` path can fall through | compile |
| **E-WPX226** | Invalid/missing required header content — missing `name`/`slug`/`version`/`requires` (`php` + `wordpress`)/`api`; duplicate header entry; invalid slug shape | compile |
| **E-WPX227** | Invalid model declaration — missing/duplicate `storage`; missing `table`/`primary` for a table model; `primary` not `int` or with `default`/`auto`/`validate`; `table`/`primary` on a post-meta model; duplicate field; `default` + `auto`; `auto`/type mismatch | compile |
| **E-WPX228** | Invalid `paginate` declaration — `default < 1`, `max < 1`, or `default > max` | compile |
| **E-WPX229** | Malformed template table — `columns` without a `table of`; a `table of` without its `columns`; more than one `columns` for one `table of` | compile |
| **E-WPX237** | Invalid module-level initializer — a non-constant expression at module level (function call, model access, environment read, `unsafe php`) | compile |
| **E-WPX238** | Invalid query/persistence use — `Type.lock` outside a `transaction`; `page` and `limit` on one chain; a second `select`/`page`/`limit` on one chain | compile |
| **E-WPX239** | Invalid `validate`/`sanitize` declaration — unknown/wrong-arity constraint; non-literal or invalid bounds; duplicate key; a `sanitize` key not present in `validate` | compile |

### 15.2 Existing codes used by this document

These keep their meanings from their owning milestones; 3.2 does not redefine them.

| Code | Meaning (owner) |
|---|---|
| E-WPX114/E-WPX115 | statement at module level / `unsafe php` in expression position (3.1) |
| E-WPX201 | endpoint (and, where 3.4 applies, protected surface) has no `permission` (03) |
| E-WPX210/E-WPX211 | unknown capability warning / unverified symbol warning (03/04) |
| E-WPX212 | raw `input()` passed to the model layer (03; runtime) |
| E-WPX213 | unused `Result` (03) |
| E-WPX214 | unbounded list (03) |
| E-WPX215 | mutating endpoint missing `csrf` (03) |
| E-WPX216 | `create` call site cannot fill a field (03) |
| E-WPX217/E-WPX218 | post-meta/post-type pairing errors (03) |
| E-WPX219 | nested `transaction` (03) |
| E-WPX220 | `?` misuse (non-`Result` operand or illegal context) (03) |
| E-WPX230–E-WPX236 | type/coercion/equality/match/argument errors, incl. non-exhaustive `match` (E-WPX233) (04; 3.3 formalizes) |
| E-WPX240–E-WPX251 | import/package/artifact-global errors (05) |
| E-WPX252–E-WPX258 | native/`unsafe php` errors, incl. raw return in owned flow (E-WPX256) and output position (E-WPX257) (06) |

**Range note:** 3.1 §8 allocated E-WPX100–119 and reserved 120–199; 05 §3.8 left 237–239 free; 221–229 were free. 3.2 allocates only 221–229 and 237–239. No code in this document collides with an existing one, and no existing code changes meaning.

---

## 16. Valid Semantic Examples

### 16.1 Evaluation order and short-circuit

```rust
fn first_or_default(xs: list<int>): int {
    return xs.get(0) ?? 0          // get → int?; ?? evaluates 0 only when null
}

fn allowed(user_id: int?): bool {
    return user_id != null && is_active(user_id)   // is_active runs only when non-null; user_id narrowed
}
```

Left-to-right and once: `user_id` is read once; the right operand is skipped for `null`. No truthiness: both conditions are `bool`.

### 16.2 Scopes and shadowing

```rust
const BASE = 10

fn adjust(value: int): int {
    let result = value
    if result > BASE {
        let result = BASE          // nested shadowing is legal
        return result
    }
    return result                  // outer `result`
}
```

The inner `result` is a distinct binding scoped to the `if` block; same-scope redeclaration would be E-WPX221.

### 16.3 Path parameters, `params`, and the pipeline

```rust
endpoint GET "/students/{id}" {
    permission: capability("edit_posts")
    params: { verbose: string = "0" }

    let student_id = int(id)
    if student_id == null {
        return failure("invalid_id", "Student id must be an integer.")
    }
    return Student.find_or_fail(student_id)?
}
```

`id` is a `string` path local; `verbose` is a typed request local; both are immutable. The pipeline is permission → params → body; a `?` failure becomes a REST error. `params` does not redeclare `page`/`per_page` because this endpoint has no `paginate`.

### 16.4 Query and `select`

```rust
endpoint GET "/students" {
    permission: capability("edit_posts")
    paginate: default 20, max 50

    return Student.where(Student.status == "active")
        .select(Student.id, Student.name, Student.email)
        .order(Student.created_at, Order.desc)
        .page(page, per_page)
}
```

The chain is a `Query<{ id: int, name: string, email: string }>`; it evaluates at the return boundary to the paginated envelope. `balance` is excluded and inaccessible on the yielded records (3.3/04 §3.13). `page`/`per_page` are the clamped locals.

### 16.5 Transaction

```rust
fn enroll(student_id: int, course_id: int): Result<Enrollment> {
    transaction {
        let student = Student.lock(student_id)?
        let course = Course.find_or_fail(course_id)?

        if student.balance < course.fee {
            return failure("insufficient_balance", "Insufficient balance.")
        }

        student.balance = student.balance - course.fee
        student.save()?
        Enrollment.create({
            student: student.id,
            course: course.id,
        })?
    }

    return success(Enrollment.of(student_id, course_id))
}
```

Normal completion commits; the early `return failure` and both `?` failures roll back and return. `Enrollment.of` is illustrative (the capstone helper).

### 16.6 Hook and filter

```rust
hook save_post(post_id: int) {
    if get_post_type(post_id) == "student" {
        match Student.refresh(post_id) {
            success(_) => {},
            failure(e) => { error_log(e.message) },
        }
    }
}

filter the_title(title: string, post_id: int): string {
    if get_post_type(post_id) != "student" {
        return title
    }
    return title + " (Student)"
}
```

The hook has no required return; the filter returns on every path; `?` is not used.

### 16.7 Template

```rust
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
```

`table of` evaluates the bounded query once; `columns` renders once per row in list order; `as student` is the row binding. No `if`/`for` is inside the template.

### 16.8 `unsafe php` snapshot

```rust
fn legacy_bonus(amount: decimal): decimal {
    unsafe php {
        $copy = $amount;
        $copy = $copy + 1;   // does not change WPX `amount`
        return $copy;
    }
}
```

`$amount` is a copy; the block's assignment does not write back. The raw `return` returns from `legacy_bonus`; crossing the declared `decimal` type would warn E-WPX253.

---

## 17. Failure Matrix (semantic)

Each row is checked by inspection against the productions and the decisions above; no parser/type-checker exists yet.

| # | Program fragment | Verdict | Why |
|---|---|---|---|
| 1 | `let x = 1` then `let x = 2` in the same block | **E-WPX221** | same-scope redeclaration (§6.3) |
| 2 | `const N = 1` then `N = 2` | **E-WPX221** | assignment to `const` (§6.3) |
| 3 | `return name` where `name` is a model field and no local exists | **E-WPX221** | bare field/name not in scope (§6.2) |
| 4 | `page = 2` in an endpoint with `paginate` | **E-WPX221** | endpoint-provided locals are immutable (§6.3) |
| 5 | `params: { flag: bool = false }` | **E-WPX222** | `bool` has no conversion intrinsic (§10.4) |
| 6 | `params: { page: int = 1 }` with `paginate` | **E-WPX222** | redeclares a paginate-owned local (§10.4) |
| 7 | `endpoint GET "/x/{id}/{id}"` | **E-WPX223** | duplicate path placeholder (§10.3) |
| 8 | `endpoint GET "/x/{id}"` + `params: { id: string }` | **E-WPX223** | path/params collision (§10.3) |
| 9 | `break` outside a loop | **E-WPX224** | illegal loop control (§7.4) |
| 10 | `fn f(): int { let x = 1 }` | **E-WPX225** | non-void path falls through (§7.1) |
| 11 | `filter f(s: string): string { if s == "" { return s } }` | **E-WPX225** | filter path falls through (§11.3) |
| 12 | header missing `slug` | **E-WPX226** | required header content (§4/§15) |
| 13 | model without `storage:` | **E-WPX227** | storage is mandatory (§9.2) |
| 14 | `storage: table` model without `primary` | **E-WPX227** | table identity required (§9.2) |
| 15 | `balance: decimal { default: "0", auto: now }` | **E-WPX227** | `default` + `auto` conflict (§9.2) |
| 16 | `paginate: default 100, max 50` | **E-WPX228** | default > max (§10.5) |
| 17 | `columns { td { x } }` with no preceding `table of` | **E-WPX229** | columns without table (§12.3) |
| 18 | `table of xs as x` with no `columns` | **E-WPX229** | table without columns (§12.3) |
| 19 | `const X = Student.count()` at module level | **E-WPX237** | non-constant module initializer (§4.2) |
| 20 | `Student.lock(id)` outside a `transaction` | **E-WPX238** | lock requires a transaction (§8.4/§9.3) |
| 21 | `.page(p, n).limit(5)` on one query | **E-WPX238** | page/limit conflict (§9.4) |
| 22 | `.select(Student.id).select(Student.name)` | **E-WPX238** | second `select` (§9.4) |
| 23 | `validate { name: required min(1) }` | **E-WPX239** | unknown constraint (§14.2) |
| 24 | `sanitize { nick: trim }` with no `nick` in `validate` | **E-WPX239** | sanitize key not validated (§10.6) |
| 25 | `student.save()` as a bare statement | **E-WPX213** | unused `Result` (03 §3.5) |
| 26 | `return Student.find(id)?.name` | **E-WPX220** | `?` on `T?`, not `Result` (03 §3.5) |
| 27 | `transaction { transaction { … } }` | **E-WPX219** | nested transaction (03 §3.6c) |
| 28 | `unsafe php { return 1 }` inside a `transaction` | **E-WPX256** | raw return in owned flow (06 §5) |
| 29 | `unsafe php { echo 1 }` in a template output position | **E-WPX257** (warning) | bypasses escaping (06 §5) |
| 30 | endpoint returns `Student.all()` with no `paginate`/`limit` | **E-WPX214** | unbounded list (03 §4.3) |
| 31 | mutating endpoint with no `csrf` | **E-WPX215** | CSRF required (03 §4.3) |
| 32 | `create` call cannot fill a non-defaulted field | **E-WPX216** | compile-time fill check (03 §4.2) |

---

## 18. Traceability

| Semantic rule | Source |
|---|---|
| No runtime engine; direct PHP expansion; per-artifact helpers | 03 §3.6a/§3.6e; 04 §3.14; NFR-01 |
| Build/load/activation/update/deactivation/uninstall phases | 03 §4.2/§4.8; 05 §3.1/§3.6 |
| Module-level declarations + constant initializers | 05 §3.7 (D-47) |
| Import order/registration order; named vs. bare imports; artifact-global names | 05 §3.2–§3.3/§3.5 (D-36/D-42/D-46) |
| Evaluation order/short-circuit/`??` | 04 §3.3/§3.4; 03 §3.4; 3.1 §6/§7 |
| Scopes/shadowing/redeclaration | 03 §3.1; 04 §3.3 (parameter assignment invalidates narrowing) |
| Functions, positional calls, constructors | 03 §3.2/§3.3; 04 §3.7 |
| Blocks as expressions; `if`/`while`/`for`; `match` | 03 §3.4; 04 §3.9 |
| `Result`, `?`, `transaction`, `lock`, unused `Result` | 03 §3.5–§3.6; 02 Scenario 6 |
| Models, storage, defaults, `auto`, `primary`, `post_type` | 03 §4.2; 04 §3.8; 05 §3.1 |
| `find`/`find_or_fail`/`create`/`save`/`lock`/`refresh` | 03 §3.5; 04 §3.12 |
| Query typing, `select` records, evaluation positions, envelope | 04 §3.13; 03 §4.3 |
| Endpoint pipeline, `permission`/`csrf`/`params`/`paginate`/`sanitize`/`validate`, return rule | 03 §4.3; 02 Scenario 7 |
| Path `{name}` syntax | 3.1 §5.5 (D-72); binding/typing decided here (§10.3) |
| `validated()`/`input()`/`sanitize`/`validate` meaning | 03 §4.3; 04 §3.12 |
| Hooks/filters, `?` illegality, filter returns | 03 §4.4 |
| `admin_page`/`content`/`table of`/`columns`/`as` | 03 §4.5; 02 Scenario 11 |
| Blocks, attributes, `render`, `edit` deferred | 03 §4.6; D-12 |
| Template grammar and v0.1 limits | 3.1 §5.9 (D-70/D-74); 03 §4.5–§4.6 |
| `unsafe php` raw body, binding in/out, return, `E-WPX253`/`256`/`257` | 06 §3.2/§3.10; 02 §4.1 |
| Whitelist adapters (`none`/`false_to_null`/`wp_error_to_result`) | 06 §3.6; 04 §3.5 |
| DateTime boundary form | 06 §3.9 |
| Error codes 201/210–220/230–251/252–258 | 03 §3.5; 04 §3.4/§3.9; 05 §3.8; 06 §3.12 |
| New codes 221–229/237–239 | **D-89** (this document) |

---

## 19. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| Type checking, inference, widening, equality/truthiness typing, match-arm unification, record/query typing | **3.3 Type Rules** |
| Escape contexts, `raw`/`link` warnings, sanitizer whitelist, capability/CSRF policy, admin/block required permissions, `unsafe php` output warning policy | **3.4 Security Semantics** |
| WPX→PHP shapes, serialization, HTTP status selection, HTML table structure, query SQL/row-lock SQL, `post_meta` mapping details, automatic `updated_at` | **3.5 Compilation Rules** / Phase 6.4 |
| Supported versions, migration, multisite, compatibility guarantees | **3.6 Compatibility Rules** / Phase 6 |
| Parser recovery, diagnostics, source maps | Phase 4.3 |
| Compiler implementation | Phase 4.1 / 5.1 |
| `edit` (Gutenberg half) | Phase 8 (D-12) |
| WP object wrappers (`Post`, `User`, `Term`) | Phase 6 (06 D-52) |
| Template branching and call-shaped output expressions | post-v0.1 (D-74) |
| Broader `params` types (`bool`, list/map, records) | post-v0.1 (additive; needs a conversion rule) |
| Automatic `updated_at` maintenance | Phase 6.4 (model/database milestone) |
| Stable SQL ordering/tie-breakers, NULL ordering | 3.5 (implementation detail) |
| Block-attribute guard policy for missing/ill-typed values | 3.4 (boundary guards) |
| String interpolation, block comments, non-empty map literals, named arguments, named constraint arguments | post-v0.1 (3.1 §11) |

---

## 20. Acceptance Status (honest)

| Criterion | Status |
|---|---|
| Execution model (build/load/request) defined | ✅ |
| Declarations vs. runtime, module bindings, registration order | ✅ |
| Evaluation order, short-circuit, `??`, assignment order | ✅ |
| Scopes, shadowing, same-scope redeclaration, assignment/immutability | ✅ |
| Functions, calls, control flow, blocks-as-expressions, `match` | ✅ |
| `Result`, `?`, `transaction` exits, thrown exceptions | ✅ (with the 03/06 wording resolution recorded) |
| Model structural rules, `create`/`save`/`lock`/`refresh`, query meaning | ✅ |
| Endpoint pipeline order, path parameters, `params`, `paginate`, `sanitize`/`validate` | ✅ |
| Hooks/filters boundary typing and return obligations | ✅ |
| Admin pages, blocks, template evaluation/iteration order | ✅ |
| `unsafe php` binding/return semantics | ✅ |
| Canonical `validate` spelling | ✅ (space-joined canonical; dotted accepted) |
| 3.1 §11 semantic deferrals resolved or re-deferred with destinations | ✅ |
| New codes single-meaning and outside existing ranges | ✅ (E-WPX221–229, 237–239) |
| Valid examples checked against approved docs (by inspection) | ✅ |
| Failure matrix exercises each new code | ✅ |
| Cited by section ID only | ✅ |
| No new language surface added | ✅ |
| Executed/verified by a compiler | ❌ **untested** until Phase 5/7 — no compiler exists |
| Reviewed and approved by owner | ✅ owner approved v0.1 as drafted ("ok next") |
| Milestone 3.2 marked complete | ✅ complete on approval |

---

## Appendix A — Issues found in approved docs (not changed here, or resolved by decision)

1. **02 Scenario 7 Style C's validate-before-sanitize numbering is superseded.** The approved 03 §4.3 fixes `sanitize` **first**, `validate` **second on the sanitized values**. The 02 numbering (validation (2), sanitization (3)) is an older sketch; §10.2 adopts 03. No approved syntax changes.
2. **02 Scenario 6's Style C bare `student.save()` and `Enrollment.create(...)` violate 03 §3.5 E-WPX213.** That sketch predates the unused-`Result` rule; the semantic examples use `?` or `match`. This is a documentation-era inconsistency, not a language contradiction.
3. **03 §4.2 declares both `created_at` and `updated_at` as `auto: now`.** 03 frames `auto` under "how `create` fills non-validated fields", so 3.2 defines `auto` as **create-time only**; `save()` does not rewrite it. Automatic `updated_at` maintenance is therefore deferred to Phase 6.4. The example's two `auto: now` fields cannot both be "current time on every write" without changing `created_at`, so the create-time reading is the coherent one.
4. **3.1 §7.1.14's `Student.find_or_fail(id)?` assumed `id` is `int`.** 3.2 decides path parameters are `string` (D-78), so the example needs `int(id)` under 3.3. 3.1 explicitly deferred the type to 3.2; the example is illustrative.
5. **03 §3.6c says an early `return X` in a transaction rolls back; 06 §3.10 says a thrown exception rolls back and rethrows.** 3.2 adopts 03's exit table (normal = commit; every early exit = rollback) and resolves the exception wording by context: a `Result`-returning/endpoint transaction returns `failure("transaction_failed", …)` (03 §3.6c); a non-`Result` context rethrows (06 §3.10). The difference is recorded, not hidden.
6. **3.1 §5.9 says a `return` inside a template is E-WPX256; 06 §5's registry limits E-WPX256 to a `return` inside `unsafe php`.** 3.2 reads both coherently: a WPX `return` directly in a template and a raw PHP `return` inside an `unsafe php` block in a template/transaction are E-WPX256; a WPX `return` inside a **transaction** is allowed and rolls back (03 §3.6c), because it is compiler-owned.
7. **02 Style C's `columns` example uses bare `student` without `as`.** 03 §4.5 and 3.1 §5.9 require row variables to be introduced with `as`; 02's older sketch is superseded. The semantic examples use `as student`.
8. **`params:` has only one approved example (`page: int = 1`).** 3.2 restricts bindable types to those with a conversion intrinsic (`string`, `int`, `decimal`, `datetime`, `email`; nullable variants). Broader types are additive later; this is a 3.2 decision, not an approved-doc fact.
9. **`validate` uses two approved spellings.** 03's model-field examples use the dotted form; 02 Style C/04 §3.12 use the space-joined form. 3.2 declares them equivalent and makes space-joined the canonical formatter form (D-88). This is formatting, not a semantic change.
10. **Header required fields are not enumerated in an approved doc.** 3.2 requires `name`, `slug`, `version`, `requires` (with `php` and `wordpress`), and `api`; `drop_on_uninstall` is optional and defaults to `false` (03 §4.1/§4.8; 05 §3.6). This is a 3.2 decision derived from the approved shape; if the owner wants fewer required fields, it is a small compatibility decision.
11. **Model `primary`/`table`/post-meta structural rules are not explicit in 03 §4.2.** 3.2 requires one `int` primary for table models and no primary/table for post-meta models (identity = post id). This formalizes the approved examples and D-9; it is recorded as a 3.2 decision.
12. **Query chain edge rules are not explicit in 04 §3.13.** 3.2 makes `page`/`limit` mutually exclusive, allows multiple `where`/`order`, and forbids a second `select`/`page`/`limit`. Alternative accumulation rules would be a design change; the chosen rules are the least surprising and deterministic.
13. **`where` predicates use SQL comparison, not WPX `==`.** 03 §4.3 says field-reference comparisons compile to SQL; SQL collation/case rules can differ from WPX's value equality (04 §3.4). This is a **named difference**, documented here; 3.5 defines the exact SQL.
14. **Block attributes without defaults.** 3.2 treats them as boundary assertions (like hook parameters) and does not invent a zero value; the guard/required policy is 3.4. The approved capstone attribute has a default, so the common case is unambiguous.
15. **No claim of zero contradictions or verified execution.** The approved docs contain the illustrative sketches above; 3.2 records them. All semantic claims are design-level and untested until a compiler exists (Phase 5) and benchmarks run (Phase 7).

---

## Appendix B — Phase 3 review errata (informative; supersedes only the rows named)

> This appendix records refinements agreed during the Phase 3 review of 3.3–3.6. It does **not** reopen this approved milestone: the approved text stands except where a row below explicitly supersedes it. Each item names the section it adjusts and the owning milestone that now fixes the detail.

| # | Section adjusted | Superseded reading | Corrected reading (owner) |
|---|---|---|---|
| B.1 | §8.4, Appendix A.5 | "A thrown PHP exception … return `failure(\"transaction_failed\", message)` (Result context) or rethrow" — one catch, message exposed | **Instruments are split by class (3.5 D-162):** `\Error` (incl. E-WPX236 division) and any non-`\Exception` `\Throwable` ⇒ rollback then **rethrow unchanged**; `\Exception` ⇒ rollback, **log**, then in a `Result`/endpoint context return the fixed generic `failure(\"transaction_failed\", \"The transaction could not be completed.\")`, and in a non-`Result` context **rethrow** the original exception. No exception message reaches the client. |
| B.2 | §10.7 | envelope `{ items, page, per_page }` | The `paginate:` envelope also carries **`total: int`** — the unpaginated row count (3.3 §11.5; 3.5 §8). |
| B.3 | §10.7 | `failure` reaches the boundary as a REST error; status selection delegated to 3.5 | **Status mapping is fixed (3.5 D-161):** `validation_failed`→400, pipeline permission/CSRF→403, `not_found`→404, `db_error`/`transaction_failed`→500, any other user code→400; success 200. |
| B.4 | §11.2 | A mistyped hook/filter argument is a boundary `TypeError` | **Non-fatal (3.5 D-166):** an action logs and skips; a filter logs and returns its first argument unchanged. The callback contract survives a bad third-party argument. |
| B.5 | §4.3 | "Registrations take effect at load" as direct calls | The **side-effect order** is unchanged (depth-first import order, declaration order), but registration is **attached to WordPress actions** (3.5 D-165): REST → `rest_api_init`; post types + blocks → `init` priority 9; admin pages → `admin_menu` priority 9; declared hooks/filters add directly. |
| B.6 | §10.3 | path parameters read like other request parameters | Path placeholders come from **`WP_REST_Request::get_url_params()`**, not `get_param()` — WP's parameter order (JSON → POST → GET → URL → defaults) would otherwise let a query value shadow `{id}` (3.5 D-160/§8). Still an immutable `string`. |
| B.7 | §12.2, Appendix A.14 | Blocks have no permission surface; only attribute guards | **Every block requires `permission: public` or `permission: capability(\"…\")`** (3.4 D-158; grammar 3.1 v0.3 §5.5). Missing ⇒ E-WPX201; the render callback checks the capability. Attribute guards are unchanged and still follow the missing/mistyped policy. |
| B.8 | §12.3 | template output may be `bool` | **`bool` is not renderable** (3.3 §14.3; 3.4 §8.3): `string(bool)` does not exist. Render a string (`if flag { \"Yes\" } else { \"No\" }`); `bool` remains valid in JSON serialization. |
| B.9 | §9.4 / §9.6 | `Query<T>` is a pure compile-time description with no runtime value | **`Query<T>` has a runtime descriptor** (3.5 D-163): a stored query is a value and re-evaluates per evaluation position, now via the vendored `Query` class and `Model::fetch`/`Model::count`. A `post_meta` model has **no query/chain/lock surface** — `T.all()`, a chain, or `T.lock(id)` is **E-WPX268** (3.3 §11.3; 3.5 §9/§10). |
| B.10 | §12.1 / §12.2 | (no conflict) | Block example in 3.1 now declares `permission: public`; admin pages still require `capability(...)` (3.4 §9.1). Recorded for consistency, not a change to 3.2 text. |
| B.11 | §9.3.1 step 3, Appendix A.11 | Omitted fields must have `default:`/`auto:`; a nullable field with neither is **E-WPX216** | A nullable field (`T?`) with no default/auto is **fillable with `null`** on `create` (3.3 D-157): the column is `NULL`-able (3.5 §10.1), so omission is well-defined. All other omitted fields still require `default`/`auto` (E-WPX216). |

**Still open from Appendix A:** A.8 (broader `params` types), A.10 (header field set), A.11 (model structural rules; nullable fill superseded by B.11), A.12 (query-chain edges) are unchanged 3.2 decisions, not errata. A.3 (`auto` create-time only), A.4 (path params are `string`), A.5 (superseded by B.1), A.14 (superseded by B.7) remain recorded. Nothing here adds language surface: B.1–B.11 are generation/runtime/type details owned by 3.3/3.4/3.5; B.7 is the 3.1 v0.3 grammar addition already approved by the review.

---

*Next: 3.3 Type Rules — formalize 04's checking, inference, widening, equality/truthiness, record/query/pattern typing, and the type-error codes this document cites without deciding.*
