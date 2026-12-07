# WPX — Master Development Roadmap

**Version:** 0.1
**Status:** Proposed
**Date:** December 2026

> From initial concept to mature product. Each phase contains smaller milestones with measurable completion criteria. We do **not** start coding the compiler until Phases 1–3 are complete.

---

## How to Read This Roadmap

### Three Levels of Tracking

| Level | Meaning | Example |
|-------|---------|---------|
| **Major milestone (Phase)** | A significant project stage | Phase 2: Language Design |
| **Minor milestone** | A specific deliverable | 2.3: Type System |
| **Task** | Actual implementation work | Define nullable type rules |

### Minor Milestone Template

Every minor milestone must have:

1. **Objective** — What are we trying to achieve?
2. **Deliverables** — What documents, code, or designs must exist?
3. **Dependencies** — What must be completed first?
4. **Acceptance criteria** — How do we know it is finished?
5. **Testing** — How do we verify the result?

---

# Phase 1 — Foundation & Product Definition

**Goal:** Establish what WPX is, what problems it solves, and what its boundaries are.
**Milestone completion:** A clear, technically feasible WPX product blueprint.

| ID | Milestone | Key Activities |
|----|-----------|----------------|
| 1.1 | Problem Definition | Identify WordPress development problems · Identify which problems WPX can realistically solve · Define target developers and use cases |
| 1.2 | Product Vision | Define purpose of WPX · Define core principles (speed, security, flexibility) · Define what WPX is **not** intended to replace |
| 1.3 | Product Scope | Decide what belongs in first release · Separate essential vs. future features · Define supported WordPress development scenarios |
| 1.4 | Technical Feasibility | Evaluate PHP, Rust, and TypeScript for compiler development · Investigate WordPress API compatibility · Identify technical limitations and risks |
| 1.5 | Architecture Overview | Define major components · Establish how compiler, CLI, and WordPress interact |

**Deliverable:** `WPX Product Blueprint`

---

# Phase 2 — Language Research & Design

**Goal:** Design how WPX will actually behave and how developers will write it.
**Milestone completion:** A documented language design with consistent syntax and semantics.

| ID | Milestone | Key Activities |
|----|-----------|----------------|
| 2.1 | Language Philosophy | Declarative vs. imperative syntax · Beginner-friendly vs. advanced syntax · Consistency and readability |
| 2.2 | Syntax Design | Variables, functions, classes · Models and endpoints · Hooks, filters, components · Error handling and control flow |
| 2.3 | Type System | Primitive and complex types · Optional and nullable types · Type inference and generics · PHP and TypeScript type mapping |
| 2.4 | Module & Package System | Imports and exports · Project organization · Dependency management · Composer and npm interoperability |
| 2.5 | Native Interoperability | PHP integration · JavaScript/TypeScript integration · React integration · Access to existing WordPress APIs |

**Deliverable:** `Language Design Documents`

---

# Phase 3 — Language Specification

**Goal:** Convert the language design into formal technical rules.
**Milestone completion:** WPX Language Specification v0.1.

| ID | Milestone | Key Activities |
|----|-----------|----------------|
| 3.1 | Formal Grammar | Define tokens and grammar · Define valid and invalid syntax |
| 3.2 | Language Semantics | Define what each construct means · Define execution and compilation behavior |
| 3.3 | Type Rules | Define type checking · Define conversions and compatibility |
| 3.4 | Security Semantics | Define safe operations · Define unsafe boundaries and warnings · Define compile-time vs. runtime checks |
| 3.5 | Compilation Rules | Define how WPX maps to PHP and frontend outputs · Define generated-code behavior |
| 3.6 | Compatibility Rules | Define supported PHP and WordPress versions · Define backward compatibility and versioning |

**Deliverable:** `WPX Language Specification v0.1`

---

# Phase 4 — Compiler Architecture & Infrastructure

**Goal:** Design the software responsible for understanding and translating WPX.
**Milestone completion:** A working compiler architecture ready for implementation.

| ID | Milestone | Key Activities |
|----|-----------|----------------|
| 4.1 | Compiler Architecture | Lexer · Parser · Abstract Syntax Tree (AST) · Semantic analyzer |
| 4.2 | Intermediate Representation | Design WPIR · Define how language features map to WPIR · Support future compilation targets |
| 4.3 | Compiler Infrastructure | Diagnostics and error reporting · Source locations and source maps · Build pipeline |
| 4.4 | Testing Infrastructure | Parser tests · Type-checking tests · Compiler correctness tests |

**Deliverable:** `Compiler Architecture Document` + test harness skeleton

---

# Phase 5 — Core Compiler Implementation

**Goal:** Turn the architecture into a working compiler.
**Milestone completion:** Developers can write basic WPX programs and compile them into working native PHP.

| ID | Milestone |
|----|-----------|
| 5.1 | Lexer and Parser |
| 5.2 | AST and Semantic Analysis |
| 5.3 | Type Checking |
| 5.4 | WPIR Implementation |
| 5.5 | PHP Code Generation |
| 5.6 | Error Handling and Diagnostics |
| 5.7 | Compiler Testing |

**Deliverable:** Working compiler producing runnable PHP

---

# Phase 6 — WordPress Integration

**Goal:** Make WPX genuinely useful for WordPress development.
**Milestone completion:** A functional WordPress plugin can be built using WPX.

| ID | Milestone |
|----|-----------|
| 6.1 | WordPress Project Structure |
| 6.2 | Hooks and Filters |
| 6.3 | Custom Post Types and Taxonomies |
| 6.4 | Models and Database Abstractions |
| 6.5 | REST API Generation |
| 6.6 | Admin Pages |
| 6.7 | Plugin Packaging and Installation |

**Deliverable:** Example plugin built entirely in WPX

---

# Phase 7 — Security & Performance Engineering

**Goal:** Meet the product's central engineering objectives.
**Milestone completion:** Measurable security and performance improvements over equivalent native implementations.

| ID | Milestone |
|----|-----------|
| 7.1 | Validation and Type Safety |
| 7.2 | Context-Aware Output Escaping |
| 7.3 | Authorization and CSRF Protection |
| 7.4 | Safe Database Operations |
| 7.5 | Static Security Analysis |
| 7.6 | Query and Performance Analysis |
| 7.7 | Caching and Optimization |
| 7.8 | Security and Performance Benchmarking |

**Deliverable:** Benchmark report + security analysis engine

---

# Phase 8 — Frontend & Advanced Development

**Goal:** Extend WPX beyond backend development.
**Milestone completion:** WPX supports complete backend and frontend WordPress development.

| ID | Milestone |
|----|-----------|
| 8.1 | JavaScript/TypeScript Generation |
| 8.2 | React Integration |
| 8.3 | Gutenberg Block Development |
| 8.4 | Frontend Component System |
| 8.5 | CSS and Asset Pipeline |
| 8.6 | Full-Stack Type Integration |

**Deliverable:** Full-stack WPX application (backend + frontend)

---

# Phase 9 — Developer Experience & Tooling

**Goal:** Make WPX practical for everyday development.
**Milestone completion:** A usable developer toolchain.

| ID | Milestone |
|----|-----------|
| 9.1 | WPX CLI |
| 9.2 | Project Scaffolding |
| 9.3 | VS Code Extension |
| 9.4 | Autocomplete and Diagnostics |
| 9.5 | Debugging and Source Mapping |
| 9.6 | Testing and Build Tools |
| 9.7 | Documentation |

**Deliverable:** CLI + VS Code extension + docs site

---

# Phase 10 — Validation, Release & Ecosystem

**Goal:** Prepare WPX for real-world adoption.
**Milestone completion:** WPX reaches its first stable public release.

| ID | Milestone |
|----|-----------|
| 10.1 | Real-World Projects |
| 10.2 | Compatibility Testing |
| 10.3 | Security Auditing |
| 10.4 | Performance Benchmarking |
| 10.5 | Developer Feedback |
| 10.6 | Stable Release |
| 10.7 | Package Ecosystem and Community |

**Deliverable:** WPX v1.0 stable release

---

## Recommended Project Organization

```
WPX Project/
├── Product Blueprint              (Phase 1)
├── Language Design Documents/     (Phase 2)
├── Formal Language Specification/ (Phase 3)
├── Compiler Architecture/         (Phase 4)
├── Compiler Source Code/          (Phase 5)
├── WordPress Integration/         (Phase 6)
├── Security & Performance/        (Phase 7)
├── Frontend & Tooling/            (Phase 8–9)
├── Testing & Documentation/       (Phase 9)
└── Release Management/            (Phase 10)
```

---

## The Golden Rule

> **Do not start coding the compiler yet. Start with Phase 1.**
>
> The first concrete deliverable is a **WPX Product Blueprint** that answers:
> - What exactly are we building?
> - Who will use it?
> - What WordPress problems are we solving?
> - What will WPX do differently?
> - What are its technical boundaries?
> - What should the first working version accomplish?
>
> Once approved, move to Phase 2.

This gives us a controlled development process where every phase has a clear purpose and completion criteria, rather than jumping between interesting features and ending up with an inconsistent language.

---

**See also:** [PROGRESS.md](PROGRESS.md) for live tracking · [PROJECT_REQUIREMENTS.md](PROJECT_REQUIREMENTS.md) for requirements
