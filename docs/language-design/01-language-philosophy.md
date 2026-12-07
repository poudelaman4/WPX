# WPX Language Design — 2.1 Language Philosophy

**Version:** 0.1 (Draft for Approval)
**Phase:** 2 — Language Research & Design
**Status:** 🔨 Draft
**Resolves:** D-01 (syntax direction — recommendation)

> This document establishes the philosophical foundation all later syntax and semantic decisions must follow. If a later design choice contradicts this document, either the choice or this document must change — explicitly.

---

## 1. Design Tension: The Three Audiences

WPX must serve three audiences simultaneously. Every philosophy decision is a negotiated balance among them:

| Audience | Value they optimize for | Fear |
|----------|------------------------|------|
| Beginner ("Plugin Builder") | Readability, fewer concepts, safe defaults | "I don't understand what this symbol means" |
| Professional ("Agency Dev") | Consistency, predictability, speed | "The language does surprising things" |
| Advanced ("Full-Stack Builder") | Power, escape hatches, zero ceilings | "The language is a toy / I'm trapped" |

**Philosophy #0 — No audience is sacrificed.** When interests conflict, we favor *clarity without removing power*: advanced capabilities must exist, but simple things must stay simple.

---

## 2. Declarative vs. Imperative

### Decision: **Hybrid — "declarative where WordPress is declarative, imperative where logic is imperative."**

WordPress itself has two natures, and WPX mirrors them:

| WordPress reality | WPX style | Example constructs |
|-------------------|-----------|--------------------|
| "What" registrations (CPT, REST route, hook, admin page, model) | **Declarative** | `model`, `endpoint`, `postType`, `adminPage`, `hook` |
| "How" business logic (conditions, loops, algorithms, orchestration) | **Imperative** | `fn`, `if/else`, `for/while`, classes |

### Rationale

- Registering 5 things in WordPress is 5 *declarations* — forcing imperative registration code is exactly the boilerplate WPX exists to remove.
- Business logic written in a forced-declarative style becomes unreadable and limited (the "toy language" trap).
- This maps directly to the compilation model: declarative blocks become **generation directives** in WPIR; imperative code becomes **transliterated** PHP.

### Consequence for the language

> **Rule D-1:** A WPX program is a *sequence of declarations and function definitions at the top level*. Execution flow lives inside functions. Top-level imperative statements are a compile error (except configuration expressions).

This keeps the "shape" of every WPX file predictable — a property beginners benefit from and professionals appreciate.

---

## 3. Beginner-Friendly vs. Advanced Syntax

### Decision: **Progressive disclosure — one obvious way for the simple case; explicit opt-in for power.**

| Principle | Meaning | Example |
|-----------|---------|---------|
| **Common case = short** | The 80% task should need the fewest tokens | `model Student { ... }` |
| **Power = explicit** | Advanced/unsafe features must *look* different so readers know | `unsafe { php.call(...) }` vs. plain calls |
| **No hidden magic** | Nothing happens that a reader can't predict from the source | No implicit coercion, no auto-global injection without syntax showing it |
| **Errors teach** | Diagnostics explain the fix, not just the failure | "Did you mean `escape.html(value)`?" |

### The "regex test"

A beginner should read this and roughly understand it:

```
model Student {
    name: string
    email: email
}

endpoint getStudents requires "read" {
    return Student.all()
}
```

A professional should see: a model with a validated email type, and a REST endpoint gated by the `read` capability — without reading a manual.

### Advanced escape hatches must be visible

```
unsafe php {
    global $wpdb;
    $wpdb->query($raw);
}
```

**Rule A-1:** Anything WPX cannot verify (raw PHP, untyped JS, direct SQL) is wrapped in visibly-marked syntax that the compiler flags in diagnostics and in generated-code comments.

---

## 4. Consistency and Readability

### 4.1 Lexical philosophy

| Rule | Statement |
|------|-----------|
| **Rule C-1 — One keyword, one meaning** | `hook` never means two different things. If a concept needs a new meaning, it gets a new word. |
| **Rule C-2 — No sigil overload** | PHP overloads `$`, `->`, `::`, `&`. WPX uses at most one sigil for variables (proposal: `$` for familiarity, or none — see §6). |
| **Rule C-3 — Blocks use braces** | Consistent with C-family/PHP/JS/TS/Rust — zero learning cost for the target audience. |
| **Rule C-4 — Types are annotations, never runtime** | `name: string` — types appear after `:`, matching TS/Rust, familiar to anyone in the ecosystem. |
| **Rule C-5 — Naming carries no hidden meaning** | No `$` prefix for locals-vs-globals distinctions, no Hungarian notation requirements. Scope is lexical. |

### 4.2 Structural readability

- **Maximize verticality:** declarations are line-oriented (one field per line), like the `model` example.
- **Sentence-like keywords:** prefer `requires`, `returns`, `where` over symbolic operators where meaning benefits.
- **Uniform declaration order:** `name` → `type` → modifiers, everywhere (fields, params, return types).
- **Formatting is the compiler's business:** a canonical formatter (`wpx fmt`) removes style debates entirely (Phase 9).

### 4.3 Deliberate familiarity (the "two-second rule")

> Any construct that looks like PHP, JS, or TS **must behave** like PHP, JS, or TS (within WPX's type system). Familiarity that lies is worse than unfamiliarity.

If WPX uses `if (x) { }`, it must not silently treat `0` as truthy differently than PHP does *without documenting it*. Where we deviate (e.g., strict truthiness), the deviation is documented as a **named difference** in the spec, not buried.

---

## 5. Safety Philosophy (language-level)

| Principle | Statement |
|-----------|-----------|
| **Rule S-1 — Safe by default, escape by syntax** | Escaping, prepared queries, capability checks are ON by default in generated code; disabling them is *visible syntax*, not a config flag buried in a file. |
| **Rule S-2 — Validation ≠ Sanitization ≠ Escaping ≠ Authorization ≠ CSRF** | These are five distinct operations with five distinct syntax/API surfaces. The language never conflates them. |
| **Rule S-3 — The compiler never lies about what it can't prove** | At native-interop boundaries WPX emits *warnings*, not false "secure" guarantees. |
| **Rule S-4 — Generated code is auditable** | Output PHP must be human-readable, with comments mapping back to `.wpx` source lines. |

---

## 6. Open Sub-Questions for 2.2 (Syntax Design)

These are *consequences* of this philosophy to resolve next milestone:

| # | Question | Leaning (from philosophy) |
|---|----------|---------------------------|
| Q1 | Variables: `$name` (PHP-like) or `name` (Rust/TS-like)? | Lean `$name` for PHP-audience familiarity — **decide in 2.2 with examples** |
| Q2 | Function declaration: `fn` (Rust) vs `function` (PHP/JS)? | Lean `fn` for brevity; `function` still parseable as synonym? — **decide in 2.2** |
| `Q3` | Endpoints/models: keyword-block syntax shown above vs. attribute/annotation style (`#[Endpoint]`)? | Lean keyword-block (more readable to beginners) |
| Q4 | Strict truthiness (JS-style `if (x)`) or PHP-style loose truthiness? | Lean strict — Rule C-2/C-4 favor predictability; must be a *named difference* |
| Q5 | How much indentation freedom? | Braces mandatory (Rule C-3) — no significant whitespace |

---

## 7. Philosophy Summary (the poster)

```
WPX LANGUAGE PHILOSOPHY
─────────────────────────────────────────────────
0. No audience sacrificed.
1. Declarative where WPX generates; imperative where logic lives.
2. Common case = short. Power = explicit and visibly marked.
3. One keyword, one meaning. Familiarity must not lie.
4. Safe by default; escaping the safety model is visible syntax.
5. The compiler never claims to prove what it cannot.
6. Generated code is for humans to read too.
─────────────────────────────────────────────────
```

---

## 8. Acceptance Criteria — 2.1

- [x] Declarative/imperative position defined with rationale
- [x] Beginner/advanced balance defined (progressive disclosure)
- [x] Consistency rules (C-1…C-5) enumerated
- [x] Safety rules (S-1…S-4) enumerated
- [x] D-01 direction: **hybrid syntax**, PHP-familiar surface with declarative blocks
- [ ] Approved by project owner → unblocks 2.2 Syntax Design

---

*Next: `2.2-syntax-design.md` — variables, functions, classes, models, endpoints, hooks, error handling, resolving Q1–Q5 with concrete examples.*

*See also: [../../BLUEPRINT.md](../../BLUEPRINT.md) · [../../ROADMAP.md](../../ROADMAP.md) · [../../PROGRESS.md](../../PROGRESS.md)*
