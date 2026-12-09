# WPX Compiler Architecture — 4.2 Intermediate Representation (WPIR)

**Version:** 0.1 (Reviewed — Dec 2026)
**Phase:** 4 — Compiler Architecture & Infrastructure
**Status:** ✅ Reviewed (review complete Dec 2026, fixes applied)
**Governing docs:** `BLUEPRINT.md` §1 (WPX → WPIR → native PHP) · `03-syntax-design.md` v0.3.3 §3.6 (compilation shapes WPIR must express) · `04-type-system.md` v0.3 · `06-native-interop.md` v0.2 · **`02-semantics.md` v0.1 + Appendix B errata B.1–B.11** (exit tables, pipeline) · `03-type-rules.md` v0.1 (draft — typed nodes) · `04-security-semantics.md` v0.1 (draft — check annotations) · **`05-compilation-rules.md` v0.1 (draft — the lowering target WPIR feeds)** · [4.1 Compiler Architecture](01-compiler-architecture.md)

> **What this document is:** the design of **WPIR**, the typed intermediate representation between the checked AST and PHP generation — its node families, the desugarings lowering performs, the metadata every node carries (types, spans, scales), and how a future TypeScript target reuses it.
>
> **What it is not:** the AST (**4.1 §4**), PHP emission text (**3.5** — WPIR is below the language, above PHP; codegen consumes WPIR), or implementation (**Phase 5.4**).

> **v0.1 draft note (decisions D-143…D-146):**
> 1. **WPIR nodes describe WordPress-level operations, not PHP text** — `Endpoint`, `PersistenceOp`, `QueryPlan`, `Transaction` — so a second target can reuse the tree (D-143).
> 2. **Lowering desugars once:** `?`, transactions, `match`, conversions (literal-folded), query chains (→ `QueryPlan`), templates (context-annotated), model calls (→ persistence ops), whitelisted calls (→ adapter-wrapped calls) (D-144).
> 3. **Every WPIR expression node carries its checked type, span, and (for decimals) static scale facts**; WPIR is immutable and has a stable textual dump for tests (D-145).
> 4. **One target in v0.1 (PHP);** targets are a trait + capability flags, and unsupported-node-per-target is a generation error, never a silent drop (D-146).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Design WPIR completely enough that Phase 5.4/5.5 can implement lowering and PHP generation without inventing intermediate semantics — every 3.5 generation rule is expressible as a WPIR→target mapping. |
| **Deliverables** | D-143…D-146 · node families (§3) · lowering/desugaring table (§4) · metadata (§5) · multi-target rules (§6) · traceability/deferrals/acceptance (§7–§9) |
| **Dependencies** | ✅ 4.1 (typed AST input) · ✅ 3.5 generation shapes (output contract) · **produces:** Phase 5.4 WPIR implementation, 4.4 snapshot tests of dumps |
| **Acceptance criteria** | ① every 3.5 § rule traces to a WPIR node + mapping ② desugarings preserve 3.2 exit/evaluation tables ③ metadata sufficient for codegen (types/scales/spans) with no AST lookups ④ dump format stable for golden tests |
| **Testing** | Design-level; **untested** until Phase 5.4/4.4 harness runs dumps. |

---

## 1. Scope: Decides vs Defers

**Decides now:** WPIR's level of abstraction · node families · the lowering table (AST construct → WPIR) · node metadata · dump format · target/trait contract.

**Defers:** AST/checker internals → **4.1/Phase 5.2–5.3** · PHP text shapes → **3.5** (draft shapes consumed as drafted) · TS node mappings → **Phase 8** · WPIR serialization for caching → **4.3** (content-hash cache may store dumps; format versioned there).

## 2. Decisions — D-143 … D-146

| ID | Decision | Chosen | Where |
|----|----------|--------|-------|
| D-143 | Abstraction level | **WP-semantic nodes, not PHP text** (`QueryPlan`, `PersistenceOp`, `Template`, `Transaction`, `Endpoint`, `RegistrationSeq`) | §3 |
| D-144 | Desugar at lowering | **`?`, transactions, conversions, chains, templates, model/whitelist calls, `match` all lower once in WPIR; codegen sees only WPIR primitives** | §4 |
| D-145 | Node metadata | **result type + span on every expr; decimal scale facts; immutability; stable dump (`wpir-dump/v1`)** | §5 |
| D-146 | Targets | **trait per target + capability flags; PHP only in v0.1; unsupported node ⇒ generation error** | §6 |

---

## 3. Node Families (D-143)

A WPIR program is a list of per-package **modules**, each holding declarations lowered from one WPX file, plus the artifact's registration sequence (4.1 §5), grouped by WordPress action/priority per 3.5 §3/D-165 (REST → `rest_api_init`; post types + blocks → `init` priority 9; admin pages → `admin_menu` priority 9; declared hooks/filters register directly), preserving depth-first import + declaration order within each callback (3.2 §4.3; Appendix B B.5). Node families:

| Family | Representative nodes | Carries |
|---|---|---|
| **Program/module** | `Module { package, decls }`, `RegistrationSeq` | WP-action/priority grouping (D-165), symbol identities, source file |
| **Declarations** | `FnDecl`, `ClassDecl (+fields/methods)`, `ModelDecl { storage, fields, methods, validate }` | signatures with WPX types (mapped by codegen, 3.5 §4) |
| **Statements** | `Let/Const(typed)`, `Assign(place)`, `Return`, `ExprStmt`, `If`, `While`, `ForIn`, `Break/Continue`, `Block`, `Transaction`, `UnsafePhp(raw, span)` | places resolved to typed lvalues |
| **Expressions** | literals (incl. folded conversions), `Binary(op, scale?)`, `Call(fn-ref)`, `MethodCall`, `FieldGet`, `Index`, `ListLit`, `RecordLit`, `Match`, `Coalesce`, `Not`, `EarlyExit`, `Template` (items: `TemplateTable`, `Element`) | result type on every node (§5) |
| **WP operations** | `EndpointDecl { pipeline steps }`, `HookDecl`, `FilterDecl`, `AdminPage`, `BlockDecl { permission, attributes, render }`, `PostTypeDecl`, `SanitizePipeline` | metadata verbatim from declarations (3.5 §§8/11/12) |
| **Persistence/query** | `PersistenceOp::{Find, FindOrFail, Create, Save, Lock, Refresh}`, `QueryPlan { model, predicates, select?, orders, page/limit }`, `FieldRef`, `Predicate` trees | schema references, row type; a `QueryPlan` lowered to code is a **runtime `Query` descriptor** (3.5 D-163), so a stored plan re-evaluates and `count` shares the predicate set |
| **Interop** | `NativeCall { symbol, adapter, signature }`, `Convert { kind, arg }` | adapter from registry (06 §3.5); folded literal conversions are `Literal` nodes (§4) |

Deliberately **absent**: PHP syntax nodes (no `Echo`, no `ArrayPush` — codegen owns PHP idioms, 3.5), WPX surface nodes that lowering consumed (§4), and any "unknown/dynamic" node (the checker has already rejected everything untypable; `unsafe php` is the only opaque node).

## 4. Lowering Table (D-144)

Each row is AST construct → WPIR, preserving 3.2's tables. Codegen (3.5) then maps primitives mechanically.

| AST construct | WPIR | Rule |
|---|---|---|
| `e?` | `EarlyExit { value: e }` in expression position | codegen emits the 3.5 §6 if-block (inside `Transaction`, the rollback outcome) |
| `transaction {}` | `Transaction { body }` (statement) | codegen wraps per 3.5 §6/D-162 — `\Error` (incl. E-WPX236 `\DivisionByZeroError`) rolls back and rethrows in **all** contexts; `\Exception` rolls back, logs, and becomes the fixed generic `transaction_failed` in a `Result`/endpoint context, and is rethrown in a non-`Result` context (no message leak) |
| `match s { arms }` | `Match { subject, arms: [(pattern, body)] }` | patterns stay symbolic (`Literal`, `Wildcard`, `Success(bind)`, `Failure(bind)`); exhaustiveness already checked (E-WPX233) |
| conversion intrinsic, literal arg | `Literal` (folded value + type) | folded at lowering (3.3 §9); non-literal ⇒ `Convert { kind, arg }` |
| query chain | `QueryPlan { … }` | `where` predicates become `Predicate` trees (field-ref comparisons, `&&`/`\|\|`); `select` fixes row type; `order`/`page`/`limit` fields; evaluation positions are where codegen materializes (§9 of 3.5) |
| `Model.find/create/save/…` | `PersistenceOp` | `create` carries the §11.3-compatibility-verified record + a `fill` descriptor (record values → `default:`/`auto:` → `null` for omitted nullable fields; 3.2 §9.3.1 as superseded by Appendix B B.11; 3.3 §11.3); `save` carries field list |
| template / `content` | `Template { items }` with per-output **context annotations** (text/attr/url/raw — 3.4 §8) | `table of`+`columns` become `TemplateTable { source: QueryPlan␣or␣expr, row_var, body }`; markup elements become `Element { tag, attrs, children }` |
| endpoint body | `EndpointDecl { method, path, path_params, permission, csrf { context, action? }, params, paginate, sanitize[], validate, body, boundary: EndpointOut }` | pipeline steps as data, in 3.2 §10.2 order regardless of source order (route/path binding and the `EndpointOut` boundary are owned by 3.3 §11.6/3.5 §8; failure→HTTP status mapping stays owned by 3.5 §8/D-161, not restated here) |
| whitelisted call | `NativeCall { symbol, adapter, signature }` | adapter + registry signature from the selected snapshot (4.1 §6; 06 §3.5) |
| `unsafe php {}` | `UnsafePhp { raw_text }` | verbatim; bound locals are codegen's snapshot copy (3.5 §13) |
| sanitizer pipeline | `SanitizePipeline [stage…]` on the endpoint/field | stage names validated (E-WPX263); expansion at codegen (3.5 §7) |
| block `attributes` | `BlockDecl { permission: Public \| Capability(name), attributes: [(name, type, default?)], render }` | `permission` is checked in the render callback before the attribute guard (3.5 §11; policy 3.4 §9.2/D-158, missing ⇒ E-WPX201); the attribute guard itself is a codegen obligation from the schema, not a node |

**`QueryPlan` is not flattened to one SQL string at lowering.** It lowers to a `<RootSlug>\WPX\Query` descriptor instance (3.5 D-163): the plan's predicates/orders/projection become descriptor state, values remain bound parameters, and evaluation calls `Model::fetch($query)` / `Model::count($query)`. This keeps a stored `Query<T>` a value (re-evaluated per evaluation position, 3.2 §9.4) and lets the pagination envelope's `total` reuse the same predicate set. A `post_meta` model's `QueryPlan`/`Lock` is rejected earlier as E-WPX268, so no descriptor for it reaches codegen (3.5 §9).

## 5. Node Metadata (D-145)

Every expression node carries: **`ty`** (the 3.3 type, e.g. `Decimal { scale: Known(2) | Carried }`, `Nullable(T)`, synthesized record shapes by identity), **`span`** (4.1 §4), and where relevant: decimal **static scale** (3.3 §8.2 — `Known(s)` when operand types fix it, else `Carried`), **literal values** for folded conversions, and **symbol references** (resolved declaration ids, never names-as-strings for user symbols; native symbols keep registry names, 06 §3.5).

WPIR is **immutable after lowering** (builders construct; passes transform by rebuild). A canonical textual dump (`wpir-dump/v1`: S-expression-ish, sorted by construction order) is defined for golden tests (4.4) and cache keys (4.3) — dumps are compiler-internal, versioned with the compiler, and never shipped in `dist/`.

## 6. Targets (D-146)

Code generation is a **trait** (`CodegenTarget`: emit module/decl/expr family methods) with **capability flags** per node family (`transactions`, `templates`, `persistence`, …). v0.1 ships exactly one target — PHP (3.5) — with all capabilities on. A future TS target (Phase 8, D-12) implements the trait for the subset it supports; a node whose capability is off is a **generation error naming the construct** (never a silent skip — S-3). WPIR itself stays target-neutral above the `NativeCall`/`UnsafePhp` nodes, which are PHP-target-only by construction (capability `native-php: false` for TS, forcing those programs to `unsafe`-equivalent explicit errors rather than fake support).

## 7. Traceability

| WPIR element | Source |
|---|---|
| Typed AST input, spans | 4.1 §§3–4 |
| `?`/transaction expansion contract | 3.5 §6/D-162; 3.2 §8.4 as superseded by Appendix B B.1 |
| QueryPlan fields, PK ordering obligation | 3.5 §9; 3.2 §9.4 |
| Persistence ops + fill descriptor | 3.2 §9.3 + Appendix B B.11 (nullable fill); 3.3 §11.3; 3.5 §10 |
| Template context annotations | 3.4 §8; 3.2 §12.3 |
| Endpoint pipeline as data | 3.2 §10.2; 3.4 §3 |
| Adapter-carrying native calls | 06 §3.5/§3.6; 3.5 §13 |
| Decimal scale facts | 3.3 §8.2 (draft); 03 §3.6d |
| Dump for tests/cache | 4.4 §harness; 4.3 §caching |

## 8. Deferrals

| Item | Destination |
|---|---|
| WPIR builder API ergonomics | Phase 5.4 |
| TS mapping per node | Phase 8 |
| WPIR binary serialization | 4.3 (cache) / Phase 5.1 as needed |
| Optimization passes above WPIR (inlining, dead code) | post-v0.1 (v0.1 codegen is direct; NFR-02 measured in Phase 7 first) |

## 9. Acceptance Status (honest)

| Criterion | Status |
|---|---|
| Node families cover 3.5's generation surface | ✅ |
| Lowering table preserves 3.2 exit/evaluation semantics | ✅ |
| Metadata (types/scales/spans/symbols) sufficient for codegen | ✅ |
| Dump format defined for tests | ✅ |
| Target contract (PHP now, TS later) | ✅ |
| Implemented | ❌ **untested** — Phase 5.4 |
| Review complete | ✅ Dec 2026 (owner-authorized; 35 findings across 4.1–4.4 fixed) |

## Appendix A — Recorded tensions

1. **"Target-neutral" vs PHP-first reality.** WPIR nodes like `Transaction` and `PersistenceOp` are WordPress semantics, but their *existence* is justified by the PHP target (03 D-12). §6's capability flags keep that honest: neutrality is claimed only where a second target plausibly walks the same nodes, and `NativeCall`/`UnsafePhp` are openly PHP-only.
2. **No optimization passes in v0.1.** 3.2 §3.4 forbids reordering side-effecting expressions, speculating calls, and memoising results anyway; WPIR passes beyond lowering would fight S-4 (auditable generated code). If Phase 7 benchmarks demand them, they enter as a reviewed WPIR amendment, not a codegen improvisation.

---

*Next: 4.3 Compiler Infrastructure — diagnostics and recovery, source spans/maps, and the deterministic build pipeline (lock verification, caching, assembly).*
