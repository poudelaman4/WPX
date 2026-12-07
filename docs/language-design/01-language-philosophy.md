# WPX Language Design — 2.1 Language Philosophy

**Version:** 0.2 (Revised after external review)
**Phase:** 2 — Language Research & Design
**Status:** 🔨 Draft v0.2
**Supersedes:** v0.1 (lexical-rules-first approach)

> **What changed in v0.2:** v0.1 read like a compiler design document. This revision puts **developer experience first**, adopts the review's five character traits, and defers all individual keyword decisions (`$name`, `fn`, etc.) until they can be judged on *complete, real-world examples* — not isolated tokens.

---

## 1. How WPX Should Feel

# Natural · Structured · Powerful · Predictable · Familiar

| Trait | Meaning in WPX |
|-------|----------------|
| **Natural** | Code communicates its purpose clearly. A developer reads WPX almost like instructions describing what their WordPress application should do. |
| **Structured** | Similar operations follow consistent patterns. If endpoints are declared one way, every endpoint is declared that way. |
| **Powerful** | Developers have full control when they need it — native PHP, JS, React, and WordPress APIs are always reachable. |
| **Predictable** | No hidden behavior and no surprising automatic operations. What you read is what runs. |
| **Familiar** | Borrow good ideas from existing languages without blindly copying their syntax. |

---

## 2. The Reader-First Principle

> **A developer should be able to read WPX code almost like instructions describing what their WordPress application should do.**

Illustrative (not final) — from the review:

```
plugin StudentManager {

    model Student {
        name: string
        email: email
        balance: decimal
    }

    endpoint GET "/students" {
        permission: capability("read")

        return Student.all()
    }

    hook init {
        registerPostType("student")
    }
}
```

A reader sees: **the plugin → its data → its API → its access control → its WordPress wiring** — without knowing any compiler internals.

### The design test for every future syntax proposal

> Show the complete example of a real WordPress task. If a newcomer can't describe what the code *does* within two seconds of reading it, the syntax fails — regardless of how easy it is to compile.

**The compiler adapts to the language design, not the other way around.**

---

## 3. Design Priorities (ranked)

When priorities conflict, higher wins:

| # | Priority | Rationale |
|---|----------|-----------|
| 1 | **Readability & comprehension** | Design around what is easiest to read, understand, maintain, and extend |
| 2 | **Consistency** | One consistent default pattern per category of task |
| 3 | **Safety** | Secure by default; opting out must be visible |
| 4 | **Predictability** | No implicit behavior a reader can't infer from the source |
| 5 | **Performance** | Zero unnecessary runtime overhead |
| 6 | ~~Compilability ease~~ | **Explicitly last** — a convenient constraint, never a design driver |

---

## 4. What We Keep from v0.1 (unchanged foundations)

These decisions survived review and are now locked:

| # | Foundation |
|---|------------|
| 1 | **Hybrid declarative + imperative** — declarations for what WordPress registers; imperative code for logic |
| 2 | **Simple syntax for common WordPress tasks** (Level 1) |
| 3 | **Advanced developers can use native PHP and JavaScript** (Level 3 — never trapped) |
| 4 | **Security by default** — escaping, capability checks, prepared queries ON; disabling is visible syntax |
| 5 | **No unnecessary runtime overhead** — generated code benchmarks against native PHP/JS |
| 6 | **Generated code must be readable** — output PHP is for humans to audit |
| 7 | **No hidden magic** — nothing happens that the source doesn't suggest |

---

## 5. What Changed from v0.1

| v0.1 approach | v0.2 approach |
|---------------|---------------|
| Focused heavily on lexical rules (C-1…C-5) | Focus first on developer experience |
| Decided syntax through isolated keywords | Evaluate syntax through **complete code examples** |
| PHP familiarity as the main priority | **Natural readability** as the priority |
| "One obvious way for everything" | **One consistent default, with flexibility** |
| Explained syntax through compiler concepts | Explain syntax through **real WordPress tasks** |
| Leaned `$name`, `fn` early | **No individual keyword decisions yet** — compare full styles first |

### The retained lexical intent (soft, not binding)

C-1 (one keyword, one meaning) and C-5 (no hidden naming magic) survive as *constraints* on whichever style wins. The hard rules about sigils, braces, and `fn` vs `function` are **suspended pending the Syntax Exploration** (02-syntax-exploration.md).

---

## 6. The Five Security Principles (kept, tightened)

| # | Principle |
|---|-----------|
| S-1 | **Safe by default, escape visibly.** Disabling a safety feature is syntax you can see, not a config buried in a file. |
| S-2 | **Validation ≠ Sanitization ≠ Escaping ≠ Authorization ≠ CSRF.** Five distinct operations, five distinct surfaces — never conflated. |
| S-3 | **The compiler never claims to prove what it cannot.** At native-interop boundaries: warnings, not false guarantees. |
| S-4 | **Generated code is auditable.** Human-readable PHP with comments mapping back to `.wpx` source lines. |

---

## 7. How Syntax Decisions Will Be Made (process change)

Individual keyword questions (`$name` vs `name`, `fn` vs `function`, keyword-blocks vs attributes) will **not** be decided by argument in this document. The process is:

1. **Write the same 6 real-world scenarios** in 3 complete alternative styles — PHP-inspired, Modern (TS/Rust), Hybrid-Natural (`docs/language-design/02-syntax-exploration.md`)
2. **Compare the full styles** against the traits in §1 using the complete examples
3. **Select a base style** and borrow the best elements from the others
4. **Then** finalize individual keywords as part of 2.2 Syntax Design

### Scenarios every style must demonstrate

- Creating a model · Creating a REST API · Registering a WordPress hook · Database operations · Building a custom admin page · Writing complex business logic

---

## 8. Open Questions Carried Forward

| # | Question | Where resolved |
|---|----------|----------------|
| Q1 | What does a `model` **represent** — a DB table, a WP entity, a metadata abstraction, or a combination? | 2.2 / 2.4 |
| Q2 | Variable declaration style (`$name` vs `name`) | 02-syntax-exploration → 2.2 |
| Q3 | `fn` vs `function` (judged on *whole-language* feel, not brevity) | 02-syntax-exploration → 2.2 |
| Q4 | Statement/declaration container style (top-level `plugin` block vs. free files) | 02-syntax-exploration → 2.2 |
| Q5 | Truthiness and other PHP-vs-strict deviations (must be *named differences*) | 2.3 Type System |

---

## 9. The Poster (v0.2)

```
WPX LANGUAGE PHILOSOPHY
──────────────────────────────────────────────────────
Feel:   Natural · Structured · Powerful · Predictable · Familiar
Read:   Code reads like instructions describing the app.

1. Declarative where WordPress registers; imperative where logic lives.
2. Common tasks have one consistent default; power stays available.
3. Safe by default — and escaping safety is visible syntax.
4. No hidden behavior. No hidden magic. No false proofs.
5. Generated code is written for humans to read too.
6. Design for reading first. The compiler adapts — never reverse.
──────────────────────────────────────────────────────
```

---

## 10. Acceptance Criteria — 2.1 (v0.2)

- [x] Five character traits defined (Natural, Structured, Powerful, Predictable, Familiar)
- [x] Reader-first principle + two-second readability test
- [x] Ranked design priorities (compilability explicitly last)
- [x] v0.1 foundations retained (hybrid, security, perf, readable output, no magic)
- [x] Lexical keyword decisions **suspended** pending complete-example comparison
- [x] Process for syntax selection defined (3 styles × 6 scenarios)
- [ ] Approved by project owner → unblocks completion of 2.2

---

*Next: `02-syntax-exploration.md` — three complete syntax styles, six real-world scenarios each, comparison matrix, and a base-style recommendation.*

*See also: [../../BLUEPRINT.md](../../BLUEPRINT.md) · [../../ROADMAP.md](../../ROADMAP.md) · [../../PROGRESS.md](../../PROGRESS.md)*
