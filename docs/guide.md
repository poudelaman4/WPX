# WPX User Guide

WPX compiles a typed, WordPress-shaped language down to plain PHP and
JavaScript — no runtime, no framework magic in the output. You write
the plugin (or library) in `.wpx` files; `wpx build` produces a normal
WordPress plugin directory you can zip, upload, and debug like any
hand-written code.

## 1. Install and quickstart

Build the compiler from source (Rust), then put the binary on your PATH:

```sh
cd wpx/compiler
cargo build --release
export PATH="$PWD/target/release:$PATH"
wpx --version
```

Scaffold, build, and package a starter plugin:

```sh
wpx new my-plugin
wpx build my-plugin
wpx package my-plugin        # writes dist/my-plugin.zip
```

Upload the zip in wp-admin (**Plugins → Add New → Upload**) or copy
`dist/my-plugin/` into `wp-content/plugins/`. Activation creates your
tables (via `dbDelta`) after the requirement gates pass.

## 2. Project layout

```text
my-plugin/
  wpx.toml            package manifest (kind, slug, deps, assets, build)
  wpx.lock            resolved dependency lock (commit this)
  plugin.wpx          app entry (plugin { header { … } … })
  src/                your modules (any layout you like)
  assets/             static files copied verbatim into the artifact
  libs/               optional WPX library packages (path dependencies)
  dist/               generated artifact (gitignored)
```

`wpx new` creates exactly this shape. Only `entry` in `wpx.toml` must
exist; everything else is convention.

### Manifest essentials

```toml
[package]
kind = "app"                  # or "library"
slug = "my-plugin"           # must match the header slug
version = "0.1.0"
entry = "plugin.wpx"

[dependencies]
"acme/student-core" = { path = "libs/student-core" }

[requires.plugins]           # runtime gates (see §7)
# woocommerce = ">=8.5"

[assets]                     # §6
styles = [
    { handle = "my-plugin", file = "assets/site.css", context = "frontend" },
]

[build]
output = "dist"
strict_capabilities = false  # true: unknown capabilities are errors
```

## 3. Language tour

### Header and models

```rust
plugin MyPlugin {
    header {
        name: "My Plugin"
        slug: "my-plugin"
        version: "0.1.0"
        requires: php ">=8.3", wordpress ">=6.5"
        api: version "v1"
    }

    model Item {
        storage: table
        table: "items"
        id: int { primary }
        name: string { validate: required string(2, 100) }
        ref_code: int? { index }
        created_at: datetime { auto: now }
    }
}
```

Table models get prepared CRUD (`find`, `find_or_fail`, `create`,
`save`, `lock`, `refresh`); `post_meta` models ride on posts of a
declared `postType`. Field options: `primary`, `default:`, `auto: now|uuid`,
`validate:` (endpoint and storage gates), `index`, `unique`
(`unique` is banned on `string`/`email` — E-WPX270).

Money math note: `decimal` arithmetic is exact string arithmetic and
multiplication *adds scales* — long `* decimal("1.01")` chains grow
digit strings and slow down quadratically (measured in
`docs/benchmarks.md`). Use `round(x, 2)` to quantize in chains, or
int-cents-style accumulation for hot paths.

### Endpoints

```rust
endpoint POST "/items" {
    permission: capability("edit_posts")
    csrf: core
    params: { qty: int = 0 }
    sanitize {
        name: trim.strip_tags
    }
    validate {
        name: required string(2, 100)
    }
    return Item.create({ name: validated().name, qty: qty })
}
```

`permission:` is required (E-WPX201) and never waived by `public` for
CSRF purposes; mutating verbs require `csrf:` (E-WPX215). `input()`
flowing into a model write without `validated()` is E-WPX212 — the
checker tracks it through variables and function calls. List endpoints
declare `paginate:`; returns may be values, models, queries, records,
or `failure("code", "msg")` (mapped to HTTP status: `not_found`→404,
`validation_failed`→400, `db_error`→500, else 400).

### Hooks, filters, post types, taxonomies

```rust
hook save_post(post_id: int) {
    priority: 5
    // …
}
```

Optional leading `priority:` (default 10). `postType "slug" { … }` and
`taxonomy "slug" { for: ["post-type"], … }` register on `init` 9.

### Templates, admin pages, blocks, components

Markup is always a `template { … }` — escaping is by output context
(text→`esc_html`, attribute→`esc_attr`, URL attributes→`esc_url`), and
`raw(...)` is the warned opt-out (E-WPX264). One gotcha: a bare
`name(args)` child parses as an *element*, not a call — compute values
with `let` before the template, or invoke a `component` (below).

```rust
component student_badge(student: Student, level: string) {
    return template { span(class: "badge") { student.name } }
}

admin_page "students" {
    title: "Students"
    permission: capability("edit_posts")
    content {
        table of Student.all().limit(50) as s
        columns { td { student_badge(student: s, level: "gold") } }
    }
}

block "my-plugin/card" {
    permission: public
    title: "Card"
    attributes { heading: string = "" }
    render(attributes) { return template { h2 { attributes.heading } } }
    edit(attributes, set_attributes) {
        return template {
            div {
                h2 { attributes.heading }
                inspector_controls {
                    text_control(label: "Heading", value: attributes.heading,
                        on_change: set_attributes("heading", attributes.heading))
                }
            }
        }
    }
}
```

Blocks generate `block.json` + an editor script; `edit` compiles to
plain-ESM `createElement` JavaScript (no build step). `use_state(v)`
with `.value`/`.set()` and `on_*` handler attributes work in edits.
Attribute defaults are scalar literals only (no list/record defaults
in 8.x). Full-stack: every build also emits `assets/api/types.d.ts`
(model interfaces) and a typed REST client `assets/api/client.ts`.

## 4. CLI reference

| Command | What it does |
|---|---|
| `wpx build [DIR]` | compile to `dist/<slug>/` |
| `wpx check [DIR]` | resolve + type-check only (fast; CI/LSP path) |
| `wpx package [DIR]` | build + deterministic `dist/<slug>.zip` |
| `wpx new <DIR>` | scaffold a starter project (`--slug`, `--force`) |
| `wpx watch [DIR]` | rebuild on source change until interrupted |
| `wpx test [DIR]` | check + build + `php -l`/`node --check` gate |
| `wpx analyze [DIR]` | static query analysis (callsites, N+1 findings) |
| `wpx map <file.php> <line>` | resolve a generated line to WPX source |
| `wpx lsp` | language server over stdio (used by the VS Code extension) |
| `wpx clean` | uninstall the plugin from a WP site (`--with-db` also drops its tables) |
| `wpx pack` / `wpx add` | library bundles / dependency insertion (§8) |

Common flags: `--project DIR`, `--format json` (or `--json`),
`--update-lock`, `--no-write`. Exit codes: **0** success · **1**
diagnostics contained errors · **2** usage/IO failure.

## 5. Tooling

- **VS Code extension** (`editors/vscode/`): highlighting, Build/Check
  commands, and LSP diagnostics/completion via `wpx lsp`.
- **Watch:** `wpx watch` rebuilds on any source change.
- **Gate:** `wpx test` is a build-verification suite (check + build +
  lint), not a unit-test framework.
- **Debugging:** builds emit standard v3 source maps; see
  `editors/vscode/README.md` for an Xdebug launch configuration.
- **Performance:** `wpx analyze` reports per-function DB callsites and
  loop-nested (N+1) findings; `docs/performance.md` and
  `docs/benchmarks.md` carry the measured characteristics.

## 6. Assets

Files under `assets/` are copied verbatim into the artifact
(generated files win collisions). Declare enqueues in `wpx.toml`
(see §2): contexts are `frontend`, `admin`, and `editor`; scripts
load in the footer; version stamps use the plugin version.

### Admin footer credit

Every admin screen (including custom post type screens) ends with
core's "Thank you for creating with WordPress • Version x.y" footer.
Replace or hide it from the manifest:

```toml
[admin]
footer_text = "Built with WPX"   # empty string hides the credit
footer_version = ""              # empty string hides the version segment
```

Generated bootstrap adds the corresponding `admin_footer_text` /
`update_footer` filters (only for fields you declare). The footer's
gray color is core CSS — restyle via an admin-context asset (§6):

```toml
[assets]
styles = [
    { handle = "app-admin", file = "assets/admin.css", context = "admin" },
]
```

```css
#footer-thankyou, #footer-upgrade { color: #50575e; }
```

## 7. Runtime gates and troubleshooting

Projects declaring `[requires.plugins]` generate a `Requires Plugins:`
header plus activation/load guards: a missing, inactive, or
version-mismatched plugin blocks activation (E-WPX247) and makes the
plugin inert-with-notice at load instead of fatal. Multisite
activation is refused by design.

| Symptom | Likely code | Fix |
|---|---|---|
| `wpx.lock` mismatch after editing deps | E-WPX243 | `wpx build --update-lock` |
| Endpoint/admin lacks permission | E-WPX201 | add `permission:` |
| Mutating endpoint without CSRF | E-WPX215 | add `csrf:` |
| Raw `input()` reaching a write | E-WPX212 | route through `validate` + `validated()` |
| Unknown capability warning | E-WPX210 | plugin-granted cap, or a typo; `strict_capabilities` escalates |
| Slug/header mismatch | E-WPX244 | align `wpx.toml` `[package]` with `header {}` |
| Type mismatch | E-WPX230 | read the hint span; literals need expected types |


## 8. Cleaning up a site

`wpx clean` removes the installed plugin from a WordPress site:

```sh
wpx clean --project . --wp /path/to/wordpress            # plugin only (tables remain)
wpx clean --project . --wp /path/to/wordpress --with-db  # plugin + drop its tables
wpx clean --project . --wp /path/to/wordpress --dry-run  # print the plan only
```

It deactivates, uninstalls, and (with `--with-db`) drops the tables
named by your table models. The WP root is found by searching upward
from the project for `wp-config.php` when `--wp` is omitted; `wp`
(WP-CLI) must be on your `PATH`. On LocalWP sites, system WP-CLI also
needs Local's MySQL socket (`-d mysqli.default_socket=…`), typically
via a small `wp` shim (see `docs/validation.md`).

Plugins can also self-clean: `drop_on_uninstall: true` in the header
makes the generated uninstall hook drop table-model tables on any
uninstall path.

## 9. Packaging libraries and the ecosystem

Libraries are packaged with `wpx pack` (in a library project):

```sh
wpx pack libs/my-lib     # dist/my-lib-0.1.0.zip (manifest + sources + README)
```

Consumers add dependencies with `wpx add`:

```sh
wpx add --project . ../my-lib
wpx add --project . https://example.com/acme/lib.git --tag v1.2.0
```

`wpx add` inserts the dependency into `[dependencies]` (path deps are
stored project-relative; git deps require an exact `--tag` pin — there
is no semver registry in 1.0) and refreshes `wpx.lock`. Duplicate ids
are rejected.

A future hosted registry can sit on top of the same primitives: the
index format is a plain JSON document (`tools/registry-example/index.json`
shows the shape: package id, slug, version, source). 1.0 ships the
mechanism (pack/add/lock), not a hosted index — see
`docs/feedback.md` for the current ecosystem notes.
