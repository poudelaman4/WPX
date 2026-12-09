# WPX Compiler Architecture — 4.4 Testing Infrastructure

**Version:** 0.1 (Reviewed — Dec 2026)
**Phase:** 4 — Compiler Architecture & Infrastructure
**Status:** ✅ Reviewed (review complete Dec 2026, fixes applied)
**Governing docs:** `BLUEPRINT.md` §6 (v0.1 definition), §8 Phase-1 testing note · `PROJECT_REQUIREMENTS.md` NFR-02 (benchmark-validated) · `06-native-interop.md` v0.2 §3.5 (registry audit rule) · `01-formal-grammar.md` v0.3 §7 (valid/invalid corpus) · `02-semantics.md` v0.1 §17 (failure matrix, body) + Appendix B errata B.1–B.11 · `03-type-rules.md` v0.1 §§17–18, `04-security-semantics.md` v0.1 §14, `05-compilation-rules.md` v0.1 (drafts) · `06-compatibility.md` v0.1 §§4, 6, 10 · [4.1 Architecture](01-compiler-architecture.md) · [4.2 WPIR](02-wpir.md) · [4.3 Infrastructure](03-infrastructure.md)

> **What this document is:** the **testing infrastructure design** — test layers, corpus formats, the harness skeleton this phase delivers, coverage obligations traced to spec sections, and where execution benchmarks attach later.
>
> **What it is not:** the test *suites* themselves (Phase 5.7 fills them; Phase 10 executes the WordPress matrix), or Phase 7's security/performance *engineering* (this doc gives it harness hooks, not findings).

> **v0.1 draft note (decisions D-152…D-155):**
> 1. **Five layers:** L0 lexer/parser unit → L1 spec-conformance corpus (lex→check, incl. checker accept/reject) → L2 codegen snapshots (WPIR dump + PHP) → L3 end-to-end WordPress execution → L4 benchmarks/audits (D-152).
> 2. **Corpus fixtures are files with expectations:** a `.wpx` input plus either expected diagnostics (code + severity + span) or expected generated PHP — reviewable diffs, traceable to spec sections in metadata (D-153).
> 3. **Coverage obligations are mechanical:** every error code has ≥ 1 severity-appropriate fixture (error → reject; warning → compiles-with-warning; E-WPX236 → L2/L3 runtime fixture, never checker-reject; dual-severity E-WPX210/E-WPX267 need both forms); every §17/§18-style spec example becomes a fixture (D-154).
> 4. **Benchmarks are hooked, not claimed:** compile-time and generated-runtime bench fixture formats are defined now; numbers arrive in Phase 7 (NFR-02) (D-155).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Design the test infrastructure — layers, fixture formats, coverage rules, harness skeleton — so Phase 5 implements against ready-made obligations instead of inventing them mid-build. |
| **Deliverables** | D-152…D-155 · layers (§2) · fixture formats (§3) · coverage obligations (§4) · harness skeleton (§5) · traceability/acceptance (§6–§7) |
| **Dependencies** | ✅ Spec corpus seeds: 3.1 §7, 3.2 §§16–17, 3.3 §§17–18, 3.4 §§13–14 · ✅ 4.1–4.3 · **produces:** Phase 5.7 suites, Phase 7 benches, Phase 10 matrix runner |
| **Acceptance criteria** | ① every spec example/matrix row has a fixture home ② harness runs in Phase 5's `cargo test` shape (§5) ③ coverage rules are checkable, not aspirational ④ no executed-code claims |
| **Testing** | The *skeleton* (§5) is expected to run corpus discovery with zero real assertions in Phase 4 — reported honestly as such. |

---

## 1. Scope: Decides vs Defers

**Decides now:** test layers and their gates · fixture file formats + metadata · coverage obligations · harness skeleton shape (directories, runners, naming) · benchmark fixture hooks.

**Defers:** the suites' contents → **Phase 5.7** · WordPress execution environments (Docker/wp-env matrix) → **Phase 10** · security fuzzing/audit tooling → **Phase 7** · performance budgets/thresholds → **Phase 7** (after first measurements).

## 2. Test Layers (D-152)

| Layer | Runs | Proves | Gate |
|---|---|---|---|
| **L0 unit** | per-crate tests (lexer tokens incl. PHP-mode adversarial cases from 3.1 §4.5; parser precedence; span arithmetic) | stage internals | every commit |
| **L1 conformance** | corpus fixtures (§3) through lex→check | spec accept/reject + diagnostic codes/spans | every commit |
| **L2 snapshots** | fixtures through WPIR → PHP; compare dumps + generated PHP | 3.5 generation shapes, determinism | every commit (golden updates are reviewed diffs) |
| **L3 end-to-end** | fixture *projects* compiled, installed on real WordPress, exercised over HTTP/admin | generated plugins actually work — only for executed cells of **{PHP 8.3, 8.4, 8.5} × {WP 6.5…7.2}**, restricted to pairs WP core lists compatible (3.6 §§4, 10); PHP 8.6 and WP > 7.2 are targets only until a Phase 10 pass | Phase 10; earlier smoke runs are executed-cell evidence only, never a blanket "supported" claim |
| **L4 benchmarks/audits** | compile-time benches; generated-code micro-benches vs hand-written PHP; registry **existence** check (`tools/verify-symbols.ps1`, recorded 65/65 — existence only, 3.6 §10.1) | NFR-02, S-3 honesty | Phase 7 (existence CI runs from Phase 5.7; recorded-audit promotion of registry snapshots is Phase 6 maintainer work, §4 item 4) |

L0–L2 need no WordPress and run anywhere `cargo test` runs. L3 is the only layer allowed to claim "works on WordPress", and only for the cells it executed (3.6 §10).

## 3. Fixture Formats (D-153)

Corpus lives under `compiler/tests/corpus/<layer>/…`; each case is a directory:

```text
case-name/
  input/*.wpx            # the program (single file or fixture project)
  expect-diagnostics.json  # optional: [{ "code": "E-WPX230", "severity": "error", "file": "main.wpx", "line": 4, "col": 9 }]
  expect-wpir.txt          # optional: wpir-dump/v1 golden (4.2 §5)
  expect-php/              # optional: golden generated tree (relative paths)
  meta.toml                # { spec = "3.3 §18 row 11", notes = "…" }  ← traceability is data
```

Rules: diagnostics matching checks code + severity + span (line/col), not message text (messages may be polished in Phase 5.6 without breaking the corpus); snapshot updates happen by regenerating and *reviewing the diff* (golden files are code review surface); a fixture with no expectation files asserts only "compiles" (accept) or "fails with ≥1 error" unless expectations are added — coverage rules below push toward explicit expectations.

## 4. Coverage Obligations (D-154)

Mechanical, checked by a corpus audit (part of L1):

1. **Every error code** allocated in 3.1–3.6 registries (E-WPX100–112, 114–119 with **113 retired — asserted never emitted**, 201, 210–229, 230–239, 240–251, 252–258, 259–262, 263–266, 267, 268; 269+ free) appears in ≥ 1 **severity-appropriate** fixture: error codes in reject fixtures; warning codes in compiles-with-warning fixtures; **E-WPX236** (runtime-only, 3.3 §16.1) in an L2/L3 runtime fixture asserting `\DivisionByZeroError`, never a checker-reject; dual-severity **E-WPX210** (warning unless `strict_capabilities`, 3.4 §4.3) and **E-WPX267** (error below the technical minimum / warning above the tested ceiling, 3.6 §6) each in **both** forms.
2. **Every worked example** in the spec docs' example/failure sections (3.1 §7, 3.2 §§16–17, 3.3 §§17–18, 3.4 §§13–14) exists as a fixture (accept or reject per its verdict), with `meta.toml` citing it. **Appendix B behaviours** (3.2 Appendix B B.1–B.11, traced to their owning 3.3/3.4/3.5 sections) are likewise fixtures — the Appendix B reading supersedes the named 3.2 rows, so fixtures must not encode the superseded readings: transaction exception split (B.1; 3.5 §6/D-162), envelope `total` (B.2), status map (B.3; 3.5 §8/D-161), non-fatal hook/filter mismatch (B.4; 3.5 §12/D-166), WP-action registration (B.5; 3.5 §3/D-165), `get_url_params()` binding (B.6; 3.5 §8), runtime `Query` descriptor + re-evaluation (B.9; 3.5 §9/D-163).
3. **Every grammar production** (3.1 §5) appears in ≥ 1 accept fixture; productions with associated semantic codes also in ≥ 1 reject fixture.
4. **Registry entries** are covered at two distinct gates (06 §3.5: generated entries stay `unverified` until a recorded human audit promotes them; a documented entry that mismatches WordPress means the doc is wrong, not WordPress): (a) **existence** — `tools/verify-symbols.ps1` proves every PHP/WordPress symbol the spec names exists in PHP 8.3.37 + WP 7.2 (65/65 recorded, 3.6 §10.1; existence only, never behaviour); (b) **recorded-audit promotion** of registry snapshots — Phase 6 maintainer work (3.6 §12), *referenced* by L4, not run by this harness. At L1 call sites, unverified entries warn E-WPX211 (3.3 §15.1).
5. **Determinism check:** L2 reruns a sample of fixtures twice (including with caches warm, 4.3 §6) and byte-compares — cache-invisible-output is a tested property, not a hope.

## 5. Harness Skeleton (this phase's deliverable)

Phase 4 delivers the *shape*, runnable before any compiler stage exists:

```
compiler/
  crates/…/tests/          # L0 unit tests land with Phase 5 crates
  tests/
    harness/               # Rust test binary: discovers corpus dirs, runs available stages
    corpus/
      l1-conformance/      # seeded from 3.1 §7 + matrix rows (expectations marked TODO until 5.7)
      l2-snapshot/         # expect-wpir/expect-php placeholders
      fixtures/            # full sample projects (capstone-shaped, from 03 §7)
```

The skeleton runner discovers cases, reports counts per layer, and **passes trivially** (no stage exists to assert against) — its output must say so ("0 assertions run: stages not implemented") rather than fake green. Phase 5.1–5.7 replace the no-op stage hooks with real lex/parse/check/generate calls layer by layer; slug/fixture formats do not change after Phase 4 approval.

## 6. Benchmarks Hooks (D-155)

Fixture format reserved under `compiler/tests/bench/`: `{ name, input project, kind: "compile" | "runtime", notes }`. Compile benches measure `wpx build` wall time on the capstone; runtime benches (Phase 7) execute generated PHP against hand-written equivalents (NFR-02). No thresholds are set in Phase 4 — a threshold before a first measurement would be fiction; Phase 7 sets budgets from baselines.

## 7. Traceability

| Testing rule | Source |
|---|---|
| Spec examples as corpus seeds | 3.1 §7; 3.2 §§16–17; 3.3 §§17–18; 3.4 §§13–14 |
| Determinism byte-compare | 4.3 §5; 05 §3.4 |
| WPIR dump goldens | 4.2 §5 |
| Registry audit obligation | 06 §3.5 |
| "Supported" needs executed matrix | 3.6 §10 (draft) |
| NFR-02 benchmark validation | PROJECT_REQUIREMENTS NFR-02 |
| v0.1 definition (sample plugin runs, errors located) | BLUEPRINT §6 (floor updated by 3.6) |

## 8. Acceptance Status (honest)

| Criterion | Status |
|---|---|
| Layers L0–L4 defined with gates | ✅ |
| Fixture formats + traceability metadata | ✅ |
| Coverage obligations (codes/examples/productions) | ✅ |
| Harness skeleton shape (directory/runner contract) | ✅ |
| Benchmark hooks | ✅ |
| Any compiler-harness assertion actually running | ❌ **none** — skeleton only; suites are Phase 5.7 (the separate `tools/verify-symbols.ps1` existence check *has* run: 65/65, 3.6 §10.1) |
| Review complete | ✅ Dec 2026 (owner-authorized; 35 findings across 4.1–4.4 fixed) |

## Appendix A — Recorded tensions

1. **"Harness skeleton" deliverable vs honest counts.** A skeleton that reports success with zero assertions is a classic fake-green trap; §5 requires the runner to *announce* the zero. Phase 5.7's definition of done includes replacing every `TODO` expectation seeded from §4's obligations.
2. **L3 (real WordPress) cost.** Full execution of the pair-restricted **{PHP 8.3, 8.4, 8.5} × {WP 6.5…7.2}** matrix is Phase 10 by roadmap (3.6 §§4, 10); L2 snapshots must therefore never be described as "works on WordPress" — they prove generation stability only (3.6 §10's rule, restated).

---

*Phase 4 review complete (4.1–4.4 reviewed Dec 2026; 35 findings fixed — the design-level claims remain untested until Phase 5 implements them). Next: Phase 5.1 Lexer and Parser against the L0/L1 harness — Phase 5 starting.*
