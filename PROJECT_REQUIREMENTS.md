# WPX — Project Requirements Document

**Version:** 0.1 (Draft)
**Status:** For Review
**Date:** December 2026
**Source:** Product vision and design discussions

---

## 1. Introduction

### 1.1 What is WPX?

WPX is a programming language and complete development toolchain built specifically for WordPress. It compiles to native PHP, JavaScript, and TypeScript, letting developers write less repetitive code, build more securely, and retain full access to the existing WordPress, PHP, JS, and React ecosystems.

### 1.2 Vision Statement

> A modern development language for WordPress — one that allows developers to build simple WordPress features quickly and complex applications without being restricted by the language itself.

WPX is **not** a framework that makes WordPress development slightly easier. It is a language that changes how developers approach WordPress development.

### 1.3 Non-Goals

WPX does **not** aim to:

- Replace WordPress, PHP, JavaScript, or React.
- Fix vulnerabilities in WordPress core, third-party plugins, hosting configurations, or arbitrary code outside its control.
- Automatically secure arbitrary PHP or JavaScript that it does not generate or analyze.
- Require a proprietary runtime engine for every operation.

---

## 2. Problem Statement

Traditional WordPress development has four major problems:

| # | Problem | WPX's Intended Solution |
|---|---------|--------------------------|
| 1 | Repetitive PHP boilerplate | High-level syntax and automatic code generation |
| 2 | Security vulnerabilities | Built-in validation, escaping, permissions, and static analysis |
| 3 | Performance issues | Optimized code generation, caching, and query analysis |
| 4 | Development complexity | Unified syntax and reusable abstractions |

---

## 3. Product Objectives

1. **Faster development and execution.**
2. **Secure-by-default development.**
3. **Flexibility for beginner and advanced developers.**

### Success Principles

- **Simple to start:** Developers shouldn't need extensive WordPress knowledge to create basic features.
- **Powerful enough to scale:** Advanced developers shouldn't outgrow the language.
- **Secure by default:** Common security mistakes are prevented or detected wherever possible.
- **Fast output:** Efficient native code with minimal unnecessary runtime overhead.
- **No ecosystem lock-in:** Existing PHP, JavaScript, React, and WordPress libraries remain accessible.

---

## 4. Product Scope — Five Components

| # | Component | Description |
|---|-----------|-------------|
| 1 | **WPX Language** | The language developers use to write WordPress applications in simple, powerful syntax (`.wpx` files). |
| 2 | **WPX Compiler** | Converts WPX into native PHP, JavaScript, TypeScript, and other required outputs. |
| 3 | **WPX Security & Performance Engine** | Checks code for common security problems and helps generate efficient code. |
| 4 | **WPX CLI** | Create projects, compile, test, debug, and build WordPress applications. |
| 5 | **WPX Developer Tools** | VS Code extension, autocomplete, error detection, debugging, and documentation. |

### 4.1 Buildable Outputs (Eventual Support)

- WordPress plugins
- Custom themes
- E-commerce applications
- REST APIs and backend services
- Gutenberg blocks
- Admin dashboards
- Complex business applications
- Custom integrations

---

## 5. Technology Architecture

### 5.1 Technology Stack

| Technology | Purpose |
|------------|---------|
| PHP | WordPress backend |
| TypeScript | Type safety and frontend logic |
| React | User interfaces and Gutenberg development |
| CSS | Styling |
| Composer | PHP package ecosystem |
| npm | JavaScript package ecosystem |
| Rust (proposed) | Compiler implementation |

> **Note:** Rust is a proposed compiler implementation choice, not a finalized decision.

### 5.2 Compilation Pipeline

```
WPX source code (.wpx)
        │
        ▼
   WPX Compiler
   ┌─────────────────────────────────┐
   │ Lexer → Parser → AST → Semantic Analysis │
   └─────────────────────────────────┘
        │
        ▼
      WPIR  (WPX Intermediate Representation)
        │
        ├──► PHP Generator ────────► PHP
        ├──► TS/React Generator ───► JavaScript / TypeScript / React
        └──► Other Generators ─────► CSS and other build outputs
        │
        ▼
   WordPress Application (existing infrastructure)
```

### 5.3 WPIR — Key Requirement

WPIR is a central architectural element. A single model definition must be reusable to generate:

- PHP model definitions
- TypeScript interfaces
- Input validation
- REST API schemas
- Database mappings

**Requirement:** WPX must compile into native PHP and JavaScript/TypeScript rather than requiring an expensive runtime engine for every operation.

---

## 6. Language Levels (Escalation Model)

WPX must not limit developers. Three levels of access are required:

### Level 1 — WPX Native
Simple, high-level syntax for common WordPress development tasks.

```
model Student {
    name: string
    email: email
    balance: decimal
}
```

### Level 2 — WPX Advanced
More control over hooks, filters, services, middleware, APIs, and custom application logic.

### Level 3 — Native Interoperability
Developers can use PHP, JavaScript, TypeScript, React, WordPress APIs, Composer packages, and npm packages whenever WPX abstractions are insufficient.

**Requirement:** Beginners use simple syntax; experienced developers can still build sophisticated applications and must never feel trapped by WPX.

---

## 7. Functional Requirements

### 7.1 Core Language (Module: Core)

| ID | Requirement | Priority |
|----|-------------|----------|
| FR-CORE-01 | Define types, variables, functions, and classes | P0 |
| FR-CORE-02 | Define a module/import architecture | P0 |
| FR-CORE-03 | Define an exact type system | P0 |
| FR-CORE-04 | Support a formal syntax and grammar (specified in Spec v0.1) | P0 |
| FR-CORE-05 | Support native PHP and JavaScript/TypeScript interop | P0 |
| FR-CORE-06 | Support third-party library usage and native-code boundaries | P1 |

### 7.2 Modules

| Module | Responsibility | Priority |
|--------|----------------|----------|
| Core | Types, variables, functions, classes | P0 |
| Models | Database operations and relationships | P1 |
| Security | Validation, escaping, permissions | P0 |
| Backend | WordPress hooks and filters | P1 |
| API | REST API development | P1 |
| Frontend | TypeScript and React | P2 |
| Gutenberg | Block development | P2 |
| Admin | WordPress admin interfaces | P2 |
| Theme | Theme development | P2 |
| Cache | Caching abstractions | P2 |
| Testing | Automated testing | P1 |
| Performance | Optimization and diagnostics | P1 |

### 7.3 Security Engine

| ID | Requirement | Priority |
|----|-------------|----------|
| FR-SEC-01 | Automatic input validation | P0 |
| FR-SEC-02 | Context-aware output escaping | P0 |
| FR-SEC-03 | Prepared database operations | P0 |
| FR-SEC-04 | Permission and capability checks | P0 |
| FR-SEC-05 | Nonce and CSRF protection where appropriate | P0 |
| FR-SEC-06 | Secure REST API generation | P1 |
| FR-SEC-07 | Static security analysis | P1 |
| FR-SEC-08 | Warnings for potentially unsafe native code | P1 |

**Security design constraints:**

- Security is built into the language, but developers retain control (balanced approach).
- Validation, sanitization, escaping, authorization, and CSRF protection are treated as **separate, distinct** security operations.
- WPX must not pretend it can automatically secure arbitrary PHP or JavaScript.

### 7.4 Performance Engine

**Core principle: Zero unnecessary runtime overhead.** WPX must make development easier without making the resulting WordPress application slower.

| ID | Requirement | Priority |
|----|-------------|----------|
| FR-PERF-01 | Efficient native code generation | P0 |
| FR-PERF-02 | Database query analysis | P1 |
| FR-PERF-03 | Caching abstractions | P2 |
| FR-PERF-04 | Detection of unnecessary operations | P1 |
| FR-PERF-05 | Frontend bundle optimization | P2 |
| FR-PERF-06 | Profiling and performance diagnostics | P2 |

**Validation requirement:** Actual benchmarks against equivalent well-written native PHP and JavaScript are required to validate performance goals.

### 7.5 WPX CLI

| ID | Requirement | Priority |
|----|-------------|----------|
| FR-CLI-01 | Create projects | P1 |
| FR-CLI-02 | Compile code | P0 |
| FR-CLI-03 | Run tests | P1 |
| FR-CLI-04 | Debug applications | P2 |
| FR-CLI-05 | Build WordPress applications | P1 |

### 7.6 Developer Tools

| ID | Requirement | Priority |
|----|-------------|----------|
| FR-TOOL-01 | VS Code extension | P2 |
| FR-TOOL-02 | Autocomplete | P2 |
| FR-TOOL-03 | Error detection (language server) | P2 |
| FR-TOOL-04 | Debugging support | P2 |
| FR-TOOL-05 | Documentation | P1 |

---

## 8. Non-Functional Requirements

| ID | Category | Requirement |
|----|----------|-------------|
| NFR-01 | Performance | Generated code must have zero unnecessary runtime overhead |
| NFR-02 | Performance | Generated PHP/JS must be comparable to hand-written native code (benchmark-validated) |
| NFR-03 | Security | Secure by default; common security mistakes prevented or detected |
| NFR-04 | Portability | Output runs on standard WordPress hosting with no proprietary runtime |
| NFR-05 | Interoperability | Full access to PHP, JS, TS, React, WordPress APIs, Composer, and npm |
| NFR-06 | Usability | Beginner-friendly for simple features; unbounded for advanced use |
| NFR-07 | Maintainability | Language specification must be formal and versioned |
| NFR-08 | Compatibility | Support target WordPress and PHP versions (to be defined) |

---

## 9. Development Roadmap

Build in stages — do not attempt to build everything simultaneously.

| Phase | Deliverable | Dependencies |
|-------|-------------|--------------|
| 1 | **Language Specification v0.1** — syntax, grammar, types, imports, modules, security rules, native interop | — |
| 2 | **Core Compiler** — lexer, parser, AST, semantic analyzer, PHP code generator | Phase 1 |
| 3 | **Security Engine** — security abstractions, static analysis, safe code generation | Phase 2 |
| 4 | **Performance Engine** — query analysis, caching, optimization | Phase 3 |
| 5 | **WordPress Integration** — models, hooks, REST APIs, admin interfaces, Gutenberg | Phase 4 |
| 6 | **Advanced Ecosystem** — React, TypeScript, Composer, npm, debugging, CLI, VS Code support | Phase 5 |

### Product Phases (aligned view)

| Phase | What we build |
|-------|---------------|
| 1 | Language design and specification |
| 2 | Compiler and basic PHP generation |
| 3 | Security and type-checking engine |
| 4 | WordPress APIs, models and database abstractions |
| 5 | TypeScript, React and Gutenberg support |
| 6 | CLI, VS Code extension and developer ecosystem |

---

## 10. Decisions

### 10.1 Agreed Direction (Locked)

- WPX is a WordPress-specific language, not just a PHP framework.
- It supports both beginner and advanced development.
- It compiles into native technologies.
- It provides native PHP and JavaScript/TypeScript interoperability.
- Security is built in, with a balanced developer-control model.
- Performance is a primary requirement.
- Existing WordPress APIs and ecosystems are reused.

### 10.2 Pending Decisions (Must Resolve in Spec v0.1)

| # | Decision | Options |
|---|----------|---------|
| D-01 | Exact syntax | PHP-like, custom, or hybrid |
| D-02 | Initial compiler implementation language | Rust, TypeScript, or another option |
| D-03 | First compiler release target | PHP only, or PHP and TypeScript |
| D-04 | Minimum supported WordPress and PHP versions | TBD |
| D-05 | Exact type system and module/import architecture | TBD |
| D-06 | Handling of third-party libraries and native-code boundaries | TBD |

---

## 11. Risks and Constraints

| Risk / Constraint | Impact | Mitigation |
|-------------------|--------|------------|
| Cannot fix vulnerabilities outside generated code | Security expectations | Clearly document security boundaries |
| Performance claims unproven | Credibility | Benchmark against well-written native PHP/JS |
| Scope is very large | Delivery failure | Follow staged roadmap; ship Spec v0.1 first |
| Compiler implementation language undecided | Delayed start | Resolve D-02 early in Phase 1 |
| Custom syntax may fragment adoption | Community growth | Consider PHP-like or hybrid syntax (D-01) |
| Two-language output doubles generator work | Effort | Phase 3 decision on targeting PHP only first (D-03) |

---

## 12. Immediate Next Step

**Create the WPX Language Specification v0.1** — turning ideas into concrete technical decisions and providing something implementable. The specification must resolve all pending decisions (D-01 through D-06).

---

## Appendix A — Glossary

| Term | Definition |
|------|------------|
| **WPX** | The WordPress-specific programming language and toolchain |
| **WPIR** | WPX Intermediate Representation — the compiler's mid-level output reused across generators |
| **Generator** | Compiler component that emits a target language (PHP, TS, etc.) from WPIR |
| **Native Interop** | Ability to call PHP, JS, TS, React, and WordPress APIs directly from WPX |
| **Secure-by-default** | Language design where common security mistakes are prevented or detected |
