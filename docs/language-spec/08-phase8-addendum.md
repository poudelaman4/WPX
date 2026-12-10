# WPX Phase 8 Addendum — Frontend Surface (8.1)

**Status:** **Approved** (Dec 10 2026, owner approval via "ok next" progression) —
additive amendment to v0.1; implemented in milestone 8.1 (JavaScript
Generation). React integration (8.2), Gutenberg tooling (8.3), components
(8.4), CSS/assets (8.5), and full-stack types (8.6) remain separate.
**Owner milestone:** Phase 8 — Frontend & Advanced Development (8.1)
**Depends on:** `01`–`07` (approved v0.1 + Phase 6 addendum), D-12 (PHP-only
v0.1; JS/React/Gutenberg-`edit` in Phase 8)

The approved grammar defers the block `edit` half to Phase 8 (E-WPX117,
01 §5.9) and D-12 reserves JS/TS/React output for this phase. This addendum
defines the 8.1 slice: the `edit` production, the JavaScript emitter, and
the PHP-side editor-script registration. Everything else (JSX, hooks/state,
TS types, bundling) stays with its owning milestone.

| Decision | Topic | Surface change |
|---|---|---|
| **D-176** | Block `edit` syntax | New optional `edit(attributes) { … }` block item, mirroring `render` |
| **D-177** | JS emission target | Plain ESM JavaScript via `React.createElement` (no JSX/build step); `assets/blocks/<name>.js` per edited block |
| **D-178** | JS emitter subset | Templates + pure expressions/statements; unsupported constructs are compile errors, never silently dropped |
| **D-179** | Editor script registration | PHP registers/enqueues `editor_script` per edited block on `init` |
| **D-180** | React integration slice (8.2) | Pure WPX functions compile to JS and are callable from edits; `use_state` intrinsic (edit-only); event-handler attributes in edit templates |
| **D-181** | block.json metadata (8.3) | One `assets/blocks/<block>/block.json` per block; PHP registers by directory, `render_callback` stays a PHP arg |
| **D-182** | `set_attributes` edit param (8.3) | Optional second `edit` parameter; `set_attributes("key", value)` writes Gutenberg attributes |
| **D-183** | Inspector elements (8.3) | `inspector_controls`/`text_control`/`toggle_control` template elements in edits |
| **D-184** | Component syntax (8.4) | `component name(props) { … }` declaration; invoked as a template element |
| **D-185** | Component PHP generation (8.4) | Component → namespaced PHP function returning the escaped template string |
| **D-186** | Component JS generation (8.4) | Component reachable from an edit → JS function returning a `createElement` tree |
| **D-187** | Asset declarations (8.5) | Manifest `[assets]` styles/scripts with handle/file/context/deps |
| **D-188** | Asset pipeline (8.5) | Verbatim copy of source `assets/` into the artifact; per-context enqueue hooks |
| **D-189** | WPX→TS type mapping (8.6) | Fixed mapping table shared by all TS emitters |
| **D-190** | Typed REST client (8.6) | `assets/api/client.ts` + `types.d.ts`; return types inferred from endpoint bodies |
| **D-191** | IDOR warning (10.x) | E-WPX271: `public` endpoint returning a by-path-param find with no comparison in body |
| **D-192** | Unknown element warning (10.x) | E-WPX272: underscore element names that are not declared components |
| **D-193** | Decimal rounding (10.x) | `round(decimal, places)` intrinsic quantizing at carried scale |

---

## 1. Block `edit` (D-176)

**Grammar (amends 01 §5.9).** `block_item` gains:

```text
edit_entry = "edit" "(" ident ")" block
```

parsed contextually inside `block { … }`, exactly like `render_entry`.
`edit` leaves the lexer's deferred-word list (E-WPX117 no longer fires for
it; it remains usable as an ordinary identifier elsewhere).

**Semantics.** Identical restrictions to `render`: the body is statements
producing a `template { … }` value (typically `return template { … }`),
`?` is forbidden (E-WPX220, same `FnCtx::Render` walk), and at most one
`edit`/`render` each are meaningful — duplicates follow the existing
last-wins lowering behaviour of `render` (no new diagnostic in 8.1; recorded
as a known wart, same as `render` today).

## 2. JavaScript emission (D-177, D-178)

A new `wpx-gen-js` crate lowers WPIR to browser-ready ESM JavaScript. For
each block with an `edit`, one file `assets/blocks/<block-file>.js`:

```js
import { createElement } from "@wordpress/element";
import { registerBlockType } from "@wordpress/blocks";

function __wpx_edit_<name>(attributes) {
  return createElement("div", { className: "card" }, attributes.heading);
}

registerBlockType("acme/card", {
  title: "Card",
  edit: __wpx_edit_<name>,
  save: () => null,
});
```

No JSX and no bundler: Gutenberg loads the file as a classic editor script
(registered server-side, D-179), whose imports resolve through WordPress's
`wp-element`/`wp-blocks` handles. Dynamic blocks already generated
server-side (`render_callback`, Phase 5) are unchanged; `save: () => null`
is the standard dynamic-block pairing.

**Emitter subset (D-178).** Templates map to `createElement` trees:
text children are React-escaped by React itself; attribute values are
passed through, except URL attributes (`href`, `src`, `action`, `cite`,
`poster`, `formaction`), which are wrapped in a generated `__wpx_escUrl`
helper (protocol-whitelist sanitizer — React does not sanitize
`javascript:` URLs). `link(x)` likewise emits `__wpx_escUrl(x)`. `raw(x)`
in an edit template emits the value as-is (React still escapes text
children — a documented divergence from PHP `raw()`; there is no
`dangerouslySetInnerHTML` surface in 8.1). `table of … as r` emits an
array `.map()` over the source expression with `r` bound per row.

Expressions/statements supported: literals, identifiers, member/index
access, arithmetic/comparison/logic binary ops (`==`→`===`, `!=`→`!==`),
`!`, `??`, `let`/`const` locals, `return`, expression statements, `if`
(branches), `string(x)` conversion, and the `escape.*` wrappers
(`__wpx_escHtml`/`__wpx_escUrl`/`__wpx_escHtmlPost` helpers; the last is a
conservative tag-strip in 8.1). Everything else — persistence ops, query
plans, `input()`/`validated()`, `success`/`failure`, other conversions
(`int`/`decimal`/`datetime`/`email`), user-function calls, loops beyond
template tables — is a **compile error at generation** (E-WPX100,
generation phase, naming the construct), never a silently dropped subtree.
Fuller JS coverage (REST-backed data, hooks/state) belongs to 8.2–8.6.

## 3. Editor script registration (D-179)

When any block declares `edit`, generated PHP (in the `init` registration
callback, before `register_block_type` calls):

- registers each block's script:
  `\wp_register_script('<slug>-block-<block>', \plugins_url('assets/blocks/<block>.js', __FILE__), ['wp-element', 'wp-blocks'], false, true);`
- passes `'editor_script' => '<handle>'` in that block's
  `register_block_type` args.

Blocks without `edit` are generated exactly as before (no script, no
`editor_script` key). Handle/file naming: block name with `/`→`-`,
lowercased, non-`[a-z0-9-]`→`-`.

## 4. Error codes

No new codes. Unsupported JS emission surfaces as E-WPX100 (generation
phase) with the construct named; duplicate `edit` follows existing
`render` behaviour (last wins, no diagnostic — recorded wart).
E-WPX117 no longer fires for the word `edit`.

## 5. Non-goals for 8.1

JSX/syntax transforms, React hooks/state, TypeScript output (8.6),
CSS/assets (8.5), block.json metadata, and non-block JS (frontend
components, 8.4) are out of scope and unchanged by this addendum.


---

## 6. React integration slice (8.2, D-180)

8.1 emits static `createElement` trees. 8.2 makes edit components
interactive within the same no-build-step model:

- **Pure functions.** Top-level WPX functions reachable from an `edit`
  body (transitively) and inside the emitter subset compile to JS
  functions in the same file and are callable from edit templates.
  Functions using persistence, queries, `input()`, or other unsupported
  constructs produce the D-178 generation error when reachable from an
  edit. Class/model methods are not emitted in 8.2.
- **Loops.** `while` and `for-in` statements in JS-emitted functions
  lower to JS `while` / `for…of`.
- **`use_state` intrinsic.** `use_state(initial)` is legal **only** in
  block `edit` bodies (elsewhere E-WPX221, mirroring `input()`). It
  returns a record pair accessed as `state.value` (read) and
  `state.set(new_value)` (write, void). Emission destructures
  `useState` from `@wordpress/element`; reads/writes rewrite to the
  destructured pair. No `useEffect`, no reducers, no context in 8.2.
- **Event handlers.** In edit templates (only), `on_*` attributes are
  legal (the E-WPX265 ban stays for PHP templates). A call-valued
  handler emits an arrow wrapper (`onClick: () => bump()`); a bare
  function reference emits the compiled function itself. Attribute
  names camel-case (`on_click` → `onClick`).

No new diagnostic codes: out-of-edit `use_state` reuses E-WPX221;
unsupported JS emission remains E-WPX100 at generation.


---

## 7. Gutenberg block development (8.3, D-181…D-183)

### 7.1 block.json + directory registration (D-181)

Each block gains a metadata file at `assets/blocks/<stem>/block.json`
(stem as in D-177), generated alongside the editor script (now
`assets/blocks/<stem>/<stem>.js`):

```json
{
  "apiVersion": 3,
  "name": "demo/card",
  "title": "Card",
  "category": "widgets",
  "attributes": { "heading": { "type": "string", "default": "" } },
  "editorScript": "file:./demo-card.js",
  "textdomain": "demo"
}
```

`block.json` is the single source for name/title/category/attributes/
editor-script metadata. Generated PHP registers by directory —
`
egister_block_type(__DIR__ . '/assets/blocks/demo-card', ['render_callback' => …])`
— with WordPress merging block.json metadata under the PHP args (the
`render_callback` remains a PHP argument; it cannot live in JSON). The
8.1 `wp_register_script`/`editor_script` handle emission is replaced by
the JSON `editorScript` file reference (WordPress registers it).
Blocks without `edit` omit `editorScript`.

### 7.2 `set_attributes` (D-182)

`edit` accepts an optional second parameter:

```text
edit(attributes, set_attributes) { … }
```

`set_attributes(key, value)` (key a string literal naming a declared
attribute; value type-checked against it) is callable only on that
parameter, only in edit bodies, and emits
`setAttributes({ "<key>": <value> })`. Wrong key ⇒ E-WPX230; use outside
an edit second parameter ⇒ E-WPX221 (name not in scope, mirroring
`input()`/`use_state` scoping). The parameter name itself is arbitrary
(the binding, not the spelling, is special).

### 7.3 Inspector elements (D-183)

Three element names are special in **edit** templates (ordinary elements
in PHP render templates):

- `inspector_controls { … }` → `createElement(InspectorControls, null, …)`
  (from `@wordpress/block-editor`);
- `text_control(label: …, value: …, on_change: …)` →
  `createElement(TextControl, { label, value, onChange })`;
- `toggle_control(label: …, value: …, on_change: …)` →
  `createElement(ToggleControl, { label, checked, onChange })`
  (`value` maps to `checked`).

`on_change` is an ordinary `on_*` handler (D-180): call values are
arrow-wrapped. The supported 8.3 idiom is the toggle flip —
`on_change: set_attributes("active", !attributes.active)` — which
needs no change-value binding. Value-aware text handlers
(`onChange={(v) => setAttributes({ heading: v })}` in hand-written
Gutenberg code) need a lambda/binding form WPX does not have; adding
one is a grammar decision deferred past 8.3 (candidate: arrow values
in template attributes). `text_control` therefore emits correct
wiring (label/value/onChange) for the day that form lands, and is
fully usable today only with flip-style handlers.

No new diagnostic codes (E-WPX221/E-WPX230 reuse as above).


---

## 8. Frontend component system (8.4, D-184…D-186)

### 8.1 Syntax and invocation (D-184)

```rust
component student_badge(student: Student) {
    return template {
        span(class: "badge") { student.name }
    }
}
```

A component is a named template fragment with typed parameters,
declared like a function whose body returns a `template { … }`.
Components are ordinary symbols (importable, allowed in libraries —
they register nothing with WordPress, like functions).

**Invocation** happens in templates as an element whose tag names a
component (a declared component name wins over an HTML tag of the same
name):

```rust
td { student_badge(student: s) }
```

Attributes are the props: every parameter is required, unknown
attribute names are errors, values are type-checked against the
parameter types. Children are **not** accepted in 8.4 (no slots —
E-WPX230). Invocation from statement bodies is a normal function call
returning `string` (PHP) — components join the function tables with
return type `string`.

Body restrictions mirror `render`: template-returning, no `?`
(E-WPX220), guaranteed return (E-WPX225).

### 8.2 PHP generation (D-185)

A component generates a namespaced PHP function
`__wpx_component_<name>(<params>)` whose body is the component body
lowered exactly like a function returning a template string. Template
invocations emit the call in output position with **no additional
escaping** (the component's own template output is already escaped —
the 8.1 `raw()`-free composition path).

### 8.3 JS generation (D-186)

A component reachable from a block `edit` (by invocation or call)
compiles to a JS function returning the `createElement` tree, emitted
into the block's file alongside pure functions (D-180 reachability).
Template invocations emit a plain call in child position. Components
not reachable from any edit emit no JS.

No new diagnostic codes: prop/attribute errors reuse E-WPX230 (type
mismatch/unknown prop) and E-WPX221 (unknown component name in
statement-call position falls out of existing name resolution).


---

## 9. CSS and asset pipeline (8.5, D-187/D-188)

Authors write CSS (and any other static assets) as ordinary project
files under `assets/`; WPX does not invent a CSS language in 8.5
(an in-language styling surface would be a separate reviewed decision).

### 9.1 Manifest declarations (D-187)

```toml
[assets]
styles = [
    { handle = "app", file = "assets/app.css", context = "frontend" },
]
scripts = [
    { handle = "app", file = "assets/app.js", context = "admin", deps = ["jquery"] },
]
```

- `context` ∈ `frontend` (default; `wp_enqueue_scripts`), `admin`
  (`admin_enqueue_scripts`), `editor` (`enqueue_block_editor_assets`).
- `handle` is a WordPress handle (`[a-z0-9_-]+`), unique per kind.
  `deps` defaults to `[]`. Scripts enqueue in the footer.
- Malformed entries are manifest errors (E-WPX244); a declared file
  that does not exist in the project is also E-WPX244 at load.
- `[assets]` is root-app only (like allowlists); library manifests'
  asset entries are ignored.

### 9.2 Pipeline (D-188)

At build, the project `assets/` tree is copied verbatim to
`dist/<slug>/assets/` **before** generated files are written, so
generated files (block editor scripts, `block.json`) win any collision.
Generated bootstrap registers one enqueue hook per used context:

```php
\add_action('wp_enqueue_scripts', '__wpx_enqueue_frontend');
function __wpx_enqueue_frontend(): void
{
    \wp_enqueue_style('app', \plugins_url('assets/app.css', __FILE__), [], '0.1.0');
    \wp_enqueue_script('app', \plugins_url('assets/app.js', __FILE__), ['jquery'], '0.1.0', true);
}
```

Version is the plugin version. With no `[assets]`, bootstrap output is
unchanged. `wpx package` includes copied assets automatically
(whole-tree zip, 6.7).

Block-scoped styles (`style` in block.json) are a candidate refinement;
8.5 enqueues at plugin level only.


---

## 10. Full-stack type integration (8.6, D-189/D-190)

8.1–8.5 ship JavaScript for the editor. 8.6 integrates the *types*:
the same WPIR types that drive PHP generation also drive TypeScript
declarations and a typed REST client, so a TS frontend and the WPX
backend cannot drift apart silently.

### 10.1 Type mapping (D-189)

| WPX type | TypeScript |
|---|---|
| `string`, `email`, `datetime`, `decimal` | `string` |
| `int` | `number` |
| `bool` | `boolean` |
| `T?` | `T \| null` |
| `list<T>` | `T[]` |
| `map<K, V>` | `Record<K, V>` |
| record | `{ field: T; … }` (inline object type) |
| model instance | the model interface (below) |
| `Result<T>` | `{ ok: true; value: T } \| { ok: false; error: WpxError }` |
| `void` | `void` |
| anything else (query/predicate/direction/unknown) | `unknown` |

Model interfaces land in `assets/api/types.d.ts` (one per model, fields
in declaration order), alongside `WpxError` and `WpxResult<T>`.

### 10.2 Typed REST client (D-190)

`assets/api/client.ts` (emitted when the program has endpoints) exports
one async function per endpoint:

- **Name:** `<method><PascalPath>` with `{param}` segments rendered
  `By<Param>` (`GET /students/{id}` → `getStudentsById`). Mechanical
  and deterministic; no verb smarts.
- **Arguments:** path parameters first (positional, `string`), then a
  single `args` object merging `params:` bindings (typed per D-189;
  optional when nullable or defaulted), pagination locals
  (`page?`/`per_page?`), and `validate` fields for mutating endpoints
  (required iff the constraint has `required`). No reacquiring of the
  `validated()` gate client-side — server remains authoritative.
- **Return type:** inferred from the endpoint body's `return`
  expressions: query → `Model[]` (paginated → envelope
  `{ items, page, per_page, total }`), `create`/`find_or_fail` →
  `Model`, `find` → `Model | null`, record literal → inline object
  type, instance-typed expression → its model. Multiple return shapes
  union; unrecognized shapes fall back to `unknown` (documented, never
  silently `any`).
- **Transport:** `fetch` against `<root><slug>/<api><path>` where root
  comes from `wpApiSettings.root`; `X-WP-Nonce` header from
  `wpApiSettings.nonce`; JSON body for mutating verbs; throws the
  parsed WP error body on `!res.ok`.

The `.ts` client is source for the author's frontend build (headless
or block-adjacent tooling) — WordPress itself never loads it. JS block
scripts (8.1–8.3) are unchanged.


---

## 11. Post-1.0 verification fixes (10.x)

Decided after the 10.1–10.5 verification round (see
`docs/validation.md`, `docs/security-audit.md`, `docs/feedback.md`).

- **D-191 (E-WPX271, warning).** A `permission: public` endpoint whose
  body returns a `find`/`find_or_fail`/`lock` result keyed by a path
  parameter, with no equality comparison anywhere in the body, warns:
  object-level authorization is the author's explicit job (3.4 §4.4).
  Capability-gated endpoints are *not* warned (editor-trusted surface
  is a policy choice the spec already documents).
- **D-192 (E-WPX272, warning).** A template element whose name contains
  an underscore and is not a declared component (and not a D-183
  inspector special) warns: bare call-shaped items are elements by
  design (D-74), so this almost always means a mistyped function call.
- **D-193.** `round(decimal_value, places: int)` intrinsic quantizing
  to `places` fractional digits (half-up, carried scale), addressing
  the Decimal scale-growth hazard measured in 7.8. Available in all
  contexts where conversions are; JS emission via a generated helper.
