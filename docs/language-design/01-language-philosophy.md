# WPX Language Design — 2.1 Language Philosophy

**Version:** 0.3
**Phase:** 2 — Language Research & Design
**Status:** ✅ **Approved — D-1 resolved** (owner sign-off via review cycle, Dec 2026)
**Supersedes:** v0.1 (lexical-rules-first), v0.2 (DX-first draft)

> **What changed in v0.3 (six review points, resolved):**
> 1. **Powerful & Familiar placed correctly** — Powerful is now a *floor/constraint* (never trapped), Familiar a *soft tie-breaker*; neither is a ranked tradeoff.
> 2. **Safety & Performance elevated to constraints** — they are vetoes every design must pass, not ranks below readability; explicitly stated that **readability never beats safety**.
> 3. **"Hidden magic" defined** — hidden = *undocumented or surprising*; documented, predictable defaults visible in generated PHP (S-4) are not magic.
> 4. **Example security fixed** — deny-by-default for missing `permission`, `edit_posts` instead of `read`, paginated list queries (cross-checked: all already enforced in `02-syntax-exploration.md` §4.8).
> 5. **Terminology & errors fixed** — Style C renamed **"Natural"** (no more collision with "hybrid declarative+imperative"); §6 now correctly titled *Five* Security Principles with S-5 added; compilability reframed as a **veto, never a driver**.
> 6. **Roadmap gaps closed** — three-level model mapped to the philosophy · dependencies + testing (read/write/debug) added · scenario list updated to include the frontend/Gutenberg case (cross-checked: 02 delivers 11 scenarios incl. Scenario 10) · criteria fixed *before* styles are written (cross-checked: 02 §5 precedes §6) with per-example scoring required.

---

## 1. How WPX Should Feel

# Natural · Structured · Powerful · Predictable · Familiar

| Trait | Meaning in WPX | Role in decisions |
|-------|----------------|-------------------|
| **Natural** | Code communicates its purpose clearly. A developer reads WPX almost like instructions describing what their WordPress application should do. | **Ranked** (tradeoff #1) |
| **Structured** | Similar operations follow consistent patterns. If endpoints are declared one way, every endpoint is declared that way. | **Ranked** (tradeoff #2) |
| **Powerful** | Developers have full control when they need it — native PHP, JS, React, and WordPress APIs are always reachable. | **Constraint / floor** (§3, C3) — never a tradeoff |
| **Predictable** | No hidden behavior and no surprising automatic operations. What you read is what runs. | **Ranked** (tradeoff #3) |
| **Familiar** | Borrow good ideas from existing languages without blindly copying their syntax. | **Soft tie-breaker** (§3, rank 4) |

---

## 2. The Reader-First Principle

> **A developer should be able to read WPX code almost like instructions describing what their WordPress application should do.**

Illustrative (not final) — security-corrected in v0.3:

```
plugin StudentManager {

    model Student {
        name: string
        email: email
        balance: decimal
    }

    endpoint GET "/students" {
        permission: capability("edit_posts")     // staff only — 'read' is too weak (every user has it)
        paginate: default 20, max 50              // list queries are bounded by default
        select: Student.id, Student.name          // balance is private — never serialized

        return Student.page(page)
    }

    hook init {
        register_post_type("student")
    }
}
```

A reader sees: **the plugin → its data → its API → its access control → its WordPress wiring** — without knowing any compiler internals.

**Defaults this example relies on (all enforced in `02-syntax-exploration.md` §4.8):**

- An endpoint **without `permission` is a compile error** (`E-WPX201`) — deny-by-default, explicit `permission: public` to opt in.
- **List endpoints are paginated by default** — `Student.all()`-style unbounded queries do not occur in list endpoints.
- **Private fields are excluded by default** — money fields like `balance` require explicit `select` to expose.

### The design test for every future syntax proposal

> Show the complete example of a real WordPress task. If the **target developer defined in Phase 1.1 — "The Plugin Builder" persona** (BLUEPRINT §2: knows basic PHP, copies snippets, has been burned by escaping/nonce mistakes) — can't describe what the code *does* within two seconds of reading it, the syntax fails — regardless of how easy it is to compile.

Reading is necessary but not sufficient; §9 defines the write and debug tests.

**The compiler adapts to the language design, not the other way around** — subject to the feasibility veto (§3, C4).

---

## 3. Constraints and Ranked Tradeoffs (v0.3 structure)

v0.2 ranked Safety and Performance *below* readability — implying a readable-but-less-safe shorthand could win. That was wrong. v0.3 splits the field in two.

### Constraints (floors — never traded)

Any design that fails a constraint is **rejected outright**. Constraints do not compete with style preferences; there is no score where losing one is offset by winning another.

| # | Constraint | Meaning |
|---|------------|---------|
| **C1** | **Safety** | Secure-by-default must hold: deny-by-default endpoints, validation≠sanitization≠escaping≠authorization≠CSRF, visible `unsafe`, bounded queries. **Readability never beats safety.** If a shorthand would drop a security default, the shorthand is rejected — explicitly and by construction, not by ranking hope. |
| **C2** | **Performance** | NFR-01: *zero unnecessary runtime overhead*. Any construct that forces a runtime engine, per-operation indirection, or benchmark-breaking output is rejected. |
| **C3** | **Power (never trapped)** | Level 3 native interop — PHP, JS/TS, React, WP APIs, Composer, npm — **must always exist, at any point in any file, without rewriting the rest of the file.** This is a *floor*, not a ranked item: no readability or consistency gain may ever remove it. (Cross-check: 02 Scenario 9 — raw-PHP `unsafe` blocks in all styles.) |
| **C4** | **Feasibility (veto, never a driver)** | The compiler must be able to generate efficient, readable native code — readable output, no required runtime engine, benchmark-level speed (per requirements). **Feasibility never *drives* a design choice; it can only *reject* one.** "Easy to compile" is never a reason to choose syntax; "impossible to compile well" is a reason to refuse it. |

### Ranked tradeoffs (only among designs that pass all four constraints)

| Rank | Priority | Source |
|-----:|----------|--------|
| 1 | **Readability / Natural** | §3 priority 1 |
| 2 | **Consistency / Structured** | §3 priority 2 |
| 3 | **Predictable** | §3 priority 4 |
| 4 | **Familiar** — *soft tie-breaker only*; never overrides ranks 1–3 | §1 trait |

> **Explicit statement (review point 2):** this document does **not** intend readability to beat safety, ever. Safety is a constraint; any apparent conflict is resolved in safety's favor before ranking begins.

---

## 4. What We Keep from v0.1 (unchanged foundations)

| # | Foundation |
|---|------------|
| 1 | **Hybrid declarative + imperative** — declarations for what WordPress registers; imperative code for logic |
| 2 | **Simple syntax for common WordPress tasks** (Level 1) |
| 3 | **Advanced developers can use native PHP and JavaScript** (Level 3 — never trapped) |
| 4 | **Security by default** — escaping, capability checks, prepared queries ON; disabling is visible syntax |
| 5 | **No unnecessary runtime overhead** — generated code benchmarks against native PHP/JS |
| 6 | **Generated code must be readable** — output PHP is for humans to audit |
| 7 | **No hidden magic** — see definition below |

### What "hidden magic" means (v0.3 definition — review point 3)

The requirements demand automatic input validation (FR-SEC-01) and context-aware escaping (FR-SEC-02) — things that happen without the source spelling them out. `email: email` silently implies validation. Principle 7 as written in v0.2 would have forbidden its own security model. Fixed:

> **Behavior is "magic" only if it is (a) undocumented, or (b) surprising — not inferable from documented rules.**
>
> A default is **not** magic when it is:
> 1. **Documented** in the language spec, and
> 2. **Predictable** from context (a known rule, not a hidden state), and
> 3. **Visible in the generated PHP** (S-4) — you can open the output and see the `esc_html()` / `current_user_can()` it produced.
>
> What **is** magic, and forbidden: undocumented coercion, silent behavior that differs from the spec, anything invisible in generated code.

`email: email` implying validation → documented type semantic, visible in output → **not magic**. Context-escaping inside a `td` → documented rule, visible `esc_html()` in output, visible `raw()` opt-out → **not magic**.

### Terminology (v0.3 — review point 5)

- **"Hybrid"** means exactly one thing: the **declarative + imperative programming model** (foundation 1). It never means a syntax style.
- The three syntax styles are: **A — PHP-Inspired · B — Modern · C — Natural**. Style C was renamed from "Hybrid Natural" in v0.3 to remove the collision (applied throughout `02-syntax-exploration.md`).
- The historical D-01 options ("PHP-like, custom, or hybrid") are **superseded by D-2: Style C (Natural) selected**.

---

## 5. What Changed from v0.1

| v0.1 approach | v0.2+ approach |
|---------------|---------------|
| Focused heavily on lexical rules (C-1…C-5) | Focus first on developer experience |
| Decided syntax through isolated keywords | Evaluate syntax through **complete code examples** |
| PHP familiarity as the main priority | **Natural readability** as the priority |
| "One obvious way for everything" | **One consistent default, with flexibility** |
| Explained syntax through compiler concepts | Explain syntax through **real WordPress tasks** |
| Leaned `$name`, `fn` early | **No individual keyword decisions yet** — compare full styles first *(still deferred: `$`, `fn`, snake vs camel, `:` vs `=`, attributes, grammar details, Gutenberg `edit` half — decided in 2.2 from whole examples)* |

---

## 6. Five Security Principles

| # | Principle |
|---|-----------|
| S-1 | **Safe by default, escape visibly.** Disabling a safety feature is syntax you can see, not a config buried in a file. |
| S-2 | **Validation ≠ Sanitization ≠ Escaping ≠ Authorization ≠ CSRF.** Five distinct operations, five distinct surfaces — never conflated. |
| S-3 | **The compiler never claims to prove what it cannot.** At native-interop boundaries: warnings, not false guarantees. |
| S-4 | **Generated code is auditable.** Human-readable PHP with comments mapping back to `.wpx` source lines. |
| S-5 | **Deny and bound by default** *(added v0.3)*. Endpoints without `permission` are a compile error (`E-WPX201`); list queries are paginated by default; money/privileged fields are not client-writable. Cross-checked: enforced in 02 §4.3, §4.8. |

---

## 7. How Syntax Decisions Are Made (v0.3 process)

Individual keyword questions (`$name` vs `name`, `fn` vs `function`, `:` vs `=`, attributes) are **not** decided by argument in this document. The process:

1. **Fix the scoring criteria FIRST** — traits from §1, before any style is written. *(Cross-check: 02 §5 defines criteria, weights, scale, and justification rules before any score appears in §6.)*
2. **Write the same scenarios in all three complete styles** — **score each example per trait**, not just holistically, so the comparison cannot bend toward a pre-existing favorite. *(Cross-check: 02 §6.4 adds per-scenario scoring; §6.1–6.3 carry per-score justifications.)*
3. **Compare against the constraints (§3) first** — any style failing C1–C4 is out regardless of scores.
4. **Then** rank surviving styles on the tradeoff list, and finalize individual keywords in 2.2.

### Scenarios every style must demonstrate (minimum seven — review point 6)

1. Creating a model
2. Creating a REST API
3. Registering a WordPress hook
4. Handling database operations
5. Building a custom admin page
6. Writing complex business logic
7. **A frontend / Gutenberg block** — required because D-03 (PHP-only vs PHP+TS) is pending; the comparison must not quietly favor PHP-shaped syntax

> **Cross-check:** `02-syntax-exploration.md` delivers **eleven** scenarios — the seven above plus: POST with the four security operations separated, locals/loops/null/error handling, explicit `unsafe` + native interop, and output escaping in admin.

---

## 8. The Three-Level Model (mapped to this philosophy — review point 6)

| Level | What it is | Which part of the philosophy serves it |
|-------|------------|----------------------------------------|
| **Level 1 — WPX Native** | Simple high-level syntax for common WP tasks (`model`, `endpoint`, `hook`) | Ranked tradeoffs **1–2** (Readability/Natural + Consistency/Structured): common case is short, one pattern per task |
| **Level 2 — WPX Advanced** | Hooks, filters, services, middleware, custom application logic | Ranked tradeoff **3** (Predictable) + **S-2**: advanced control without surprises; consistent patterns that scale |
| **Level 3 — Native Interoperability** | PHP, JS/TS, React, WP APIs, Composer, npm — whenever WPX abstractions are insufficient | **Constraint C3 (floor)**: always available, never requires rewriting the file; visible `unsafe` (S-1, S-3) |

**The levels are additive.** Level 2 and Level 3 never remove Level 1's simplicity, and no ranking in §3 may trade Level 3 away.

---

## 9. Dependencies and Testing (milestone template — review point 6)

**Dependencies**

- **Depends on:** Phase 1 — Product Blueprint (scope approval, 1.3) and target-developer definition (1.1, used by the two-second test).
- **Produces:** the approved philosophy that **gates milestone 2.2** (Syntax Design) and fixes the scoring criteria for all syntax comparisons.

**Testing (how this philosophy is verified)**

| Test | Measures | Status |
|------|----------|--------|
| **Read test** — two-second description (§2) | Reading comprehension by **"The Plugin Builder"** persona (BLUEPRINT §2 / Phase 1.1) | Defined; empirical run deferred to usability testing (02 §7 falsifier 1) |
| **Write test** — given a WP task and the docs alone, can the target developer produce correct code? | Learnability / API surface | Defined for 2.2; run with real developers post-exploration |
| **Debug test** — can a developer trace a bug in generated PHP back to the `.wpx` line? | S-4 auditable output + source mapping | Defined; exercised in Phase 4–5 (compiler diagnostics) |
| **Constraint audit** — every proposed construct checked against C1–C4 before scoring | Prevents unsafe/unperformable designs entering comparison | Standing rule (§7 step 3) |

> All scores in 02 are **expert judgment, labeled as such** — the falsifiers in 02 §7 (especially real-developer testing) remain the evidence that would change them.

---

## 10. Open Decisions (carried to 2.2)

The live decision list is **02-syntax-exploration.md §8 (D-3…D-13)**: naming convention, declaration surface, container, `$`, `fn`, error model, model default storage, decimal policy, CSRF/capability rules, D-03 direction. This philosophy no longer blocks them.

---

## 11. The Poster (v0.3)

```
WPX LANGUAGE PHILOSOPHY
──────────────────────────────────────────────────────
Feel:   Natural · Structured · Powerful · Predictable · Familiar

Constraints (never traded):
  Safety · Performance · Power (never trapped) · Feasibility (veto only)
Ranked when trading:
  Readability > Consistency > Predictable > Familiar (soft)

1. Declarative where WordPress registers; imperative where logic lives.
2. Common tasks have one consistent default; power stays available.
3. Safe by default — and deny-and-bound by default (permission,
   pagination, private fields). Escaping safety is visible syntax.
4. Hidden = undocumented or surprising. Documented, predictable
   defaults — visible in generated PHP — are not magic.
5. Generated code is written for humans to read too.
6. Design for reading first. Feasibility can veto — never drive.
──────────────────────────────────────────────────────
```

---

## 12. Acceptance Criteria — 2.1 (v0.3)

- [x] Five character traits defined, with **roles**: Powerful = floor, Familiar = soft tie-breaker (review point 1)
- [x] **Constraints vs ranked tradeoffs** split; Safety/Performance elevated; "readability never beats safety" stated explicitly (review point 2)
- [x] **"Hidden magic" defined** — undocumented/surprising only; documented+predictable+visible-in-output defaults allowed (review point 3)
- [x] Reader-first example security-corrected: deny-by-default, `edit_posts`, paginated, private `balance` (review point 4) — cross-checked against 02 §4.8
- [x] Terminology fixed: Style C renamed **Natural**; §6 titled *Five* Security Principles with S-5 added; feasibility = veto not driver (review point 5)
- [x] Three-level model mapped (§8) · dependencies + read/write/debug testing added (§9) · frontend scenario required (§7) · criteria-before-styles + per-example scoring required (§7) (review point 6)
- [x] v0.2 foundations retained (hybrid model, security, perf, readable output)
- [x] **Approved by project owner → D-1 resolved → milestone 2.2 unblocked**

---

*Next: milestone 2.2 — Syntax Design on the **Style C (Natural)** base, deciding D-3…D-13 from whole examples.*

*See also: [02-syntax-exploration.md](02-syntax-exploration.md) · [../../BLUEPRINT.md](../../BLUEPRINT.md) · [../../PROGRESS.md](../../PROGRESS.md)*
