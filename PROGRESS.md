# WPX — Progress Tracker

**Last updated:** December 2026
**Current phase:** Phase 6 — WordPress Integration (Phase 5 complete; driver CLI/build pipeline and WordPress execution cells remain Phase 9/10 work per 4.3/4.4; Phase 3 approved (3.3–3.6 owner sign-off Dec 2026); Phase 4 reviewed complete; Phase 1 blueprint approval still pending owner sign-off)

> Status legend: `⬜ Not started` · `🔨 In progress` · `✅ Complete` · `🧊 Blocked` · `⏭️ Deferred`

---

## Overall Status

| Phase | Name | Status | Completion |
|-------|------|--------|------------|
| 1 | Foundation & Product Definition | 🔨 In progress | 1.1–1.2 done; 1.3/1.4 drafted in `BLUEPRINT.md` |
| 2 | Language Research & Design | ✅ Complete | 2.1–2.5 approved |
| 3 | Language Specification | ✅ Complete | 3.1–3.6 approved (3.3–3.6 approved Dec 2026 with D-156…D-170 fixes; spec v0.1 reached) |
| 4 | Compiler Architecture & Infrastructure | ✅ Complete | 4.1–4.4 reviewed v0.1 (35 findings fixed Dec 2026; design only, no code yet) |
| 5 | Core Compiler Implementation | ✅ Complete | 5.1–5.7 done (lexer/parser, resolve/semantics, type checking, WPIR, PHP generation, diagnostics/driver, corpus/testing; 184 tests green) |
| 6 | WordPress Integration | ⬜ Not started | 0% |
| 7 | Security & Performance Engineering | ⬜ Not started | 0% |
| 8 | Frontend & Advanced Development | ⬜ Not started | 0% |
| 9 | Developer Experience & Tooling | ⬜ Not started | 0% |
| 10 | Validation, Release & Ecosystem | ⬜ Not started | 0% |

**Overall progress: 22 / 50 minor milestones complete (2.1–2.5, 3.1–3.6, 4.1–4.4 reviewed, 5.1–5.7 implemented — Phases 2–5 complete); Phase 1 blueprint approval still pending owner sign-off**

---

## Phase 1 — Foundation & Product Definition 🔨

**Objective:** A clear, technically feasible WPX product blueprint.
**Deliverable:** `Product Blueprint`

| ID | Milestone | Status | Notes |
|----|-----------|--------|-------|
| 1.1 | Problem Definition | ✅ Complete | Solved/unsolvable problem matrix documented in `BLUEPRINT.md` §3 |
| 1.2 | Product Vision | ✅ Complete | Vision and core principles captured in `PROJECT_REQUIREMENTS.md` §1, §3 and `BLUEPRINT.md` §4 |
| 1.3 | Product Scope | 🔨 In progress | v0.1 scope drafted in `BLUEPRINT.md` §6 — awaiting approval |
| 1.4 | Technical Feasibility | 🔨 In progress | Recommendations made (D-02 Rust, D-03 PHP-only, D-01 hybrid syntax) in `BLUEPRINT.md` §7 — feasibility study pending |
| 1.5 | Architecture Overview | ✅ Complete | Five components + boundaries defined in `BLUEPRINT.md` §1, §5 |

> **Note:** Phase 2.1 (Language Philosophy) has been started in parallel, pending final Phase 1 blueprint approval.

### Phase 1 Exit Criteria Checklist

- [ ] Target developers and use cases documented
- [ ] In-scope / out-of-scope list for v0.1 approved
- [ ] Compiler language evaluation completed with recommendation
- [ ] Technical limitations and risks listed
- [ ] Component architecture diagram approved
- [ ] **Product Blueprint document written and approved**

---

## Phase 2 — Language Research & Design 🔨

**Objective:** Documented language design with consistent syntax and semantics.
**Deliverable:** `Language Design Documents` (in `docs/language-design/`)

| ID | Milestone | Status | Notes |
|----|-----------|--------|-------|
| 2.1 | Language Philosophy | ✅ **Approved (v0.3)** | Six-point review resolved: constraints vs ranked tradeoffs (Safety/Performance/Power = floors, "readability never beats safety"), hidden-magic definition, security-corrected example (deny-by-default, `edit_posts`, pagination), Style C renamed Natural, Five Security Principles (S-5 added), feasibility = veto; three-level mapping + dependencies/read-write-debug testing added. **D-1 resolved — 2.2 unblocked** |
| 2.2 | Syntax Design | ✅ **Approved (v0.3)** | Two review rounds resolved (18 items + 16 items): decision log D-3…D-13 with whole-example rationale · expensive/cheap split · `find(): T?`/`find_or_fail(): Result<T>`, persistence `Result`, unused = E-WPX213 · `Result`/`?`/transaction/**exit paths**/decimal-operator compilation · per-plugin helper namespaces · decimal scale/rounding/equality · `postType` + explicit `post_type:` pairing · lifecycle (dbDelta, `uninstall.php`, update note) · endpoint built-ins + return rule + sanitize→validate · honest consistency laws · capstone + reference examples coherent · error-code registry (201, 210–220) · citations verified vs 01/02 (3 corrected, 3 spot-checked) — **approved by owner ("ok next"); 03 is now the governing doc for 2.3** |
| 2.3 | Type System | ✅ **Approved (v0.2)** | Two rounds: D-14…D-33 decided — static checking, no `float`, annotations + widening subsumption, `T?` narrowing + `??`, no truthiness, equality (email/string, `T?`/`T`, decimal/int; E-WPX235), coercion + failure categories (domain→`Result`, program→checked runtime; E-WPX232/236), fallible conversions → `T?`, generics (`T??` collapse, `Result<void>`, `failure` inference), constructor-pattern `match`, records replace `any` (validate synthesizes; `create` record-typed), `Query<T>`/`Predicate<T>`/select→record rows + envelope, whitelist adapters+status, value semantics + C2 correction, plugin-private visibility, no inheritance/interfaces (one standard), `??` (D-30), frozen core methods · 12 hand traces · verifications run directly · `Student.refresh` gap in 03 flagged — **approved by owner ("ok next now")** |
| 2.4 | Module & Package System | ✅ **Approved (v0.2)** | Two rounds: **app vs library kinds** (libraries: no `plugin{}`/`header{}`; only types/functions/models `storage: table`; endpoint/hook/filter/postType/block/admin forbidden = **E-WPX250**; root app owns library table lifecycle, D-48) · **WPX deps pinned** `{path}`/`{git, tag}` (semver/registry deferred together) · **canonical imports only** (local `"path.wpx"` / package ID / `as` alias; named imports **never register** — E-WPX248 warn; unreachable file E-WPX249 warn) · **per-package namespaces** + **artifact-global collisions** = E-WPX251 · **Composer namespace rewriting** (Strauss-style) + `--no-scripts` + recorded audit · **two runtime gates** (activation + `plugins_loaded` skip/notice, WP 6.5 `Requires Plugins:`) · **E-WPX245 enforced** · root-only allowlists · constant-only module init (D-47) · registry 240–251 · **approved by owner ("ok next now")** |
| 2.5 | Native Interoperability | ✅ **Approved (v0.2)** | Review round: **generated registry** from `wordpress-stubs`/reflection (all `unverified`; `verified` needs a recorded audit; every doc entry checked) · **`wp_delete_term` withdrawn** (core: `(int, string, array\|string = []): bool\|int\|WP_Error`, `0` = default term) · **`get_option` → `string?`** (`mixed`; no default injected; 03 example `?? ""`) · **guards non-fatal** (nullable-only, mismatch → `null`) · **primitives-only** registry; datetime = UTC `Y-m-d H:i:s`, no implicit local conversion · **`declare(strict_types=1)`** decided · `unsafe php` `return` in `transaction`/`template` = E-WPX256, output = E-WPX257; body lexing → Phase 3.1 · **token-based** rewriting (limits stated), `WPX\*` exempt · **typed allowlists** (generated signature; untypable → E-WPX254 hint `unsafe`) · **library rule construct-level** + E-WPX258 heuristic · ASCII adapters · one versioning scheme · codes 252–258 · section-ID citations · capability matrix · **approved by owner ("ok done")** |

**Dependencies:** Phase 1 complete (blueprint approval still pending — 2.1 started in parallel).

---

## Phase 3 — Language Specification ✅

**Objective:** WPX Language Specification v0.1.
**Deliverable:** `WPX Language Specification v0.1`

| ID | Milestone | Status | Notes |
|----|-----------|--------|-------|
| 3.1 | Formal Grammar | ✅ **Approved (v0.3)** | `01-formal-grammar.md` — D-62…D-75; tokens/newline rule; `unsafe php` PHP-state lexer; full EBNF; precedence; E-WPX100–119 (113 retired → 117/118/119); keyword/record/attribute names; path placeholders; `hook init`; template v0.1 limits. v0.1 rejected, v0.2 approved; **v0.3 adds the reviewed block `permission` production (D-158)** |
| 3.2 | Language Semantics | ✅ **Approved (v0.1 + Appendix B)** | `02-semantics.md` — D-76…D-89: strict left-to-right evaluation + short-circuit/`??`; lexical scopes/shadowing (E-WPX221); path params bind immutable `string` (`int(id)` explicit, E-WPX223); `params` typed binding (E-WPX222); endpoint pipeline auth→permission→csrf→params→sanitize→validate→body; lazy `Query<T>`/persistence + model structural rules (E-WPX227/238); canonical space-joined `validate` (E-WPX239); transaction commit-only-on-normal-completion; codes E-WPX221–229, 237–239. **Appendix B records Phase 3 review errata (transaction split, envelope `total`, status map, non-fatal hooks, WP action mapping, `get_url_params`, block permission, bool output, Query descriptor)** |
| 3.3 | Type Rules | ✅ **Approved (v0.1)** | `03-type-rules.md` v0.1 — D-90…D-103 + **D-156/D-157**: closed type set (no float/any), widening/refinement/nullability, inference/narrowing, operators/equality, decimal scale/div0 (232/236), conversions, records, `match`, `Query<T>`, model API, frozen core methods; E-WPX230–236 + new 259–262. Fixes: `EndpointOut` boundary type, nullable `create` fill, `post_meta` E-WPX268, envelope `total`, `bool` not renderable. Approved by owner Dec 2026 |
| 3.4 | Security Semantics | ✅ **Approved (v0.1)** | `04-security-semantics.md` v0.1 — D-104…D-116 + **D-158/D-159/D-160**: check matrix; capabilities (E-WPX210, `strict_capabilities`); CSRF matrix (E-WPX215/266) now **non-dying** (`wp_verify_nonce` → 403); sanitizers (E-WPX263); mass assignment (E-WPX212); escaping contexts + `link()`/`raw()` (E-WPX264/265); **blocks require `permission`**, IDOR boundary stated; codes 263–266. Approved by owner Dec 2026 |
| 3.5 | Compilation Rules | ✅ **Approved (v0.1)** | `05-compilation-rules.md` v0.1 — D-117…D-130 + **D-161…D-168**: layout/gates incl. multisite refusal; **four helpers (`Query` runtime descriptor)**; `?`/transaction (`\Error` rethrow / `\Exception` log); arithmetic/÷0; endpoints + **status mapping** + non-dying CSRF + `get_url_params()`; `Query` SQL + null predicates + `post_meta` E-WPX268; persistence nullability/`save()` hazard/uninstall; templates/blocks incl. block permission; WP action mapping + non-fatal hooks; `unsafe php` verbatim names; identifier mangling. Approved by owner Dec 2026 |
| 3.6 | Compatibility Rules | ✅ **Approved (v0.1)** | `06-compatibility.md` v0.1 — D-131…D-137 + **D-169/D-170**: **matrix PHP 8.3–8.5 × WP ≥ 6.5** (exactly the supported intersection), E-WPX267 **error below technical minimum / warning above tested ceiling**, floor raises are **majors**, WP 7.2 facts, multisite activation refusal, unconditional `Requires Plugins:`; symbol-existence script (65/65) + four citation spot-checks recorded (§10.1). Approved by owner Dec 2026 |

**Dependencies:** Phase 2 complete. This phase must resolve all pending decisions D-01 → D-06.

---

## Phase 4 — Compiler Architecture & Infrastructure 🔨

**Deliverable:** `Compiler Architecture Document` + test harness skeleton

| ID | Milestone | Status | Notes |
|----|-----------|--------|-------|
| 4.1 | Compiler Architecture | ✅ **Complete (reviewed Dec 2026)** | `docs/compiler-architecture/01-compiler-architecture.md` v0.1 — D-138…D-142: **Rust core** (D-02 resolved), pipeline lex→parse→resolve→check→WPIR→PHP→assemble, span-carrying AST mirroring 3.1, deterministic module graph, versioned registry inputs, crate layout |
| 4.2 | Intermediate Representation (WPIR) | ✅ **Complete (reviewed Dec 2026)** | `02-wpir.md` v0.1 — D-143…D-146: WP-semantic nodes (not PHP text), lowering table (`?`/transaction/conversions/chains→QueryPlan/templates/contexts/persistence ops), typed+scaled+spanned metadata, `wpir-dump/v1`, target trait (PHP only v0.1) |
| 4.3 | Compiler Infrastructure | ✅ **Complete (reviewed Dec 2026)** | `03-infrastructure.md` v0.1 — D-147…D-151: diagnostic record + accumulation, bounded parser recovery (no partial output), spans + `wpx-sourcemap/v1` sidecar, deterministic pipeline (lock verify → compile → composer hardening → sorted assembly), content-hash caching, `wpx build/check` + exit codes 0/1/2 |
| 4.4 | Testing Infrastructure | ✅ **Complete (reviewed Dec 2026)** | `04-testing-infrastructure.md` v0.1 — D-152…D-155: layers L0–L4 (unit/conformance/snapshots/WP execution/benchmarks), corpus fixture formats with spec traceability, coverage obligations (every code/example/production), harness skeleton (honest zero-assertion), bench hooks |

**Dependencies:** Phase 3 documents drafted (3.1–3.2 approved; 3.3–3.6 fixes applied, awaiting owner approval — consumed as drafted). Architecture reviewed and ready for Phase 5.

---

## Phase 5 — Core Compiler Implementation ✅

**Deliverable:** Working compiler producing runnable PHP

| ID | Milestone | Status | Notes |
|----|-----------|--------|-------|
| 5.1 | Lexer and Parser | ✅ **Complete** | Rust workspace `compiler/` (`wpx-ast`, `wpx-diagnostics`, `wpx-lexer`, `wpx-parser`): lexer per 3.1 §§3–4 (newline suppression, `unsafe php` PHP-state scanner, literal/escape/identifier diagnostics E-WPX100–119 subset emitted at lex/parse), span-carrying AST mirroring §5, hand-written recursive-descent parser (§5 productions, §6 precedence, LL(2) brace/record disambiguation, token-after-colon model metadata, template attribute scan, bounded recovery). L0/L1 tests: 4 lexer + 45 parser (3.1 §7.1 valid examples, §7.2 failure-matrix codes, precedence) — `cargo test` green. `cargo fmt`/`clippy` components not installed on this Linux host (not run). |
| 5.2 | AST and Semantic Analysis | ✅ **Complete** | New crate `wpx-resolve` (4.1 §7): module graph (DFS import order, include-once, cycles E-WPX240, unresolved E-WPX242, unreachable E-WPX249 warn, named-registrable E-WPX248 warn, bare-vs-named registration, depth-first registration order), per-package symbol tables (dup E-WPX241, cross-package `pub` E-WPX245, library constructs E-WPX250, app plugin E-WPX246, artifact-globals E-WPX251), semantic checker per 3.2 (scopes/shadowing/immutability E-WPX221, params E-WPX222, path params E-WPX223, loop control E-WPX224, definite return E-WPX225, header E-WPX226, model structure E-WPX227/E-WPX217/E-WPX218, paginate E-WPX228, template pairing E-WPX229, module initializers E-WPX237, lock/query chains E-WPX238, validate/sanitize E-WPX239 + structural E-WPX201/E-WPX213/E-WPX214/E-WPX215/E-WPX216/E-WPX219/E-WPX220/E-WPX256/E-WPX257 where syntactic). Parser extended for module-level `const`/`let` bindings (3.2 §4.2/§16.2 + 05 §3.7 vs 3.1 §5.2 production gap — recorded). 53 new L1 tests (§16 valid, §17 rows 1–24 + graph codes); workspace `cargo test` 102 green. Type-dependent checks (full E-WPX213/E-WPX220 typing, E-WPX230–236…) defer to 5.3. |
| 5.3 | Type Checking | ✅ **Complete** | New crate `wpx-check` (4.1 §7) implementing 3.3 (draft, consumed as drafted): closed `Ty` universe (D-90; `T??`→`T?`, no float/any), assignability §4 (int→decimal, email→string, T→T?, decimal scaling, exact records), local inference + expected-type propagation §5 (homogeneous promotion; context-less null/`{}`/`[]`/`failure` ⇒ E-WPX230), nullability + 5-context narrowing with assignment invalidation §6 (E-WPX231), operator/equality/truthiness §7 (E-WPX234/235), decimal scale + constant div-zero E-WPX232 §8 (runtime E-WPX236 is generation's, not checker's), conversion intrinsics with literal parsing E-WPX261 §9, calls/constructors arity E-WPX260 + model-not-constructible §10, records/synthesized types + `create` compatibility + model-default parse route §11 (dup keys E-WPX262), `EndpointOut` §11.6, `match` typing/exhaustiveness E-WPX233 §12, Query/Predicate/field-refs + frozen model API §13 (post_meta surface E-WPX268), frozen core methods/indexing/iteration/template-output (bool excluded) §14, invalid type forms E-WPX259 §16. Pipeline `resolve → check` via `check_project`. 47 new tests (3.3 §17 traces adapted, §18 failure matrix rows incl. 268); workspace `cargo test` 149 green. Security typing (3.4) and whitelist registry (Phase 6) remain deferred as specced. |
| 5.4 | WPIR Implementation | ✅ **Complete** | New crate `wpx-wpir` per 4.2 (D-143…D-146): WP-semantic node families (Program/Module + D-165 registration groups, Declarations, Statements, Expressions, WP operations incl. Endpoint pipeline-as-data + `EndpointOut` boundary, Persistence/Query, Interop), lowering table §4 applied once (`?`→`EarlyExit`, `Transaction` with B.1/D-162 context flag, symbolic `Match`, literal-folded conversions vs `Convert{fallible}`, query chains→`QueryPlan` with Predicate trees incl. IS NULL forms, model calls→`PersistenceOp` with create fill descriptors (B.11 nullable fill), templates→context-annotated items + `TemplateTable`, sanitizer pipelines, block permission/attributes, `unsafe php` opaque), node metadata (checked `Ty` + span on every expr via new `wpx-check` span→type recording, decimal `Known(n)`/`Carried` scale facts), stable `wpir-dump/v1`, target trait + capability validation (`PhpTarget` all-on; unsupported constructs are named errors). 10 new L2 tests (enroll/query/pipeline/conversions/templates/match/scale/groups/targets + dump determinism); workspace `cargo test` 159 green. |
| 5.5 | PHP Code Generation | ✅ **Complete** | New crate `wpx-gen-php` implementing 3.5 (draft consumed as drafted): vendored helpers once per artifact (`Result`/`Decimal` pure-PHP string math/`Util` incl. `same`/`Query` descriptor), per-module PHP (`strict_types`, `// wpx:` comments, no closing tag, slug-normalized namespaces, `__wpx` reserved-word mangling, typed signatures §4 mapping), functions/classes (§5), `?` temp expansion + closure-wrapped transactions with D-162 `\Error`-rethrow/`\Exception`-log-generic-failure split §6, decimal/int arithmetic + div-zero guards + conversion snippets with literal folding §7, endpoint generation (`register_rest_route`, permission callback, `get_url_params` path binding, side-effect-free CSRF verify, params/paginate binding, sanitize→validate pipeline, `EndpointOut` boundary + D-161 status mapping, envelope `total`) §8, `Query` descriptor + SQL fragments/PK tie-breaker/IS NULL §9, per-model persistence (DDL `dbDelta`, prepared CRUD, create fill + validate-first, `save()` stale-overwrite documented, post_meta via WP meta API, no query/lock surface) §10, templates/admin/blocks (per-context `esc_*`, void elements, foreach tables, block permission + attribute guard) §11, hooks/filters non-fatal wrappers + postType passthrough §12, verbatim `unsafe php` + warning comment/native calls §13; bootstrap (header comment, gates, activation/multisite refusal, registration attachment per D-165) + sorted autoload map. Output is an in-memory sorted artifact (`generate` API); on-disk driver/composer assembly is the 4.3/Phase 9 driver crate. 9 new L2 tests incl. `php -l` over every generated file (PHP 8.5 on host) + Decimal runtime checks; workspace `cargo test` 168 green. |
| 5.6 | Error Handling and Diagnostics | ✅ **Complete** | 4.3 infrastructure implemented: diagnostic record extended (`warning()` constructor; severity/phase naming), deterministic ordering `(file registration order, byte offset, code)` + `has_errors`/`exit_code` (0/1 contract), text rendering (`error[E-WPX…]: msg` + `-->` location + source excerpt with caret span + `:::` related spans + `= hint:`; columns count Unicode code points), JSON rendering (record verbatim: severity/code/message/spans{file,file_id,line,col,start,end}/hint/phase with escaping), parser recovery cap finalized (50 parser diagnostics per file + one `too many errors; file abandoned` diagnostic; lexer never fails hard), and a minimal library-first `wpx-driver` pipeline (`compile`: resolve→check→WPIR→PHP gen→target validation, sorted diagnostics, exit codes; CLI binary remains Phase 9 per 4.3 §7). 12 new tests (7 render/sort/exit, 1 parser cap, 4 driver incl. rendered-error integration); workspace `cargo test` 180 green. |
| 5.7 | Compiler Testing | ✅ **Complete** | Corpus harness + coverage audit per 4.4: `compiler/tests/corpus/` with 88 L1 conformance cases (valid traces from 3.1 §7.1/3.2 §§16–17/3.3 §§17–18 + failure matrices with per-case `expect-diagnostics.json` code+severity expectations) and 3 L2 snapshot cases (blessed `expect-wpir.txt` + `expect-php/` goldens, `WPX_BLESS=1` regeneration, double-run determinism), driven by `wpx-driver/tests/corpus.rs`; coverage audit mechanically asserts every allocated code E-WPX100–268 (113 retired asserted never emitted in compiler sources) has ≥1 severity-appropriate fixture across corpus + unit suites, with documented deferrals only (243/244 manifest+lock build inputs, 247 runtime activation gate, 252 native-requires build check, 254 Phase 6 registry generation; 236 runtime-only covered by generated `WPX236` throw + Decimal runtime test; 210 strict-error form needs manifest). Security codes completed this milestone: E-WPX210 (unknown capability warning vs embedded core list), E-WPX211 (unverified native call warning), E-WPX212 (direct `input()`→`create`), E-WPX253/E-WPX255 (unsafe return crossing/unqualified class heuristics), E-WPX258 (library registration scan), E-WPX263–266 (sanitizer whitelist, `raw()` warning, script/style/on* contexts, CSRF/admin/duplicate declaration rules + admin E-WPX201), E-WPX267 (header requires vs 3.6 matrix in driver, error below floor / warning above ceiling). `tools/verify-symbols.php` ports the PS1 existence check (PHP-side 25/25 green on PHP 8.5; WordPress side runs with `--wp-root`, recorded 65/65 PS1 evidence stands). Workspace `cargo test` 184 green. **Phase 5 complete.** |

**Dependencies:** Phase 4 complete.

---

## Phase 6 — WordPress Integration ⬜

**Deliverable:** Example plugin built entirely in WPX

| ID | Milestone | Status | Notes |
|----|-----------|--------|-------|
| 6.1 | WordPress Project Structure | ⬜ Not started | |
| 6.2 | Hooks and Filters | ⬜ Not started | |
| 6.3 | Custom Post Types and Taxonomies | ⬜ Not started | |
| 6.4 | Models and Database Abstractions | ⬜ Not started | |
| 6.5 | REST API Generation | ⬜ Not started | |
| 6.6 | Admin Pages | ⬜ Not started | |
| 6.7 | Plugin Packaging and Installation | ⬜ Not started | |

**Dependencies:** Phase 5 complete.

---

## Phase 7 — Security & Performance Engineering ⬜

**Deliverable:** Benchmark report + security analysis engine

| ID | Milestone | Status | Notes |
|----|-----------|--------|-------|
| 7.1 | Validation and Type Safety | ⬜ Not started | |
| 7.2 | Context-Aware Output Escaping | ⬜ Not started | |
| 7.3 | Authorization and CSRF Protection | ⬜ Not started | |
| 7.4 | Safe Database Operations | ⬜ Not started | |
| 7.5 | Static Security Analysis | ⬜ Not started | |
| 7.6 | Query and Performance Analysis | ⬜ Not started | |
| 7.7 | Caching and Optimization | ⬜ Not started | |
| 7.8 | Security and Performance Benchmarking | ⬜ Not started | Must benchmark vs. well-written native PHP/JS |

**Dependencies:** Phase 5–6 complete (security engine needs generated code to analyze).

---

## Phase 8 — Frontend & Advanced Development ⬜

**Deliverable:** Full-stack WPX application (backend + frontend)

| ID | Milestone | Status | Notes |
|----|-----------|--------|-------|
| 8.1 | JavaScript/TypeScript Generation | ⬜ Not started | Depends on D-03 (first release targets) |
| 8.2 | React Integration | ⬜ Not started | |
| 8.3 | Gutenberg Block Development | ⬜ Not started | |
| 8.4 | Frontend Component System | ⬜ Not started | |
| 8.5 | CSS and Asset Pipeline | ⬜ Not started | |
| 8.6 | Full-Stack Type Integration | ⬜ Not started | |

**Dependencies:** Phase 5 complete.

---

## Phase 9 — Developer Experience & Tooling ⬜

**Deliverable:** CLI + VS Code extension + docs site

| ID | Milestone | Status | Notes |
|----|-----------|--------|-------|
| 9.1 | WPX CLI | ⬜ Not started | |
| 9.2 | Project Scaffolding | ⬜ Not started | |
| 9.3 | VS Code Extension | ⬜ Not started | |
| 9.4 | Autocomplete and Diagnostics | ⬜ Not started | |
| 9.5 | Debugging and Source Mapping | ⬜ Not started | |
| 9.6 | Testing and Build Tools | ⬜ Not started | |
| 9.7 | Documentation | ⬜ Not started | |

**Dependencies:** Phase 5–6 complete.

---

## Phase 10 — Validation, Release & Ecosystem ⬜

**Deliverable:** WPX v1.0 stable release

| ID | Milestone | Status | Notes |
|----|-----------|--------|-------|
| 10.1 | Real-World Projects | ⬜ Not started | |
| 10.2 | Compatibility Testing | ⬜ Not started | |
| 10.3 | Security Auditing | ⬜ Not started | |
| 10.4 | Performance Benchmarking | ⬜ Not started | |
| 10.5 | Developer Feedback | ⬜ Not started | |
| 10.6 | Stable Release | ⬜ Not started | |
| 10.7 | Package Ecosystem and Community | ⬜ Not started | |

**Dependencies:** Phases 7–9 complete.

---

## Pending Decisions Log

These must be resolved before or during the listed phase.

| ID | Decision | Options | Target Phase | Status |
|----|----------|---------|--------------|--------|
| D-01 | Exact syntax | PHP-like, custom, or hybrid | Phase 2 (2.1) | ✅ **DECIDED: Style C — Natural** (D-2, Dec 2026); remaining syntax choices D-3…D-13 |
| D-02 | Compiler implementation language | Rust, TypeScript, or other | Phase 1 (1.4) | ✅ **DECIDED (draft)**: Rust compiler core, single binary (4.1 D-138); TS reserved for Phase 9 editor client |
| D-03 | First release target | PHP only, or PHP + TypeScript | Phase 1 (1.3) | ✅ **DECIDED: PHP only** for v0.1 (2.2 D-12, Dec 2026); TS/JS in Phase 8 |
| D-04 | Min. WordPress & PHP versions | TBD | Phase 3 (3.6) | ✅ **DECIDED (draft)**: **PHP 8.3–8.5 × WP ≥ 6.5** pair rule (3.6 D-131/D-169; facts re-checked Dec 2026 incl. WP 7.2); floor raises are spec majors, PHP 8.3 exits ~Mar 2028 |
| D-05 | Type system & module architecture | TBD | Phase 2 (2.3–2.4) | ✅ **Type system approved** (2.3 v0.3 post-approval, D-14…D-33); ✅ **module system approved** (2.4 v0.3 post-approval, D-34…D-48) |
| D-06 | Third-party libs & native boundaries | TBD | Phase 2 (2.5) | ✅ **DECIDED** (`06-native-interop.md` v0.2, D-49…D-61) — approved Dec 2026 |

---

## Recent Updates

| Date | Update |
|------|--------|
| Dec 2026 | Requirements document created (`PROJECT_REQUIREMENTS.md`) |
| Dec 2026 | Master roadmap created (`ROADMAP.md`) |
| Dec 2026 | Progress tracker initialized — Phase 1 in progress |
| Dec 2026 | Product Blueprint v0.1 drafted (`BLUEPRINT.md`) — awaiting approval |
| Dec 2026 | Recommendations made for D-01 (hybrid syntax), D-02 (Rust), D-03 (PHP-only v0.1) |
| Dec 2026 | GitHub connected (poudelaman4) — repo created and pushed: github.com/poudelaman4/WPX |
| Dec 2026 | Phase 2 started — Language Philosophy draft (2.1) in `docs/language-design/01-language-philosophy.md` |
| Dec 2026 | External review of 2.1 received — philosophy revised to v0.2 (DX-first, traits, suspended keyword decisions) |
| Dec 2026 | Syntax Exploration created (02) — 3 styles × 6 scenarios; recommendation: base style C (Natural) |
| Dec 2026 | Syntax Exploration revised to v0.2 — fairness rewrite (Style A), 11 scenarios, 4 axes, weighted scoring defined before scoring (C=89/B=83/A=65), security fixes, technical correctness notes; base style deliberately unselected pending 01 approval + owner decisions D-1…D-12 |
| Dec 2026 | Syntax Exploration revised to v0.3 per second review — fundamentals fixed (raw-PHP unsafe, atomic txn, decimal fallback, per-context CSRF, capability rule, explicit field refs), Axis A/D scored separately (C=86/B=83/A=65), all §9 boxes re-checked; D-13 added |
| Dec 2026 | **D-2 DECIDED: Style C (Natural)** selected as provisional base syntax — D-01 resolved; 2.2 ready to start pending D-1 (01 approval) |
| Dec 2026 | **D-1 APPROVED** — 01 revised to v0.3 resolving six review points (constraints vs ranked, hidden-magic definition, security-corrected example, terminology fix, S-5, milestone gaps); Style C renamed "Natural"; 02 synced to v0.4 with per-scenario scoring (§6.4); **milestone 2.2 unblocked** |
| Dec 2026 | **2.2 Syntax Design v0.1 drafted** (`03-syntax-design.md`) — D-3…D-13 decided (incl. original D-03 = PHP only), expensive semantics locked, capstone example + constraint audit; awaiting review |
| Dec 2026 | **2.2 → v0.2** — all 18 review items resolved: locked find/persistence/unused-Result semantics (E-WPX213), defined `Result`/`?`/decimal-operator PHP compilation, added PHP built-in symbol tier, restored `postType` (capstone table-only), added lifecycle section (schema migration deferred → Phase 6.4), removed hidden magic, fixed all real errors, expanded deferrals, **verified every citation against 01 v0.3 / 02 v0.4 (3 corrected)**; awaiting reviewer check of items 1–6 → then 2.3 Type System |
| Dec 2026 | **2.2 → v0.3** — second review round fixed: double-`Result` POST, `?` on `T?` (E-WPX220), named args, **transaction early-return bug** (closure + explicit exit), `?` contexts + endpoint return rule, nested txn (E-WPX219), per-plugin helper namespaces, decimal scale/rounding/equality, `post_type:` link (E-WPX217/218), uninstall.php + update note + multisite deferral, endpoint built-ins, paginate ownership, sanitize→validate, model/endpoint validate composition, balance default (E-WPX216 compile-time), honest laws, criterion ⑤; **3 citations spot-checked ✅** (02 Sc.6 sketch flaw flagged for next 02 revision) |
| Dec 2026 | **2.2 APPROVED (v0.3)** — owner signed off after two review rounds; `03-syntax-design.md` becomes the governing doc for downstream milestones |
| Dec 2026 | **2.3 Type System started** — `04-type-system.md` v0.1 drafted: D-14…D-29 (static typing, no float, no truthiness, same-type equality, nullability narrowing, coercion/numeric rules, constructors/visibility, no inheritance + interfaces, class-vs-model, match exhaustiveness, frozen core methods); 6 hand type-checks of 03's approved examples (1 defect → D-28 amended; 03 unchanged); awaiting review |
| Dec 2026 | **2.3 → v0.2** — second review round fixed: fallible conversions → `T?`, failure categories + E-WPX232/236, `any` deleted → records (D-31) with typed validate/create, decimal scale/widening/D-15 reconciliation, equality honors email+nullable (E-WPX235), match constructor patterns defined, whitelist adapters+status (D-33), list/map value semantics + C2 correction, plugin-private visibility (02 §4.9), `Query<T>`/`Predicate<T>`/select-row-records + envelope (D-32), `??` (D-30), narrowing extensions, interfaces deferred with inheritance (D-25), codes split, 12 hand traces; **verifications run directly** (bare-ident grep = no matches; 03 lines 284/416/418/601, 02 lines 623/1073 read); **`Student.refresh` gap in 03 flagged** |
| Dec 2026 | **2.3 APPROVED (v0.2)** — owner signed off; `04-type-system.md` becomes governing for records/Query/visibility consumed by 2.4 |
| Dec 2026 | **2.4 Module & Package System started** — `05-packages-modules.md` v0.1 drafted: D-34…D-46 (one artifact per project, wpx.toml, both import forms reconciled, visibility, three dependency kinds, flat resolution + lockfile, PHP namespaces + per-artifact helpers, deterministic build, E-WPX240–247); walkthroughs of 02 §4.9 + two-package example; awaiting review |
| Dec 2026 | **2.4 → v0.2** — second review round fixed: **app/library kinds** (libraries: no plugin/header; only types/functions/models `storage: table`; endpoints/hooks/filters/postTypes/blocks/admin forbidden = E-WPX250; root app owns library table lifecycle, D-48) · **WPX deps pinned by `{path}` / `{git, tag}`** (semver/registry deferred together, D-40) · **canonical imports** — local `"path.wpx"` / package ID / `as` alias; named **never registers** (E-WPX248 warn), unreachable file **E-WPX249** warn; import order = registration order · **per-package namespaces** + **artifact-global collision E-WPX251** · **Composer namespace rewriting + `--no-scripts` + recorded audit**, `wpx.lock` records `composer.lock` hash · **runtime gates: activation + `plugins_loaded` skip/notice + WP 6.5 `Requires Plugins:`**, slug or `dir/file.php` · **E-WPX245 enforced now** · allowlists root-only, dependency `unsafe php` reported · constant-only module init (D-47) + Student/Enrollment guidance · `wp.toml`→`wpx.toml`, zip→artifact dir, one namespace rule, formal slug normalization, `Util::same` located · **02/03 doc edits listed (Appendix A)**; awaiting re-review |
| Dec 2026 | **2.4 APPROVED (v0.2)** — owner signed off; `05-packages-modules.md` becomes governing for package layout/Composer consumed by 2.5 |
| Dec 2026 | **2.5 → v0.2** — review round 1 fixed: **generated registry** (`wordpress-stubs`/reflection; all `unverified`; `verified` needs recorded audit; every doc entry re-checked) · **`wp_delete_term` withdrawn** (real core: 3 params, `0` = default term, `bool\|int\|WP_Error`) · **`get_option` → `string?`** (`mixed` + filters; 03 example `?? ""`) · **guards non-fatal** (nullable-only, mismatch → `null`) · **primitives-only** registry + datetime = UTC `Y-m-d H:i:s` (no implicit local conversion) · **`declare(strict_types=1)`** decided · `unsafe php` `return` in `transaction`/`template` = E-WPX256, output = E-WPX257, body lexing deferred to Phase 3.1 · **token-based** rewriting limits + `WPX\*` exemption · **typed allowlists** (generated signature; untypable → E-WPX254) · **library protection construct-level** + E-WPX258 heuristic · ASCII adapters · one versioning scheme · section-ID citations; docs 02→v0.6, 03→v0.3.3, 04→v0.3, 05→v0.3; awaiting review |
| Dec 2026 | **2.5 APPROVED (v0.2)** — owner signed off ("ok done"); `06-native-interop.md` becomes governing for native boundaries; **Phase 2 complete** |
| Dec 2026 | **Phase 3 started — 3.1 Formal Grammar** — `docs/language-spec/01-formal-grammar.md` v0.1 + spec index. **D-62** NEWLINE token + deterministic continuation suppression (no semicolons, one statement/line); **D-63** `//` comments only; **D-64** no string interpolation in v0.1 (resolves 03/04 deferral); **D-65** `unsafe php` captured as one RAW token by a PHP-state lexer (strings/comments/heredoc/nowdoc/`#[`; tags forbidden); **D-66** LL(2) brace disambiguation (record vs block, `{}` by position); **D-67** syntax codes **E-WPX100–119** (120–199 reserved); **D-68** ASCII identifiers, hard vs contextual keywords; **D-69** signed integers only, no float literals; **D-70** fixed template grammar (`table of`/`columns`/elements/`raw`/`link`); **D-71** metadata `,`-or-newline separators. Full EBNF for all 03 §3–§4 + 05 §3.2 constructs, precedence table, 11 valid + 22 invalid examples, `unsafe php` adversarial trace, traceability, Appendix A (05 compact sketches flagged; validation spelling → 3.2). Awaiting review |
| Dec 2026 | **3.1 Formal Grammar v0.2 APPROVED** — owner signed off ("ok next"); `01-formal-grammar.md` is the normative syntax; D-62…D-75 locked (E-WPX100–119) |
| Dec 2026 | **3.2 Language Semantics v0.1 drafted** (`docs/language-spec/02-semantics.md`) — D-76…D-89: execution model, declarations vs runtime, evaluation order, scopes, construct/`Result`/`transaction` meanings, models/queries, endpoint pipeline + path params (immutable `string`, explicit `int(id)`) + `params` binding, hooks/filters, templates, `unsafe php`, canonical space-joined `validate`; new codes E-WPX221–229, 237–239. Awaiting review |
| Dec 2026 | **3.2 APPROVED (v0.1)** — owner signed off ("ok next"); `02-semantics.md` is the normative semantics; D-76…D-89 locked |
| Dec 2026 | **3.3 Type Rules v0.1 drafted** (`docs/language-spec/03-type-rules.md`) — D-90…D-103: assignability (int→decimal, email→string, T→T?), inference, narrowing, equality/no-truthiness, decimal scale + div-by-zero, conversions, records/`match`/queries, core methods, boundary typing; formalizes E-WPX230–236, adds 259–262. Awaiting review |
| Dec 2026 | **3.4 Security Semantics v0.1 drafted** (`04-security-semantics.md`) — D-104…D-116: check matrix, capabilities/CSRF/sanitizers/mass-assignment, escaping contexts; new codes E-WPX263–266. Awaiting review |
| Dec 2026 | **3.5 Compilation Rules v0.1 drafted** (`05-compilation-rules.md`) — D-117…D-130: layout/gates, inline lowering, helpers, endpoint/serialization/SQL/persistence/template generation. Awaiting review |
| Dec 2026 | **3.6 Compatibility Rules v0.1 drafted** (`06-compatibility.md`) — D-131…D-137 resolves D-04 (PHP 8.2–8.5 × WP ≥ 6.4 pair rule; facts checked Dec 2026); E-WPX267. **Phase 3 documents complete as drafts (3.3–3.6 in review per owner; spec v0.1 on approval)** |
| Dec 2026 | **Phase 4 started — 4.1 Compiler Architecture v0.1 drafted** (`docs/compiler-architecture/01-…`) — D-138…D-142: Rust core resolves D-02; pipeline/AST/module-graph/registry design. Awaiting review |
| Dec 2026 | **4.2 WPIR v0.1 drafted** — D-143…D-146: WP-semantic IR, lowering table, typed metadata, dump format, target trait. Awaiting review |
| Dec 2026 | **4.3 Compiler Infrastructure v0.1 drafted** — D-147…D-151: diagnostics/recovery, spans/source maps, deterministic build + caching, CLI contract. Awaiting review |
| Dec 2026 | **4.4 Testing Infrastructure v0.1 drafted** — D-152…D-155: layers L0–L4, corpus fixtures, coverage obligations, harness skeleton. **Phase 4 documents complete as drafts (all in review; no code yet)** |
| Dec 9 2026 | **Phase 3 review fixes applied (owner: "I wouldn't approve any of them yet")** — 3.1 → **v0.3** (block `permission` production, D-158). 3.2 → **Appendix B errata** (transaction `\Error`/`\Exception` split, envelope `total`, status map, non-fatal hooks, WP action mapping, `get_url_params`, block permission, bool output, Query descriptor). 3.3 → D-156/D-157 (`EndpointOut`, nullable `create`, `post_meta` E-WPX268, `total`, no `bool` output). 3.4 → D-158/D-159/D-160 (block permission, IDOR boundary, non-dying CSRF). 3.5 → D-161…D-168 (`Query` helper + SQL, status map, transaction split, nullability/IS NULL, `save()` hazard/uninstall, WP actions, non-fatal hooks, identifier mangling, `unsafe php` verbatim names). 3.6 → D-169/D-170 (**matrix 8.3–8.5 × WP ≥ 6.5**, E-WPX267 error/warning split, floor raises majors, WP 7.2 facts, multisite refusal, always-on `Requires Plugins:`). **Verification:** `tools/verify-symbols.ps1` → 65/65 on PHP 8.3.37 + WP 7.2; four 3.1/3.2 citations spot-checked (4/4: 3 into 3.2, 1 into 3.1). 3.3–3.6 remain **in review, awaiting owner approval** |
| Dec 9 2026 | **Phase 4 review completed (owner-authorized)** — 4.1–4.4 audited against Phase 3 (3.1 v0.3, 3.2 Appendix B, 3.3–3.6 fixes D-156…D-170): **35 findings fixed** (4.1:9, 4.2:7, 4.3:10, 4.4:9 — incl. `BlockDecl.permission` D-158, full `EndpointDecl` shape, D-162 transaction split, D-165 registration grouping, E-WPX267 severity split, build-summary determinism exception, severity-aware coverage incl. E-WPX236/267/268, Appendix B fixtures, pair-restricted test matrix). Statuses → ✅ Reviewed complete; **Phase 5 starting** (5.1 Lexer and Parser next; Rust toolchain not yet installed in the Windows session — verified `cargo`/`rustc` absent) |
| Dec 9 2026 | **Phase 5.1 Lexer and Parser implemented (Linux continuation)** — Rust toolchain installed on host (`cargo`/`rustc` 1.100.0, Fedora); workspace `compiler/` scaffolded per 4.1 §7: `wpx-ast` (span-carrying AST mirroring 3.1 §5), `wpx-diagnostics` (4.3 record), `wpx-lexer` (3.1 §§3–4: hard/contextual keywords, literals/escapes, newline suppression §3.7, `unsafe php` PHP-state scanner §4 incl. heredoc/backtick/interpolation/`?>` rules, E-WPX101–112/117–119 lex diagnostics), `wpx-parser` (recursive descent: files/plugin/header/imports, fn/class/model/postType/endpoint/hook/filter/admin_page/block (incl. v0.3 block `permission`), statements, expressions §6 precedence + `?`/`??`/`match`/records/blocks, types incl. `decimal(p,s)`/`T??`, fixed template grammar §5.9, assignment parse-then-check, model metadata token-after-colon, bounded recovery, E-WPX100/108/109/114/115/116 parse diagnostics). Tests: 4 lexer (suppression, keywords, `>>`) + 45 parser conformance (3.1 §7.1 valid examples 7.1.1–7.1.15, §7.2 failure matrix) — `cargo test` green (49 passed). Not run: `cargo fmt`/`clippy` (components not installed on host). Next: 5.2. |
| Dec 9 2026 | **Phase 5.1 committed (`0b4e409`, not pushed); Phase 5.2 AST and Semantic Analysis implemented** — new crate `wpx-resolve`: module graph DFS (import order, include-once, E-WPX240 cycles, E-WPX242 unresolved/bare-package, E-WPX249 unreachable warn, E-WPX248 named-registrable warn, bare-edge registration + depth-first order), package symbol tables (E-WPX241 dup/ambiguous, E-WPX245 cross-package `pub`, E-WPX250 library constructs incl. post_meta storage, E-WPX246 app plugin, E-WPX251 artifact-globals), semantic checker per 3.2 + Appendix B (scopes/bindings E-WPX221, params E-WPX222, path params E-WPX223, loop control E-WPX224, definite return E-WPX225, header E-WPX226, model structure E-WPX227/E-WPX217/E-WPX218, paginate E-WPX228, template pairing E-WPX229, module initializers E-WPX237, lock/query-chain E-WPX238, validate/sanitize E-WPX239; structural E-WPX201/E-WPX213/E-WPX214/E-WPX215/E-WPX216/E-WPX219/E-WPX220/E-WPX256/E-WPX257 where syntactic). Parser/AST extended for module-level `const`/`let` bindings (3.2 §4.2/§16.2 + 05 §3.7 require them; 3.1 §5.2 productions omit them — recorded tension, resolved in favor of 3.2/05). 53 new tests (3.2 §16 valid, §17 rows 1–24, graph/package codes); workspace `cargo test` 102 green. Type-dependent rules defer to 5.3. Next: 5.3. |
| Dec 9 2026 | **Phase 5.2 committed (`e260345`, not pushed); Phase 5.3 Type Checking implemented** — new crate `wpx-check` implementing 3.3 (draft consumed as drafted): closed `Ty` universe + internal types (Predicate/field-ref/direction/null/records), assignability §4, inference/expected-type propagation + homogeneous promotion §5, nullability + 5-context narrowing §6 (E-WPX231), operator/equality/truthiness §7 (E-WPX234/235), decimal scale typing + constant div-zero E-WPX232 §8, conversion intrinsics with compile-time literal parsing E-WPX261 §9, positional calls/constructors arity E-WPX260 + model-not-constructible §10, records/synthesized types (`validated`, select rows, envelope fields, block attributes, failure payload) + `create` compatibility + model-default parse route §11 (dup keys E-WPX262), `EndpointOut` boundary §11.6, `match` typing + exhaustiveness E-WPX233 §12, Query/Predicate/field-reference typing + frozen model API (§13; post_meta surface E-WPX268), frozen core methods/indexing/iteration/template-output (bool unrenderable) §14, invalid type forms E-WPX259 §16. Pipeline `resolve → check` (`check_project`). 47 new tests (3.3 §17 traces adapted, §18 matrix); workspace `cargo test` 149 green. `cargo fmt`/`clippy` still not installed on host. Next: 5.4 WPIR. |
| Dec 9 2026 | **Phase 5.3 committed (`ad2d246`, not pushed); Phase 5.4 WPIR Implementation implemented** — `wpx-check` extended with span→type recording + `check_project_typed`/`ast_to_ty`; new crate `wpx-wpir` per 4.2: WP-semantic families (Module + D-165 registration groups `rest_api_init`/`init`@9/`admin_menu`@9/load, Declarations, typed Statements incl. `Transaction{result_context}` per D-162, Expressions with `ty`+span+decimal scale facts `Known(n)`/`Carried`, WP operations incl. endpoint pipeline-as-data with `EndpointOut` boundary, `PersistenceOp` + create fill descriptors (B.11), `QueryPlan` + Predicate trees incl. `IsNull`, `NativeCall`/`Convert`), lowering table §4 applied once (`?`→`EarlyExit`, symbolic `Match`, literal-folded conversions, query chains→plans, templates→context-annotated items (text/attr/url/raw/link) + `TemplateTable`, sanitizer pipelines, block permission/attributes), immutable nodes + stable `wpir-dump/v1`, target trait + capability validation (`PhpTarget` all-on v0.1; unsupported ⇒ named errors). 10 new L2 tests (enroll/query/pipeline/conversions/templates/match/scale/groups/targets/determinism); workspace `cargo test` 159 green. Next: 5.5 PHP generation (3.5 shapes). |
| Dec 9 2026 | **Phase 5.4 committed (`695ac22`, not pushed); Phase 5.5 PHP Code Generation implemented** — `WFn` params now carry defaults (WPIR tweak for PHP signatures); new crate `wpx-gen-php` implementing 3.5: vendored `Result`/`Decimal` (pure-PHP string arithmetic, runtime-verified)/`Util`/`Query` helpers once per artifact, per-module PHP (strict_types, `// wpx:` comments, slug namespaces, `__wpx` mangling, §4 type mapping), functions/classes (§5), `?` temps + closure transactions with D-162 split (§6), decimal/int arithmetic with known/carried scale + div-zero guards + conversion snippets (§7, literal folding), endpoints (routes, permission callbacks, `get_url_params`, CSRF verify, params/paginate/sanitize/validate pipeline, `EndpointOut` boundary + D-161 status map, envelope `total`) (§8), query descriptor SQL (PK tie-breaker, IS NULL, bound params) (§9), per-model persistence (DDL, prepared CRUD, create fill + validate-first, save stale-overwrite documented, post_meta via meta API) (§10), templates/admin/blocks (esc contexts, void elements, foreach tables, block permission + attribute guard) (§11), non-fatal hook/filter wrappers (§12), verbatim `unsafe php` (§13); bootstrap (header, gates, activation/multisite, D-165 registration attachment) + sorted autoload. In-memory sorted artifact via `generate()`; on-disk driver/composer is the 4.3/Phase 9 driver. 9 new tests incl. `php -l` (PHP 8.5) over all generated files + Decimal runtime checks; workspace `cargo test` 168 green. Next: 5.6 diagnostics polish (4.3 rendering/JSON/recovery caps), then 5.7; Phase 5 completes after 5.6–5.7. |
| Dec 9 2026 | **Phase 5.5 committed (`9051128`, not pushed); Phase 5.6 Error Handling and Diagnostics implemented** — 4.3 infrastructure: `wpx-diagnostics` gains `warning()` constructor, deterministic ordering `(file registration order, byte offset, code)`, `has_errors`/`exit_code` (0 success / 1 errors contract), text rendering (`error[E-WPX…]: msg` + `-->` location + excerpt with caret span sized by code points + `:::` related spans + `= hint:`) and JSON rendering (record verbatim with file/line/col/start/end, escaping, phase names); parser recovery cap finalized (50 parser diagnostics per file + one final `too many errors; file abandoned` diagnostic, counted on parser-emitted diagnostics only; lexer already never fails hard); new minimal library-first `wpx-driver` crate (`compile`: resolve→check→WPIR→PHP gen→target validation with sorted diagnostics and exit codes; CLI binary stays Phase 9 per 4.3 §7). 12 new tests (7 render/sort/exit incl. Unicode columns, 1 parser cap, 4 driver incl. rendered-error integration); workspace `cargo test` 180 green. Next: 5.7 Compiler Testing (L1 corpus expansion + coverage audit per 4.4 §4) to close Phase 5. |
| Dec 9 2026 | **Phase 5.6 committed (`88506c0`, not pushed); Phase 5.7 Compiler Testing implemented — Phase 5 complete** — security-code completion for full registry coverage (E-WPX210 unknown-capability warning vs embedded core list, E-WPX211 unverified-native warning, E-WPX212 direct `input()`→`create`, E-WPX253 unsafe-return-crossing + E-WPX255 unqualified-class heuristics, E-WPX258 library registration scan, E-WPX263 sanitizer whitelist, E-WPX264 `raw()` warning, E-WPX265 script/style/on* contexts, E-WPX266 CSRF/admin/duplicate declaration rules incl. admin E-WPX201, E-WPX267 header-requires matrix check in driver) plus corpus harness per 4.4 §§3–5: 88 L1 conformance cases with per-case `expect-diagnostics.json` (code+severity) and 3 L2 snapshot cases (blessed WPIR/PHP goldens, `WPX_BLESS=1`, double-run determinism), coverage audit asserting every allocated code E-WPX100–268 has a severity-appropriate fixture (113 asserted never emitted; documented deferrals only: 243/244/247/252 build-manifest inputs, 254 Phase 6 registry; 236 covered by generated-throw + Decimal runtime test), and `tools/verify-symbols.php` porting the PS1 existence check (PHP-side 25/25 on PHP 8.5; WP side via `--wp-root`, recorded 65/65 stands). Workspace `cargo test` 184 green. **Phase 5 complete (5.1–5.7).** Next: Phase 6 (WordPress integration: project structure, hooks/filters generation already partially in place, plugin packaging + driver CLI per 4.3). |
| Dec 9 2026 | **Adversarial hardening round (post-5.7, uncommitted)** — deterministic fuzzing (1,500 mutated programs through the full pipeline + 3,000 token soups through the parser: zero panics/hangs), depth stress (200 parens / 200 nested calls / 120-deep templates survive; 2,000-term binary chain crashed the pipeline with SIGABRT → parser depth guards added: primary nesting 128, per-statement binary-chain combines 200, block/template nesting 128, clean E-WPX100 instead of crash), targeted edges (unicode escape boundaries incl. surrogate/too-large E-WPX106, numeric forms 0x/1e3/1_000/2x, BOM/CRLF, heredoc/nowdoc/interpolation/attribute lexer cases, narrowing invalidation, required-after-optional E-WPX260, reserved-word mangling, CSRF-form generation). **Bugs found & fixed:** (1) deep-chain stack overflow in checker/lower/gen recursion; (2) endpoint transaction rollback results returned raw `Result` objects (`200 {}`) instead of boundary `WP_Error` — generator now converts rollback-result/rollback-value at endpoint boundaries; (3) block render callback signature mismatch (WP passes `($attributes, $content, $block)`) + record field access emitting `->` instead of `[...]` (member-base types now recorded by checker, gen falls back to scope types); (4) bootstrap helper name collisions between two active WPX plugins (`Cannot redeclare __wpx_requirements_met`) — helpers + binding globals now namespaced per plugin slug; (5) `-9223372036854775808` (i64::MIN) falsely rejected (magnitude parsed as positive i64 first); (6) named-import trailing comma silently accepted (now E-WPX100 per grammar). **Live verification on the owner's Local `wpx-tests` site** (real MySQL via Local's bundled server; earlier SQLite/manual-MySQL smokes deleted per owner request): visual demo (admin Students page + Student Card block rendering `Aman Visual`) and an adversarial enroll plugin coexisting active — missing/malformed params 400, nonexistent student 404, capability gate 401, unknown route 404, insufficient balance 400 with rollback intact (enrollments unchanged, balance preserved), valid enroll commits (100→70), junk fields ignored. Workspace `cargo test` 226 green. |
| Dec 9 2026 | **Phase 3 approved by owner (3.3–3.6 sign-off)** — owner approved 3.3 Type Rules, 3.4 Security Semantics, 3.5 Compilation Rules, and 3.6 Compatibility Rules as drafted (with D-156…D-170 review fixes); **WPX Language Specification v0.1 reached** (3.1 v0.3 + 3.2 v0.1/App.B previously approved). Spec headers/acceptance rows, spec index, README, and this tracker updated; milestone count 22/50. No implementation changes: Phases 4–5 already consumed and implemented these documents as drafted. Phase 1 blueprint approval remains the only outstanding owner sign-off. |
