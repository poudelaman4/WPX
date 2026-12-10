# WPX Security Audit (Phase 10.3)

Adversarial review of generated code and checker enforcement, executed
against the live test site (WP 7.2 / PHP 8.5, `wpx-tests.local`) plus
compile-time bypass probes. Findings are ordered by severity; fixed
items name the regression test that pins them.

## Live-fire results (all pass)

| Attack | Result |
|---|---|
| SQL injection via endpoint values (`'; DROP TABLE …`) | Stored literally; table intact (bound parameters throughout) |
| XSS payload in stored name | Sanitizer strips tags on write; output escaped on render |
| Mass assignment (`id=999`, `created_at` override in POST body) | Ignored; auto-assigned id and server timestamps win |
| Unauthenticated REST access | `401 rest_forbidden` |
| Subscriber-level user | `403` (capability `edit_posts` not held) |
| Cookie-auth POST without nonce | Rejected; same POST with valid `X-WP-Nonce` succeeds |
| `javascript:` URL in block attribute | Neutralized to empty `href` by `esc_url` |

## Compile-time bypass probes (all blocked)

Taint (E-WPX212) held under: let-variable flow, record-variable flow,
field assignment into instances followed by `save()`, inter-procedural
calls (`store(input())`), match-subject flow, list-element flow,
reassignment cleansing order (either direction), and record mutation
after `validated()` (`v.name = input()` then `create(v)`). `input()`
outside endpoints is E-WPX221. `use_state` outside `edit` is E-WPX221.

## Findings fixed in this audit

1. **Composer dependencies were recorded but never installed.**
   A manifest could declare `{ version = … }` deps and the build would
   succeed while shipping an artifact with no vendor code — silently
   broken at runtime. Fixed: declaring composer deps without
   `vendor/autoload.php` present is now a load error (E-WPX244), and
   an installed `vendor/` tree is copied into the artifact and
   required from the bootstrap. Regression:
   `composer_deps_require_installed_vendor`.
   *Update (post-1.0 verification round): PSR-4 prefix rewriting is
   now implemented during vendor copy (namespace/use declarations,
   fully-qualified references, autoload map keys, and a regenerated
   `prefixLengthsPsr4` block in `autoload_static.php`); verified
   against a real `psr/log` install. `composer audit` invocation
   remains deferred.*
2. **Nullable columns bound through placeholders stored `0` instead
   of NULL** (wpdb `%d` semantics), defeating unique-nullable columns.
   Fixed with dynamic create column lists / explicit `NULL` assigns in
   save (found via L3 in 10.1, regression-pinned by corpus goldens).
3. **Nullable hydration cast** `(int)(null) ?? null` never yields null;
   fixed to a ternary check in `cast_code` (10.1).

## Verified sound (no change needed)

- Permission/CSRF declarations (E-WPX201/215/266), capability
  double-check on admin pages, block permission + attribute guards.
- E-WPX258 library `unsafe php` heuristic fires on registration-shaped
  blocks in libraries (verified live: lock-drift E-WPX243 also fires
  correctly when the library changes).
- Lock integrity (E-WPX243) on library content change.
- Template contexts (`esc_html`/`esc_attr`/`esc_url`, `raw()` warned,
  script/style/`on*` rejected in PHP templates).

## Known limitations (documented, not hidden)

- Predicates comparing a nullable field to a *null variable*:
  fixed post-1.0 with branch-matched params (see validation log);
  literal-null comparisons compile to `IS NULL`.
- Taint analysis is intra- + summary-inter-procedural; field-sensitive
  record taint (one tainted field poisons the whole record variable)
  can over-flag, never under-flag.
- Per-object (IDOR) authorization: a scoped warning (E-WPX271)
  covers `public` endpoints returning by-path-param finds; capability
  endpoints remain the documented policy surface (3.4 §4.4).
- `composer audit` invocation deferred (finding 1); namespace
  rewriting implemented post-1.0 (see finding 1 update).
