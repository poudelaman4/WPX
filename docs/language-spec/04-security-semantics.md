# WPX Language Specification — 3.4 Security Semantics

**Version:** 0.1 (Draft for Review)
**Phase:** 3 — Language Specification
**Status:** 🔨 Draft — awaiting review (Phase 3 drafts completed for later owner review; not approved)
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved — S-1…S-5) · `02-syntax-exploration.md` v0.6 (evidence — §4.3 CSRF/mass-assignment, §4.4 capabilities, Scenario 11 escaping) · `03-syntax-design.md` v0.3.3 (approved — D-11/D-13 security defaults, endpoint/admin/block constructs) · `04-type-system.md` v0.3 (approved) · `05-packages-modules.md` v0.3 (approved — manifest, allowlists, gates) · `06-native-interop.md` v0.2 (approved — adapters, guards, `unsafe php` diagnostics) · **`01-formal-grammar.md` v0.3 (approved — block permission)** · **`02-semantics.md` v0.1 (approved — pipeline §10.2, scopes; Appendix B errata)** · `03-type-rules.md` v0.1 (draft in review — boundary typing §15)

> **What this document is:** the **normative security semantics** of WPX v0.1 — which checks run at compile time and which at runtime, capability resolution and deny-by-default, the CSRF context matrix, the sanitizer whitelist and `validate` evaluation, mass-assignment protection, output-escaping contexts (text/attribute/URL, `link()`, `raw()`, the `escape.*` wrappers), admin/block/hook security surfaces, block-attribute guards, query/write injection rules, and the `unsafe php`/library reporting rules. It resolves the items 3.2/3.3 deferred here.
>
> **What it is not:** construct meanings and pipeline order (**3.2**), type checking (**3.3**), WP-function-level generation mechanics (**3.5**), supported versions (**3.6**). Where a rule belongs to another milestone, this document cites it instead of deciding it twice.

> **v0.1 draft note (decisions taken here, D-104…D-116; Phase 3 review fixes D-158–D-160):**
> 1. **Five operations stay separate** (S-2): authorization ≠ CSRF ≠ sanitization ≠ validation ≠ escaping; §3 tabulates which milestone owns each check and when it runs (D-104).
> 2. **Capabilities resolve against the versioned core list**; unknown ⇒ E-WPX210 *warning*, escalated to an error by `strict_capabilities = true` in the root manifest's `[build]` table (D-105).
> 3. **CSRF is per-context** (`core`/`form`/`ajax`/`custom` + `action`); invalid combinations and duplicate security declarations are E-WPX266; missing declaration on a mutating method is E-WPX215 (D-106).
> 4. **The sanitizer whitelist is five stages** — `trim`, `strip_tags`, `lower`, `upper`, `text` — each `string → string`; an unknown stage is E-WPX263 (D-107).
> 5. **Mass assignment is structural:** only `validated()` keys can reach a model write from a request; `input()` flowing *directly* into a model call is E-WPX212 at compile time (indirect flows are a documented v0.1 limitation) (D-108).
> 6. **Escaping is by output context** — HTML text, HTML attribute, URL — with `link(x)` defined as URL-escaped text output, and the `escape.html`/`escape.url`/`escape.html_post` wrappers defined as plain-string functions with no taint tracking (D-109).
> 7. **`raw(x)` is the visible opt-out and warns (E-WPX264)**; expressions in `<script>`/`<style>` children or `on*` attributes have no v0.1 context and are E-WPX265 (D-110).
> 8. **Admin pages require a `capability(...)` permission** (missing E-WPX201, `public` E-WPX266); **blocks require an explicit `permission:` (`public` or `capability(...)`; missing ⇒ E-WPX201)** and get a defined attribute-guard policy; hooks/filters get no WPX gate (D-111, D-158).
> 9. **Queries/writes are injection-safe by construction:** values are bound parameters, identifiers come only from the schema; the model `validate` invariant runs on every write (D-113).
> 10. **`unsafe php` in templates warns E-WPX257; library `unsafe php` is reported at build (E-WPX258 heuristic)** — restated as security rules (D-113).
> 11. **Object-level authorization (IDOR) is a named v0.1 boundary:** `permission`/CSRF guard the *endpoint*, not individual rows; WPX generates no per-row ownership check (D-159).
> 12. **CSRF verification is non-dying:** `form`/`ajax`/`custom` generate `wp_verify_nonce(...)` and a **403 `WP_Error`**, never `check_admin_referer`/`check_ajax_referer` (which `wp_die`) (D-160).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Define WPX v0.1's security semantics completely: every security check, its phase (compile/build/runtime), its code, and its failure behaviour — formalizing 01 §6 (S-1…S-5), 02 §4.3–§4.5, and 03 D-11/D-13 against the approved pipeline (3.2 §10.2). |
| **Deliverables** | D-104…D-116 + D-158–D-160 · check/phase matrix (§3) · capability resolution (§4) · CSRF matrix (§5) · sanitizers + `validate` evaluation (§6) · mass assignment (§7) · escaping contexts + wrappers + `raw()` (§8) · admin/block/hook surfaces + block permission + attribute guards (§9) · query/write rules (§10) · `unsafe php`/library reporting (§11) · error registry (§12) · examples + failure matrix (§13–§14) · traceability (§15) · deferrals (§16) · acceptance (§17) · Appendix A |
| **Dependencies** | ✅ 01 v0.3 · ✅ 02 v0.6 · ✅ 03 v0.3.3 · ✅ 04 v0.3 · ✅ 05 v0.3 · ✅ 06 v0.2 · ✅ 3.1 v0.3 · ✅ 3.2 v0.1 · 🔨 3.3 v0.1 (draft) · **produces:** 3.5 Compilation Rules (generation of the checks defined here), Phase 7 security engineering |
| **Acceptance criteria** | ① every security check deferred by 3.2/3.3 has a defined phase, code, and failure behaviour ② the five operations (S-2) are never conflated ③ deny-by-default covers endpoints **and** admin pages ④ escaping contexts are exhaustive for v0.1 templates (no output position is undefined) ⑤ new codes are single-meaning and non-colliding ⑥ citations by section ID only ⑦ no new language surface (the one new config key, `strict_capabilities`, is manifest data, not syntax — §4.3) |
| **Testing** | Checked by **inspection** against 01/02/03/06 and 3.2's pipeline; traces in §13–§14. No compiler, WordPress install, or test suite exists yet — all claims **untested** until Phase 5/7. |

---

## 1. Scope: Decides vs Defers

**Decides now:** the compile/build/runtime allocation of every security check (§3) · capability resolution + strict mode (§4) · the CSRF context matrix incl. `action` rules (§5) · the sanitizer whitelist and `validate` evaluation semantics (§6) · mass-assignment enforcement scope (§7) · escaping contexts, `link()`/`escape.*` meanings, `raw()` and unsupported-context rules (§8) · admin/block/hook/filter security surfaces and block-attribute guards (§9) · query/write injection rules (§10) · `unsafe php`/library security reporting (§11) · new codes E-WPX263–266 (§12).

**Defers:**

| Topic | Goes to |
|---|---|
| The PHP mechanics of each check (which WP function, response shape, SQL text) | **3.5 Compilation Rules** |
| The versioned core-capability *list contents* and symbol registries | Phase 6 (06 §3.4/§3.5 generation process) |
| Construct meanings, pipeline order, scopes | **3.2** (approved) |
| Type-level boundary rules, adapter typing | **3.3 §15** (draft) / **06** (approved) |
| Supported PHP/WordPress versions (which core list applies) | **3.6 Compatibility Rules** |
| Diagnostic formatting, build-summary presentation | Phase 4.3 |
| Rate limiting, audit logging, multisite isolation | post-v0.1 / Phase 6+ |

---

## 2. Decision Log — D-104 … D-116, D-158 … D-160

| ID | Decision | Chosen | Where |
|----|----------|--------|-------|
| D-104 | Check allocation | **every security check has exactly one phase (compile/build/runtime) and one owner section in the §3 matrix; S-2 separation preserved** | §3 |
| D-105 | Capability resolution | **core list (versioned per supported WP, 3.6) → unknown is E-WPX210 warning; `strict_capabilities = true` ([build], root only) escalates to an error; `public` is the explicit no-check opt-in** | §4 |
| D-106 | CSRF contexts | **`core` (no `action`) · `form` (optional `action`, default `-1`) · `ajax` (action required) · `custom` (action required); invalid combo ⇒ E-WPX266; missing on mutating method ⇒ E-WPX215** | §5 |
| D-107 | Sanitizers | **five frozen stages `trim`/`strip_tags`/`lower`/`upper`/`text`, each `string → string`; unknown stage ⇒ E-WPX263; `validate` semantics restated (collect-all, code-point lengths)** | §6 |
| D-108 | Mass assignment | **`validated()` is the only request→model path; direct `input()`→model-call flow is compile-time E-WPX212; indirect flows untracked in v0.1 (documented limitation)** | §7 |
| D-109 | Escaping contexts | **text/attribute/URL contexts (§8.1); `link(x)` = URL-escaped text; `escape.html/url/html_post` are plain-string wrappers, no taint tracking** | §8 |
| D-110 | `raw()` + unsupported contexts | **`raw(x)` warns E-WPX264 (still compiles); expression output inside `<script>`/`<style>` or `on*` attributes is E-WPX265** | §8.4 |
| D-111 | Deny-by-default surfaces | **endpoints: `permission` required (E-WPX201); admin pages: `capability(...)` required, `public` forbidden (E-WPX266); blocks: `permission` required (§9.2); hooks/filters: no gate, defined instead** | §9 |
| D-112 | Attribute guards | **present-and-well-typed ⇒ value; absent/mistyped ⇒ declared default if any, else the render aborts with empty output (no invented zero)** | §9.2 |
| D-113 | Query/write injection | **bound parameters for all values; identifiers only from schema; `order` direction is the `Order` enum only; model `validate` re-checked on every write** | §10 |
| D-114 | `unsafe php` reporting | **template position ⇒ E-WPX257 warning; library occurrences listed in the build summary + E-WPX258 heuristic scan (06/05 restated)** | §11 |
| D-115 | Failure behaviour | **403 authorization/CSRF, 400 validation/params (3.2 §10.2 order); a failing check never reaches later pipeline steps; warnings never block a build unless strict mode says so** | §3–§5 |
| D-116 | Security codes | **E-WPX263 (unknown sanitizer), 264 (`raw()` warning), 265 (unsupported output context), 266 (invalid security declaration); 201/210/212/214/215 formalized in place** | §12 |
| D-158 | Block permission | **every `block` declares `permission: public` or `permission: capability("…")`; absent ⇒ E-WPX201; `public` is the explicit viewing opt-in; a capability is checked in the render callback (`current_user_can`)** | §9.2; grammar in 3.1 v0.3 |
| D-159 | Object-level authorization (IDOR) | **`permission`/CSRF are endpoint-level; WPX generates no per-row ownership/authorization check; developers must scope queries by the current user and check object ownership explicitly — a named v0.1 boundary, not a silent gap** | §4.4 |
| D-160 | Non-dying CSRF | **`form`/`ajax`/`custom` generate `wp_verify_nonce(nonce, action)` and return a 403 `WP_Error` on failure; no `check_admin_referer`/`check_ajax_referer` (they `wp_die`, break REST clients, and read `$_REQUEST`)** | §5 |

**Cost classification:** the CSRF matrix (D-106), escaping contexts (D-109/D-110), guard policy (D-112), and deny-by-default surfaces (D-111) are **locked** — they shape generated code and user programs. The sanitizer stage names (D-107) and new codes (D-116) are **formalization-only** within the evidenced set. `strict_capabilities` (D-105) is manifest configuration, not language syntax.

---

## 3. The Check Matrix (D-104, D-115)

Pipeline order is 3.2 §10.2 (core auth → `permission` → `csrf` → `params`/`paginate` → `sanitize` → `validate` → body → boundary). This section allocates every *security* check to a phase. A check that fails at its step stops the pipeline there (3.2 §10.2); compile/build checks stop the build.

| # | Check | Phase | Code / behaviour on failure |
|---|---|---|---|
| C1 | Endpoint has `permission` | compile | **E-WPX201** (deny-by-default, S-5) |
| C2 | `permission` capability resolves (core list) | compile | unknown ⇒ **E-WPX210** warning; error iff strict (§4) |
| C3 | Mutating endpoint declares `csrf`; combo valid; no duplicate security entries | compile | missing ⇒ **E-WPX215**; invalid combo ⇒ **E-WPX266** |
| C4 | Admin page declares `capability(...)` (not `public`, not absent) | compile | absent ⇒ **E-WPX201**; `public` ⇒ **E-WPX266** |
| C5 | Block declares `permission` (`public` or `capability(...)`) | compile | absent ⇒ **E-WPX201**; unknown capability ⇒ **E-WPX210** warning / strict error (§4.2) |
| C6 | `sanitize` stage names are in the whitelist (§6); keys ⊆ `validate` | compile | unknown stage ⇒ **E-WPX263**; orphan key ⇒ E-WPX239 (3.2 §10.6) |
| C7 | Direct `input()` → model-call flow (§7) | compile | **E-WPX212** |
| C8 | `raw(x)` in a template | compile | **E-WPX264 warning** (compiles) |
| C9 | Expression in `<script>`/`<style>`/`on*` context (§8.4) | compile | **E-WPX265** |
| C10 | `unsafe php` in a template/output position | compile | **E-WPX257 warning** (compiles) (06 §5) |
| C11 | Unverified native symbol; library `unsafe php` scan | compile/build | **E-WPX211** warning; **E-WPX258** warning + build summary (06/05) |
| R1 | `permission` capability check | runtime (in `permission_callback`) | fail ⇒ **403** |
| R2 | CSRF verification for the declared context (non-dying) | runtime | fail ⇒ **403** `WP_Error`, never `wp_die` (§5) |
| R3 | `sanitize` stages, then `validate` on sanitized values (collect-all) | runtime | any field error ⇒ **400** with per-field messages |
| R4 | Admin-page capability (menu registration + content guard) | runtime | fail ⇒ WordPress access denied / **403** guard (§9.1) |
| R5 | Block `permission` capability (render callback) | runtime | fail ⇒ render aborts with `""` / WordPress denies (§9.2) |
| R6 | Model `validate` invariant on every write (`create`/`save`) | runtime | fail ⇒ `Result` failure, **no write occurs** (3.2 §9.2) |
| R7 | Output escaping per context (§8) | runtime (generated) | no failure mode — escaping is total; misuse is C8/C9 at compile |

Warnings (C2-non-strict, C5-unknown-capability, C8, C10, C11) **never block a build**; they are printed in the build summary with file:line (S-3/S-4). `strict_capabilities` affects C2/C5 only.

---

## 4. Authorization: `permission` and Capabilities (D-105)

### 4.1 The two forms

- `permission: public` — the explicit opt-in to no capability check (S-5's visible exception). WordPress still routes the request; core authentication may attach a user but none is required. CSRF (C3) is **not** waived by `public` on mutating methods.
- `permission: capability("edit_posts")` — generated permission check `current_user_can('edit_posts')`; failure is **403** before any input processing (3.2 §10.2 step 2). Capability strings are compared exactly (case-sensitive, as WordPress stores them).

### 4.2 Resolution (compile time)

A capability string resolves iff it is in the **core list** for the declared WordPress version (3.6 §supported matrix; list contents generated in Phase 6 per 06 §3.5's process). Unresolved ⇒ **E-WPX210 warning** (*unknown capability "…"; plugins may grant it at runtime*) — never silently accepted (02 §4.4). There is **no plugin capability-declaration construct** in the v0.1 grammar (3.1 §5.5 has only the `capability("…")` call; Appendix A.1), so runtime-granted capabilities are exactly the E-WPX210 case.

### 4.3 Strict mode

The root manifest's `[build]` table may set `strict_capabilities = true` (05 §3.1 manifest shape; configuration, not syntax). In strict mode an unresolved capability is a **build error** (same code E-WPX210, error severity). Libraries cannot set it (root-only, like allowlists, 05 D-45).

### 4.4 Object-level authorization (IDOR) — a named v0.1 boundary (D-159)

`permission` and CSRF are **endpoint-level** checks. They answer "may this user call this route?", not "may this user read/write *this* row?". WPX v0.1 generates **no per-row ownership or capability check** and adds no implicit `WHERE owner_id = <current user>` clause. This is deliberate and stated, not papered over:

- A `GET "/students/{id}"` endpoint with `permission: capability("edit_posts")` lets any editor read *any* student id the query returns. If rows are per-user, the developer must scope the query (e.g. `.where(Student.owner_id == current_user_id)`), or `find` then compare `instance.owner_id` to the current user and return a failure, before serializing.
- A `create`/`save` that binds a client-supplied foreign key (e.g. `course_id` from `params`) is the developer's authorization decision; WPX validates the *shape*, not the *relationship*.
- The `validated()` mass-assignment rule (§7) protects *which fields* a client may write; it does **not** protect *which object*.

The generated code is honest about this: there is no hidden "current user owns it" magic to audit. Deeper dataflow/authorization analysis is deferred to Phase 7 static security analysis and a post-v0.1 capability/ownership surface (if a driving example justifies one — that would be a reviewed language change, not a generation tweak). Security review of every endpoint must include its object-level policy.

---

## 5. CSRF (D-106)

`csrf` declares the *context* whose verification the endpoint relies on / requests (02 §4.3, 03 §4.3). Required on **POST/PUT/PATCH/DELETE** (missing ⇒ **E-WPX215**, compile); optional on GET/HEAD, and if declared it is enforced as declared.

| Declaration | `action:` | Generated verification (mechanics: 3.5) |
|---|---|---|
| `csrf: core` | **forbidden** (E-WPX266 if present) | none added — WordPress core verifies `X-WP-Nonce` for cookie-authenticated REST requests, and Application Password / Basic-auth clients legitimately send no nonce; WPX emits an explanatory comment and adds **no redundant check** (02 §4.3) |
| `csrf: form` | optional (default `-1` semantics) | read the nonce from `_wpnonce` (request param) or `X-WP-Nonce` (header), then `wp_verify_nonce($nonce, action)`; failure ⇒ **403 `WP_Error`** — never `check_admin_referer` (which `wp_die`s) (D-160) |
| `csrf: ajax` | **required** (E-WPX266 if absent) | read the nonce from `_ajax_nonce`/`_wpnonce` (request param) or `X-WP-Nonce` (header), then `wp_verify_nonce($nonce, action)`; failure ⇒ **403 `WP_Error`** — never `check_ajax_referer` (D-160) |
| `csrf: custom` | **required** (E-WPX266 if absent) | same non-dying `wp_verify_nonce($nonce, action)` with the developer's declared action name — the developer defends the scheme; WPX verifies the declared nonce (02 §4.3's "custom scheme" row) (D-160) |

Rules: exactly one `csrf` entry and at most one `permission`/`paginate`/`params` block per endpoint — duplicates are **E-WPX266** (invalid security declaration). A failure is **403** at pipeline step 3 (3.2 §10.2), before any parameter is read. `action` is a string literal naming the nonce action; it is never derived from request input. **Non-dying rule (D-160):** generated REST handlers must return a `WP_Error` with status 403, not call `wp_die`/`check_admin_referer`/`check_ajax_referer` (those terminate the request with an HTML page, ignore the REST error contract, and read `$_REQUEST` rather than `WP_REST_Request`). The nonce source is request-scoped; `wp_verify_nonce` itself is side-effect-free (3.5 §8).

## 6. Sanitization and Validation (D-107)

### 6.1 The sanitizer whitelist

A `sanitize` entry is an ordered pipeline (`name: trim.strip_tags`, 3.2 §10.6); stages run left-to-right, each `string → string`, total (no failure mode). The v0.1 stage set is frozen:

| Stage | Meaning (generation: 3.5) |
|---|---|
| `trim` | strip surrounding whitespace |
| `strip_tags` | remove HTML/PHP tags |
| `lower` | Unicode lowercase |
| `upper` | Unicode uppercase |
| `text` | WordPress text-field sanitization (`sanitize_text_field` semantics) |

An unknown stage name is **E-WPX263** (compile). Stages are WPX-owned names (like `lower`, which is not a PHP function name) — they are not whitelist symbols and need no registry entry. A `sanitize` key must also appear in `validate` (E-WPX239, 3.2 §10.6); a `validate` field without a `sanitize` entry is used as-is (still validated). Sanitization is **not** validation and **not** escaping (S-2): it cleans, `validate` decides, templates escape.

### 6.2 `validate` evaluation

Runs **after** sanitize, on the cleaned values (3.2 §10.2 step 6). Semantics are 3.2 §14 (canonical spelling) plus:

- `required` — the sanitized string has length ≥ 1 (Unicode code points; whitespace counts unless a `trim` stage removed it).
- `string(min, max)` / `length(min, max)` — code-point length within bounds inclusive.
- `email` — the sanitized string is a valid address (format predicate generation: 3.5; typing: 3.3 §11.2).
- **Collect-all:** every field is checked; the 400 response carries one message per failing field (field → messages), never fail-fast (3.2 §10.6).
- The writable set is exactly the `validate` fields that pass; `validated()` is that record (3.2 §10.6).

Model-field `validate` constraints use the same atoms and are re-checked on **every** write path (endpoint or server-side) as the storage invariant (3.2 §9.2, §10 below); their failure is a `Result` failure and no write occurs — it never reaches a response directly except through the endpoint boundary conversions (3.2 §10.7).

---

## 7. Mass Assignment (D-108)

The client-writable set of an endpoint is **exactly its `validate` fields**, exposed as `validated()` (03 D-11.3). A model field absent from `validate` (e.g. `balance`) therefore cannot be written from a request — a posted `balance=99999` is simply not in the record (02 §4.3). Money/privileged fields get no special syntax: exclusion from `validate` *is* the protection, and including one is the developer's visible choice.

Enforcement scope (honest v0.1 limit): the checker raises **E-WPX212** when an `input(...)` call appears **directly** in a model-call argument (`create`/`save`/`update`-class sinks) in the same expression. Flow through intermediate variables is **not tracked** in v0.1 (no taint analysis); the sanctioned path remains `validated()`, and review/Phase 7 static analysis owns deeper flows. (03 §3.5's registry labelled E-WPX212 "runtime"; with no WPX runtime (3.2 §3.1) the direct-flow check is compile-time — Appendix A.2.)

---

## 8. Output Escaping (D-109, D-110)

All markup output happens in templates (`template { }`, admin `content`, block `render` — 03 §4.6). String concatenation with `+` is plain text, not markup; building HTML by hand in an output position has no escaping — use a template (03 §4.6).

### 8.1 Contexts

The context of an output expression is determined by its **position**, never by inspecting the value:

| Context | Positions | Escaping (generation: 3.5) |
|---|---|---|
| **HTML text** | element children; bare template output; `columns` cell contents (`td { x }`) | HTML-escape (`esc_html` semantics) |
| **HTML attribute** | attribute values generally (`class:`, `title:`, `data-*`, `aria-*`, …) | attribute-escape (`esc_attr` semantics) |
| **URL** | URL attributes: `href`, `src`, `action`, `cite`, `poster`, `formaction`; and `link(x)` output (§8.2) | URL-sanitize then attribute-escape (`esc_url` + `esc_attr`) |

Attribute *names* and tag names are static source text (grammar), never values. An attribute value expression is escaped by its attribute's context; a literal attribute value is emitted as written (the developer wrote it).

### 8.2 `link(x)` and the wrappers

- `link(x)` (x: string) outputs the URL-escaped text (`esc_url` semantics) — the Style-C counterpart of echoing `esc_url($url)` into a cell (02 Scenario 11). It adds **no** `<a>` element; to emit an anchor, write the element: `a(href: url) { text }` (href gets URL context, text gets HTML-text context).
- `escape.html(x)`, `escape.url(x)`, `escape.html_post(x)` (02 Scenario 11 note; 03 §5) are WPX-owned wrapper *functions* usable in statement bodies, compiling to `esc_html`/`esc_url`/`wp_kses_post` semantics. They return plain `string`s: **there is no taint/escaped type in v0.1**, so feeding a wrapper result into a template output double-escapes it (visible, documented, not an error). Inside a template, call-shaped items are markup, not calls (3.1 §5.9) — wrappers are for statement bodies.

### 8.3 Types in output positions

Template output/attribute expressions must be scalar-renderable (`string`/`email`/`int`/`decimal`/`datetime` — 3.3 §14.3; `bool` is excluded because `string(bool)` does not exist, 3.3 §9/§14.3); escaping applies after the §9 `string(...)` conversion. `null` values (e.g. a `string?` narrowed or coalesced) render as empty text — generation rule in 3.5; *undeclared* nullability is a type error (3.3), never an escaping question.

### 8.4 `raw()` and unsupported contexts

- `raw(x)` emits `x` **unescaped** — the visible opt-out (S-1). Every `raw(...)` in a template is an **E-WPX264 warning** (compile; still compiles). There is no other bypass; `unsafe php` in output position is E-WPX257 (§11).
- Expressions in **`<script>`/`<style>` children** or in **`on*` event-handler attributes** have no defined JS/CSS context in v0.1 ⇒ **E-WPX265** (compile). Use `raw(...)` (warned, visible) or compute outside and output — outputting into script/style remains the developer's explicit risk via `raw()`.

---

## 9. Surface Policies: Admin, Blocks, Hooks (D-111, D-112)

### 9.1 Admin pages

`admin_page` requires `permission: capability("…")`: absent ⇒ **E-WPX201**; `public` ⇒ **E-WPX266** (an admin surface cannot be public). The capability is enforced twice (3.5): the menu/page registration carries it (WordPress hides/denies the page), and the generated `content` callback re-checks before rendering (direct-access defence). `content` output is a template (§8). Lists inside must be bounded (E-WPX214, 3.2 §12.1) — bounding is also a security rule (no unbounded disclosure).

### 9.2 Blocks: permission + attribute guards (D-111, D-158)

A `block` **requires** a `permission` entry (grammar: 3.1 v0.3 §5.5):

- `permission: public` — the explicit opt-in that **anyone** may have the rendered output; it is the visible exception (S-5), not a default.
- `permission: capability("…")` — the render callback checks `current_user_can('…')` before rendering; failure renders `""` (no output, no crash). The capability resolves against the core list exactly as §4 (unknown ⇒ E-WPX210 warning / strict error).

Missing `permission` ⇒ **E-WPX201** (compile, deny-by-default). This closes the previous gap where a block with no permission surface rendered in the viewing page's context for everyone; authoring capabilities govern the editor, but they do **not** authorize the front-end render. `public` is appropriate for genuinely public widgets; `capability(...)` for anything that reveals privileged data.

Independently of permission, at `render` entry the generated code validates the attribute bag against the declared schema (types: 3.3 §11.5):

| Attribute state | Guard result |
|---|---|
| present and of the declared JSON type | the value |
| absent or mistyped, **has** a declared default | the default |
| absent or mistyped, **no** default | the render **aborts with empty output** (`""`) — no invented zero value (3.2 §12.2), no crash |

Mistyped means not exactly the declared JSON type (`integer` for `int`, `string`, `boolean`, `number` for decimal-as-string… — generation mapping in 3.5); no string-to-int coercion is guessed. Rendering output is a template (§8); `render` cannot use `?` (E-WPX220).

### 9.3 Hooks and filters

No WPX gate: registration is the developer's visible opt-in, and callbacks run with the plugin's full WordPress privilege (3.2 §11). WPX adds no capability/CSRF checks of its own here — core's call sites are the authority. (A filter's *return value* is plain data for core/the theme; if it lands in markup, the theme's escaping — not WPX's — applies. WPX templates are the escaping surface.)

---

## 10. Query and Write Security (D-113)

- **Bound parameters everywhere.** Every value in a generated query (predicates, inserts, updates, limits/offsets) is a bound parameter, never interpolated into SQL text (mechanics: 3.5). Identifiers (table/column names) come **only** from the model schema via field references — never from input.
- **`order(...)` direction** is the `Order.asc`/`Order.desc` enum only (3.3 §13.2); there is no string-direction surface to inject through.
- **No clause mini-language** (3.2 §9.4): predicates are typed field comparisons, not raw SQL fragments.
- **Model `validate` on every write** (R5): `create`/`save` re-check the assembled values against field constraints before any SQL; failure ⇒ `Result` failure, no write. This closes the server-side path that bypasses endpoint `validate` (03 §4.3).
- **`save()` writes only the instance's fields by primary key** with bound parameters (3.2 §9.3); there is no mass-update-by-request construct.

---

## 11. `unsafe php` and Library Reporting (D-114)

Restated from 06 §3.2/§5 and 05 §3.1/§3.7 (approved); generation in 3.5:

- `unsafe php` in template/output position ⇒ **E-WPX257 warning** (bypasses escaping; still compiles).
- Raw PHP `return` inside `unsafe php` in a `transaction`/`template` ⇒ **E-WPX256** error (owned flow).
- Every `unsafe php` occurrence in a **library** is listed in the build summary (`WPX-WARNING: unverified native code (file:line)` per occurrence, 02 §4.1); the build additionally scans library blocks for known registration entry points (`register_rest_route`, `add_action`, …) and reports each as **E-WPX258** (warning, heuristic — aliases/`call_user_func` evade it; it is a report, not a sandbox, S-3).

---

## 12. Security Error Registry (D-116)

### 12.1 New codes (3.4)

| Code | One meaning | When |
|---|---|---|
| **E-WPX263** | Unknown sanitizer stage in a `sanitize` pipeline (§6.1) | compile |
| **E-WPX264** | `raw(...)` unescaped template output (**warning**) (§8.4) | compile |
| **E-WPX265** | Expression output in an unsupported context — `<script>`/`<style>` children or `on*` attribute (§8.4) | compile |
| **E-WPX266** | Invalid security declaration — bad `csrf`/`action` combination, duplicate `permission`/`csrf` entry, or `permission: public` on an `admin_page` (§5/§9.1) | compile |

### 12.2 Existing codes formalized here

| Code | Meaning (owner) |
|---|---|
| E-WPX201 | missing `permission` (endpoint, admin page, or block) (03; §3 C1/C4/C5) |
| E-WPX210 | unknown capability — warning, error iff strict (03; §4) |
| E-WPX211 | unverified native symbol — warning (06) |
| E-WPX212 | `input()` flowing directly into a model call (03; §7 scope) |
| E-WPX214 | unbounded list (03) |
| E-WPX215 | mutating endpoint missing `csrf` (03; §5) |
| E-WPX220/E-WPX221/E-WPX238/E-WPX239 | `?` misuse / binding / query-chain misuse / validate-san key rules (3.2/3.3) |
| E-WPX253–E-WPX258 | native/`unsafe php` boundary diagnostics (06; §11) |

**Range note:** 259–262 were allocated by 3.3; 263–266 are allocated here. No existing code changes meaning.

---

## 13. Worked Examples (by inspection)

```rust
endpoint POST "/students" {
    permission: capability("edit_posts")     // C1/C2 ✓ resolves (core list)
    csrf: core                               // C3 ✓ core, no action
    sanitize {
        name: trim.strip_tags               // C5 ✓ both stages whitelisted (§6.1)
        email: lower.trim
    }
    validate {
        name: required string(2, 100)
        email: required email
    }
    return Student.create(validated())       // C6 ✓ validated() only; no input() flow
}
```

```rust
admin_page "students" {
    permission: capability("edit_posts")     // C4 ✓ capability form (public would be E-WPX266)
    content {
        table of Student.all().limit(50) as student   // bounded ✓ (E-WPX214 clean)
        columns {
            td { student.name }              // HTML text context → esc_html ✓
            td { link(student.profile_url) } // URL context → esc_url text ✓ (§8.2)
            td { raw(student.bio_html) }     // E-WPX264 warning ✓ (still compiles)
        }
    }
}
```

**Runtime trace (POST above):** core auth → permission ok → `csrf: core` (no added check; core nonce/Pass keys handled by WP) → sanitize (`trim`→`strip_tags` on name) → validate on cleaned values (all fields; errors collected) → body. A posted `balance` key never enters `validated()` (§7); a `name` that sanitizes to `""` fails `required` ⇒ 400 (§6.2).

---

## 14. Failure Matrix (security)

| # | Program fragment | Verdict | Why |
|---|---|---|---|
| 1 | endpoint with no `permission` | **E-WPX201** | deny-by-default (§3 C1) |
| 2 | `permission: capability("manage_students")`, not in core list, non-strict | **E-WPX210 warning** | runtime-granted caps exist (§4.2) |
| 3 | same, `strict_capabilities = true` | **E-WPX210 error** | strict escalation (§4.3) |
| 4 | POST endpoint with no `csrf` | **E-WPX215** | mutating ⇒ declaration required (§5) |
| 5 | `csrf: core` + `action: "x"` | **E-WPX266** | core forbids action (§5) |
| 6 | `csrf: ajax` with no `action` | **E-WPX266** | ajax requires action (§5) |
| 7 | two `permission:` entries | **E-WPX266** | duplicate security declaration (§5) |
| 8 | `sanitize { name: trim.bogus }` | **E-WPX263** | stage not whitelisted (§6.1) |
| 9 | `Student.create(input("name"))` | **E-WPX212** | direct raw-input flow (§7) |
| 10 | `td { raw(student.bio) }` | **E-WPX264** (warning) | visible opt-out (§8.4) |
| 11 | `script { user_input }` in a template | **E-WPX265** | no JS context in v0.1 (§8.4) |
| 12 | `admin_page` with `permission: public` | **E-WPX266** | admin surface cannot be public (§9.1) |
| 13 | `admin_page` with no `permission` | **E-WPX201** | deny-by-default extends (§9.1) |
| 14 | block attribute absent, no default | render ⇒ `""` | guard aborts render, no zero (§9.2) |
| 15 | block attribute present as string for `int` | default if any, else `""` | mistyped = absent (§9.2) |
| 16 | `unsafe php { … }` inside a template | **E-WPX257** (warning) | bypasses escaping (§11) |
| 17 | library `unsafe php` calling `register_rest_route` | **E-WPX258** (warning) | heuristic registration scan (§11) |
| 18 | unknown WP symbol called directly | **E-WPX211** (warning) | unverified is not silently proven (§3 C11) |
| 19 | `block` with no `permission` entry | **E-WPX201** | deny-by-default on blocks (§9.2, D-158) |
| 20 | `block` with `permission: capability("edit_posts")`, render callback for a user lacking it | render ⇒ `""` | runtime capability check (§9.2, R5) |
| 21 | endpoint `GET "/students/{id}"` with only `permission: capability("edit_posts")` reading any id | **no WPX error** — developer must scope/authorize per object | IDOR boundary (§4.4, D-159) |

---

## 15. Traceability

| Security rule | Source |
|---|---|
| S-1…S-5 principles; five operations separate | 01 §6 |
| Deny-by-default, `public` opt-in | 03 D-11.1; 01 S-5 |
| CSRF per context; redundant REST nonce rejected | 02 §4.3; 03 D-11.2/§4.3 |
| Mass assignment; money not client-writable | 02 §4.3; 03 D-11.3 |
| Bounded lists; `select` privacy | 03 D-11.4; 02 §4.8 |
| Capability resolution + warning (no registry exists) | 02 §4.4; 03 D-13.1 |
| Whitelist maintenance; unverified warning | 02 §4.5; 03 D-13.2; 06 §3.5 |
| Sanitize→validate order; validate collect-all; `validated()` writable set | 03 §4.3; 3.2 §§10.2/10.6/14 |
| Model validate as storage invariant | 03 §4.3; 3.2 §9.2 |
| Context escaping; `raw()` warned opt-out; wrappers | 03 §4.5/§4.6/§5; 02 Scenario 11 |
| Admin `permission` form; bounded views | 03 §4.5; 3.2 §12.1 |
| Block permission (public/capability) + attribute guards | **D-158** (this document); 03 §4.6; 3.2 §12.2 |
| Object-level authorization (IDOR) boundary | **D-159** (this document); 03 §4.3 |
| Non-dying CSRF verification | **D-160** (this document); 02 §4.3; 03 §4.3 |
| Block attributes + `render`; `edit` deferred | 03 §4.6 (D-12); 3.2 §12.2 |
| Pipeline positions (403/400) | 3.2 §10.2 |
| Output-position typing | 3.3 §14.3 (draft) |
| Guards nullable-only/non-fatal; adapters | 06 §3.6 |
| `unsafe php` template/library diagnostics | 06 §3.2/§5; 05 §3.1 |
| Codes 263–266 | **D-116** (this document) |

---

## 16. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| PHP mechanics of every check (WP function choices, SQL text, error payload shapes) | **3.5 Compilation Rules** |
| Core capability list contents; symbol registry generation | Phase 6 (per supported WP, 3.6) |
| `strict_capabilities` UI/diagnostics presentation | Phase 4.3 (the key itself is decided here, §4.3) |
| Deeper taint/dataflow for E-WPX212 (inter-procedural) | Phase 7 static security analysis |
| JS/CSS escaping contexts (`<script>` etc.) | post-v0.1 (E-WPX265 until then) |
| Rate limiting, audit trails, multisite | post-v0.1 / 3.6 |
| Per-object authorization (IDOR) surface or static dataflow | Phase 7 static security analysis / post-v0.1 reviewed change (§4.4) |
| Hook/filter output escaping beyond templates | post-v0.1 (noted §9.3) |

---

## 17. Acceptance Status (honest)

| Criterion | Status |
|---|---|
| Check/phase matrix complete (compile/build/runtime) | ✅ |
| Capability resolution + strict mode | ✅ |
| CSRF matrix incl. `action` rules | ✅ |
| Sanitizer whitelist + `validate` evaluation | ✅ |
| Mass-assignment scope (incl. limitation) | ✅ |
| Escaping contexts exhaustive for v0.1 output positions | ✅ |
| `raw()`/unsupported-context rules | ✅ |
| Admin/block/hook surfaces + attribute guards | ✅ (blocks now require explicit permission, D-158) |
| Object-level authorization (IDOR) boundary stated | ✅ (D-159; no generated per-row check) |
| Non-dying CSRF verification | ✅ (D-160) |
| Query/write injection rules | ✅ |
| `unsafe php`/library reporting restated | ✅ |
| New codes single-meaning (263–266) | ✅ |
| Examples + failure matrix by inspection | ✅ |
| Cited by section ID only | ✅ |
| No new language surface (`strict_capabilities` is manifest data) | ✅ |
| Executed/verified against WordPress | ❌ **untested** until Phase 5/7 — no compiler or WP install exists |
| Reviewed and approved by owner | ❌ not yet (owner reviewing Phase 3 later) |
| Milestone 3.4 marked complete | ❌ not until approval |

---

## Appendix A — Issues found in approved docs (recorded, resolved here)

1. **02 §4.4's `capability "manage_students" { … }` declaration construct does not exist** in the approved grammar (3.1 §5.5 has only `capability("…")` calls) or in 03. §4.2 therefore resolves against the core list only; plugin-granted caps are the E-WPX210 warning case. If a declaration construct is ever wanted, it is a grammar change (3.1), not a security-semantics addendum.
2. **03 §3.5's registry labels E-WPX212 "runtime".** There is no WPX runtime (3.2 §3.1), so §7 scopes E-WPX212 to the compile-time direct-flow check the checker can actually perform, and records indirect flows as a v0.1 limitation for Phase 7.
3. **02 §4.3's `accepts: [...]` / `readonly` mass-assignment sketch** (item 2) has no grammar in 3.1 and no trace in 03/3.2. §7 replaces it with the structural rule (exclusion from `validate`), which is what the approved endpoints actually do. `accepts:`/`readonly` are **not** v0.1 surface.
4. **02 §4.3's CSRF spellings** (`rest_cookie_core()` etc.) predate 03's `csrf: core/form/ajax/custom` + `action:` form. §5 uses 03's (the approved syntax) and maps the meanings.
5. **`custom` CSRF had no defined verification mechanism** in 02/03 ("developer-declared"). §5 defines it as nonce verification against the developer's declared `action` (generation in 3.5) — flagged as a 3.4 decision (D-106), since nothing approved specifies more.
6. **E-WPX264 (`raw()` warning) and E-WPX265/266 were unallocated** — 03/06 require the `raw()` warning (03 §4.6) without a code. Allocated here (D-116).
7. **No claim of verified security.** Every rule here is design-level; enforcement begins at Phase 5 (compiler) and is audited in Phase 7. In particular E-WPX212's direct-flow scope (§7) and E-WPX258's heuristic nature (§11) are limits, stated rather than papered over.
8. **Blocks previously had no permission surface.** The v0.1 draft said editor capabilities govern authoring and viewing context governs rendering — but that leaves a public front-end render ungated. D-158 adds the block `permission` entry (grammar in 3.1 v0.3) and deny-by-default; `public` is now a declared choice. This is a real surface addition, justified by the review, not a clarification.
9. **CSRF generation used dying helpers.** The v0.1 draft generated `check_admin_referer`/`check_ajax_referer`, which call `wp_die` and read `$_REQUEST`; for REST endpoints they break the error contract (JSON) and can terminate the request rather than return 403. D-160 replaces them with side-effect-free `wp_verify_nonce` and a 403 `WP_Error`.
10. **Object-level authorization was unaddressed.** `permission` is route-level. §4.4 records the IDOR boundary explicitly (D-159): developers scope queries/ownership; WPX generates no per-row check. This is a limitation, not a guarantee.

---

*Next: 3.5 Compilation Rules — the PHP shape of every construct, the artifact layout, serialization, and the generation mechanics this document cites (checks, escaping calls, SQL) without deciding.*
