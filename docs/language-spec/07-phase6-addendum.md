# WPX Phase 6 Addendum — Project Surface

**Status:** **Approved** (Dec 10 2026, owner approval) — part of v0.1 as an additive
amendment; implemented in milestones 6.2 (D-171), 6.3 (D-172), 6.4 (D-173/D-174).
**Owner milestone:** Phase 6 — WordPress Integration (6.2, 6.3, 6.4)
**Depends on:** `01`–`06` (approved v0.1), `docs/language-design/03-syntax-design.md` §8

These three surfaces were explicitly deferred to Phase 6 by the approved
specification but were never given syntax. Each is additive: sources that do
not use it compile unchanged, and no existing diagnostic changes meaning.

| Decision | Topic | Surface change |
|---|---|---|
| **D-171** | Hook/filter priority | One optional body metadata line `priority: INT` |
| **D-172** | Custom taxonomies | New `taxonomy "slug" { … }` declaration |
| **D-173** | Model indexes | New `index` / `unique` model-field flags |
| **D-174** | Error allocation | E-WPX269 (taxonomy), E-WPX270 (index) |

---

## 1. Hook and Filter Priority (D-171)

**Problem.** 3.2 §11 and 3.5 §3 fix priority `10` and defer configurable priority
to 6.2. Accepted-args stay derived from the declared parameter count; that part is
already expressible (declare fewer parameters) and is **not** made configurable.

**Grammar (amends 01 §5.5).** A single optional `priority` line is allowed at the
start of a hook/filter body; `priority` is contextual, like `permission` in an
endpoint body.

```ebnf
hook_decl   = "hook", IDENT, [ "(", [ param_list ], ")" ], "{", { nl },
              [ priority_entry, { nl } ],
              [ statement, { nl, statement } ], { nl }, "}" ;
filter_decl = "filter", IDENT, [ "(", [ param_list ], ")" ], ":", type, "{", { nl },
              [ priority_entry, { nl } ],
              [ statement, { nl, statement } ], { nl }, "}" ;
priority_entry = "priority", ":", INT ;
```

```wpx
hook save_post(post_id: int) {
    priority: 5
    …
}

filter the_title(title: string, post_id: int): string {
    priority: 20
    return title
}
```

**Semantics.**

- Absent `priority` means `10` (unchanged default).
- Any integer literal is accepted (PHP priorities are signed integers); no range
  check is imposed.
- `priority` must be the first item in the body. A second `priority:` line is a
  syntax error (`E-WPX100`) because it is not a statement.
- Accepted-args remain `number of declared parameters`. There is no
  `accepted_args` override in v0.1.
- Hooks/filters remain forbidden in libraries (`E-WPX250`); priority does not
  change that.
- Priority is registration-only; it has no effect on the body or on evaluation
  order inside the callback.

**Generation (amends 05 §3/§11).** The third argument of `add_action` /
`add_filter` is the declared priority (or `10`); the fourth is the declared arity:

```php
\add_action('save_post', '\Ns\__wpx_hook_save_post', 5, 1);
\add_filter('the_title', '\Ns\__wpx_filter_the_title', 20, 2);
```

---

## 2. Custom Taxonomies (D-172)

**Problem.** 6.3 covers custom post types **and taxonomies**, but 3.1 has no
taxonomy production and libraries cannot register one. This section adds the
declaration only; it deliberately adds no typed term API.

**Grammar (amends 01 §5.5).**

```ebnf
taxonomy_decl  = "taxonomy", STRING, "{", { nl }, [ taxonomy_entry,
                 { meta_sep, taxonomy_entry }, [ "," ] ], { nl }, "}" ;
taxonomy_entry = "for", ":", list_lit
               | "label", ":", STRING
               | "public", ":", bool
               | "hierarchical", ":", bool
               | "show_ui", ":", bool
               | "show_in_rest", ":", bool
               | "rest_base", ":", STRING ;
```

```wpx
postType "book" {
    label: "Books"
    public: true
    show_in_rest: true
    rest_base: "books"
}

taxonomy "genre" {
    for: ["book"]
    label: "Genres"
    hierarchical: true
    public: true
    show_ui: true
    show_in_rest: true
    rest_base: "genres"
}
```

**Semantics.**

- The declaration slug is the first `STRING`; it must be a non-empty WordPress
  taxonomy key (`[a-z0-9_-]`, at most 32 characters) — otherwise **E-WPX269**.
- `for` is required and must be a non-empty list of unique post-type slugs.
  Targets need not be declared in the build: taxonomies may attach to post types
  owned by WordPress or another plugin.
- Each entry may appear at most once; an unknown key or duplicate entry is
  **E-WPX269**. Omitted booleans use WordPress defaults (the key is not emitted).
- `label` is emitted as `label`; WPX does not synthesize singular/plural labels
  in v0.1.
- `taxonomy` is a **registrable construct**: it is forbidden in libraries
  (extend **E-WPX250**), a bare import registers it (named import ⇒ E-WPX248),
  and its slug participates in the artifact-global uniqueness check
  (**E-WPX251**) alongside post types, tables, blocks, REST paths, and admin
  slugs.
- Registration attaches to `init` at priority `9`, after post types and before
  blocks, in import order. It is gated by the 3.6 requirement check like every
  other registration.
- Uninstall never deletes taxonomy terms or term relationships, including when
  the root header sets `drop_on_uninstall: true`: terms are WordPress content,
  matching the `post_meta` rule (05 §10.2).
- **No typed term API in v0.1.** Term CRUD and assignment use native WordPress
  functions (`wp_set_object_terms`, `get_terms`, …) through the documented native
  boundary/allowlist. Taxonomy-aware `Query` filters and term models are
  deferred beyond v0.1.

**Generation.** `register_taxonomy('<slug>', ['<post-type>', …], [ … ])` with only
the declared keys; attached to the existing priority-9 `init` callback after
`register_post_type` calls.

---

## 3. Model Indexes (D-173)

**Problem.** 6.4 owns the deferred index declaration (3.5 §16): v0.1 emits only
the primary key, so every non-primary lookup is a table scan. This section adds
single-column indexes only.

**Grammar (amends 01 §5.4).** Two bare field options:

```ebnf
field_option = "primary" | "index" | "unique"
             | "default", ":", literal
             | "auto", ":", ( "now" | "uuid" )
             | "validate", ":", constraint ;
```

```wpx
model Student {
    storage: table
    table: "students"
    id: int { primary }
    student_number: int { unique }
    status: string { index }
    email: email { index }
    created_at: datetime
}
```

**Semantics.**

- `index` adds one non-unique secondary index on the field; `unique` adds a
  unique index. Both are single-column; composite indexes are out of scope.
- If `primary` is combined with `index` or `unique`, the declaration is
  redundant — **E-WPX270**.
- `unique` on a `string`/`email` field is **E-WPX270**: those map to `LONGTEXT`,
  and a MySQL prefix unique index enforces uniqueness on the prefix only, which
  is not uniqueness. `unique` is limited to `int`, `decimal`, `datetime`, and
  `bool`.
- `index` is allowed on every scalar field. For `string`/`email` (LONGTEXT) the
  generated DDL uses a 191-character prefix index; other types index the whole
  column.
- `index`/`unique` are table-model options. On a `storage: post_meta` model they
  are **E-WPX270** (post meta uses WordPress's own keyed storage).
- Index names are deterministic: `idx_<table>_<field>` or
  `uniq_<table>_<field>`, lowercased with non-`[a-z0-9_]` replaced by `_`; if
  longer than 64 bytes, truncate to 55 bytes and append `_` plus the first 8 hex
  characters of the SHA-256 of the full name.
- The index is part of `dbDelta` DDL, not a separate statement, so activation
  remains idempotent. `dbDelta` may add a missing index but will not remove one
  after the declaration is deleted; index removal is a migration concern
  (out of scope here).

**Generation.** Inline DDL inside the existing `CREATE TABLE`:

```sql
KEY idx_students_status (status),
KEY idx_students_email (email(191)),
UNIQUE KEY uniq_students_student_number (student_number)
```

---

## 4. Error Allocation (D-174)

| Code | Meaning | Phase |
|---|---|---|
| **E-WPX269** | invalid taxonomy declaration (bad slug, missing/empty/duplicate `for`, unknown or duplicate entry) | check |
| **E-WPX270** | invalid index declaration (`unique` on `string`/`email`, `primary` with `index`/`unique`, index on `post_meta`) | check |

Additions to existing checks: **E-WPX250** covers `taxonomy` in a library;
**E-WPX251** covers duplicate taxonomy slugs. E-WPX269/E-WPX270 are allocated
here and take effect only when this addendum is approved.

---

## 5. Acceptance

- [ ] Grammar/parser round-trips: hook and filter with and without `priority`;
      taxonomy with every entry; fields with `index`/`unique`.
- [ ] Checker: E-WPX250/251/269/270 fixtures, including legal defaults.
- [ ] Generation: priority argument, post-type-then-taxonomy `init` order,
      prefix vs full-column index DDL, deterministic long-name truncation.
- [ ] `examples/student-manager` exercises a prioritized hook, a taxonomy on a
      post type, and at least one indexed and one unique field; generated PHP and
      SQL are inspected and PHP-linted.
- [ ] `05-compilation-rules.md` registration table and `02-semantics.md` §11 are
      updated to point at this addendum; snapshots re-blessed after review.

---

## 6. Out of Scope

Accepted-args overrides, attributes/annotations syntax, composite or expression
indexes, index removal/migrations, typed term APIs and term models, taxonomy
queries in `Query`, taxonomy admin columns, rewrite/capability options, and
multisite behavior.
