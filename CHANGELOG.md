# Changelog

All notable changes to WPX are documented here. This project follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) in spirit:
sections are **Added / Changed / Fixed / Known limitations**.

## [Unreleased]

### Added

- Manifest `[admin]` footer customization (`footer_text` /
  `footer_version`) generating `admin_footer_text` / `update_footer`
  filters — replace or hide the core admin footer credit and version
  segment on every screen, including custom post types.
- `wpx clean`: uninstall the plugin from a WordPress site, with
  `--with-db` to also drop its tables (plugin-only default).

## [1.0.0] — 2026-12-10

First stable release. WPX compiles `.wpx` programs to plain PHP and
JavaScript WordPress plugins — no runtime, no framework in the output.

### Added

- **Language & compiler** (Phases 2–5): lexer/parser/AST, module
  resolution with package kinds (app/library), a typed checker
  (3.3 type rules), WPIR lowering, and direct PHP generation with
  vendored `Result`/`Decimal`/`Util`/`Query` helpers.
- **WordPress integration** (Phase 6): `wpx.toml` manifest + lockfile,
  deterministic `dist/<slug>/` builds, the `wpx package` zip step,
  `Requires Plugins:` header with activation/load gates, endpoints
  with the full security pipeline (permission, CSRF, sanitize,
  collect-all validate), hooks/filters with optional `priority:`,
  post types & taxonomies, models with secondary indexes, admin
  pages/templates, and blocks (PHP render half).
- **Security & performance engineering** (Phase 7): context-aware
  escaping (`esc_*` by output position, `raw()` warned), taint
  analysis for mass-assignment (E-WPX212, intra- + inter-procedural),
  `strict_capabilities`, static query analysis (`wpx analyze`),
  WPIR dead-code elimination + constant folding, and a maintained
  benchmark suite (`tools/bench/`).
- **Frontend** (Phase 8): block `edit` halves compiling to plain-ESM
  `createElement` JavaScript, pure-function and component JS
  compilation, `use_state`, inspector controls with `set_attributes`,
  generated `block.json`, template components with typed props,
  CSS/asset pipeline (`[assets]` manifest + enqueue generation),
  and full-stack TypeScript types + a typed REST client generated
  from endpoint declarations.
- **Developer experience** (Phase 9): hardened CLI (contract exit
  codes, check fast-path), `wpx new` scaffolding, VS Code extension
  (grammar + language config + commands), `wpx lsp` language server
  (pipeline diagnostics + completions), source maps (index +
  standard v3 `.php.map`) with `wpx map` lookup, `wpx watch`, and
  the `wpx test` compile-and-lint gate.
- **Docs site**: author guide (`docs/guide.md`) and a generated
  14-page static site (`tools/make_docs_site.py`).
- **Package ecosystem** (10.7): `wpx pack` for library bundles,
  `wpx add` for path/git dependencies with lock refresh, a documented
  registry-index format with example (`tools/registry-example/`),
  and community scaffolding (CONTRIBUTING/SECURITY/issue templates).

### Fixed (found by executing on real WordPress, Phase 10)

- Select-projection rows bypassed field casts; nullable writes bound
  `null` as `0` under `%d` (violating unique-nullable columns);
  nullable hydration cast could never yield `null`.
- Composer dependencies were recorded but never installed — builds
  now fail loudly without `vendor/`, and copy+require it when present.
- `wpx check` fast path skipped header-matrix/manifest diagnostics
  (E-WPX267 floor enforcement restored).

### Verification fixes (post-1.0)

- `round(decimal, places)` intrinsic; variable-null predicate
  comparisons bind branch-correct params; vendor PSR-4 prefix
  rewriting (incl. regenerated `autoload_static.php` length buckets);
  JS source maps; LSP instance-member completion.
- New warnings: E-WPX271 (public-endpoint IDOR heuristic), E-WPX272
  (unknown underscore template elements).

### Known limitations

- Executed compatibility cells: PHP 8.5 × WP 7.2 and WP 6.5 (plus
  8.2 lint). PHP 8.3/8.4 and WP 6.6–7.1 are **not** claimed.
- `Decimal` multiplication adds scales; long chains degrade
  (`docs/benchmarks.md`).
- No query-result caching or inlining (semantics/deferrals documented
  in `docs/performance.md`).
- IDOR/object-level authorization analysis and a value-binding form
  for text-control handlers need reviewed decisions (`docs/feedback.md`).
- Vendor namespace rewriting (Strauss-style) not implemented; vendor
  loads under original namespaces.

### Verification

274 workspace tests (unit + corpus L1/L2 goldens + CLI/LSP
integration), executed end-to-end on WordPress 7.2 and 6.5
(`docs/validation.md`), security-audited live (`docs/security-audit.md`),
benchmarked against native equivalents (`docs/benchmarks.md`).
