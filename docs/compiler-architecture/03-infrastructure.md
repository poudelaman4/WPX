# WPX Compiler Architecture — 4.3 Compiler Infrastructure

**Version:** 0.1 (Reviewed — Dec 2026)
**Phase:** 4 — Compiler Architecture & Infrastructure
**Status:** ✅ Reviewed (review complete Dec 2026, fixes applied)
**Governing docs:** `PROJECT_REQUIREMENTS.md` NFR-01…NFR-08 · `05-packages-modules.md` v0.3 (lockfile, composer hardening, determinism) · `06-native-interop.md` v0.2 (registries) · `01-formal-grammar.md` v0.3 (error codes, newline rule) · **`02-semantics.md` v0.1 + Appendix B** · `03-type-rules.md`, `04-security-semantics.md`, `05-compilation-rules.md`, `06-compatibility.md` v0.1 (drafts) · [4.1 Architecture](01-compiler-architecture.md) · [4.2 WPIR](02-wpir.md)

> **What this document is:** the compiler's **infrastructure** — the diagnostic model and parser recovery, source spans and source maps, the build pipeline (lock verification → compile → composer hardening → deterministic assembly), incremental caching, and the CLI/driver contract.
>
> **What it is not:** stage internals (**4.1**), WPIR (**4.2**), tests (**4.4**), or the Phase 9 CLI/editor *experience* (this doc fixes the driver contract Phase 9 builds on).

> **v0.1 draft note (decisions D-147…D-151):**
> 1. **Diagnostics are data:** `{severity, code, message, spans, hints, phase}`; errors block their stage, warnings never block (except strict-mode escalations), and the build **accumulates** across files instead of stopping at the first error (D-147).
> 2. **Parser recovery is bounded panic-mode** synced at newline/brace boundaries with a per-file error cap; any parse error anywhere ⇒ no output for the whole build (D-148).
> 3. **Spans are byte ranges; source maps are a versioned sidecar** (`wpx/sourcemap.json`, `wpx-sourcemap/v1`) mapping generated PHP lines back to WPX spans, alongside `// wpx:` comments (D-149).
> 4. **Builds are deterministic and cache-safe:** sorted output, no timestamps; stage caches keyed by content hashes are an optimization only (D-150).
> 5. **One binary, library-first:** `wpx build` / `wpx check` over a `wpx-driver` crate API that Phase 9's LSP will reuse (D-151).

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Design diagnostics/recovery, spans/maps, the build pipeline, and caching so Phase 5 builds are deterministic, bounded, and debuggable. |
| **Deliverables** | D-147…D-151 · diagnostics (§2) · recovery (§3) · spans/maps (§4) · pipeline (§5) · caching (§6) · CLI contract (§7) · traceability/acceptance (§8–§9) |
| **Dependencies** | ✅ 05 (build rules) · ✅ 3.1 (codes) · ✅ 4.1/4.2 · **produces:** Phase 5.6 diagnostics implementation, Phase 9 CLI/LSP |
| **Acceptance criteria** | ① every spec error code renders through one model ② recovery is bounded and never emits partial output ③ same locks ⇒ byte-identical `dist/` except the build-summary report ④ cache can never change output ⑤ exit-code contract fixed |
| **Testing** | Design-level; **untested** until Phase 5.6. Determinism claims are testable obligations (4.4), not measurements. |

---

## 1. Scope: Decides vs Defers

**Decides now:** diagnostic record + severities + accumulation rules · parser recovery strategy · span/source-map formats · build step order (incl. lock verification and composer hardening) · cache keying/invalidation · CLI subcommands + exit codes.

**Defers:** diagnostic *rendering* polish (colors, snippets UX beyond the record) → Phase 5.6/9 · watch mode → Phase 9 · remote/shared caches → post-v0.1 · signing/notarization of artifacts → Phase 9/10.

## 2. Diagnostics (D-147)

```text
Diagnostic {
  severity: Error | Warning,
  code:     "E-WPX230",              // from 3.1–3.6 registries; stable, never reused (3.6 §7)
  message:  String,                  // short, stable-template sentence with slots (names, types)
  spans:    [primary, related…],     // ≥1 span (4.1 §4); related = declarations, prior bindings
  hint:     Option<String>,          // the "did you mean / try X" the spec promises (e.g. E-WPX110, E-WPX230 hints)
  phase:    Load | Lex | Parse | Resolve | Check | Lower | Generate | Assemble,
}
```

Rules:

- **Accumulation:** stages collect diagnostics and continue where recovery allows (§3); across files, all files are processed (4.1 §5). A stage with any `Error` blocks *later* stages for the whole build; `Warning`s (E-WPX210 non-strict, E-WPX211, E-WPX248, E-WPX249, E-WPX253, E-WPX255, E-WPX257, E-WPX258, E-WPX264, and the warning form of E-WPX267) never block; E-WPX254 and E-WPX256 are **errors** (06 §3.12). Severity escalation exists only where a spec decision grants it (`strict_capabilities`, E-WPX210 → error, 3.4 §4.3).
- **Ordering:** diagnostics sort by (file registration order, byte offset, code) — deterministic output (4.1 §5).
- **Printed form (minimum):** `error[E-WPX230]: message` + `  --> file.wpx:12:5` + source-line excerpt with caret span + hint line. A machine-readable JSON mode (`--format json`) emits the record verbatim — Phase 9/LSP consume JSON, humans consume text; both from the same record.
- **Build summary:** warnings are *also* listed in the build summary file (§5) including the `WPX-WARNING: unverified native code (file:line)` entries (02 §4.1) so `unsafe php` and library scans (E-WPX258) are auditable after the fact.

## 3. Parser Recovery (D-148)

The lexer never fails hard (its spec errors E-WPX100–119, 113 retired, are diagnostics handled by the recovery rules below; per-code hints live in 3.1 §§3–5 — its §8 is the registry table, not a skip/repair list). The parser recovers by **panic-mode synchronization**:

- On an unexpected token, record the diagnostic (with 3.1's hint where defined), then skip tokens until a **sync point**: a `NEWLINE` at brace-depth ≤ the depth where the failed construct started, or a closing `}` that balances it, or EOF. Synchronization never crosses a construct boundary the parser can name (function/class/model/endpoint braces set their own sync scopes).
- **Cap:** 50 parse diagnostics per file; at the cap the file is abandoned (one final "too many errors" diagnostic) — other files still process.
- **No partial output:** if *any* file has a parse `Error`, the build emits nothing (no `dist/` update). The same all-or-nothing rule applies to `Error`s from any later stage; a prior successful `dist/` is left untouched.

## 4. Spans and Source Maps (D-149)

- `Span = (file_id, start_byte, end_byte)` into the *original* source; line/column derived from a per-file line index built at lex time. UTF-8: spans are byte ranges; display columns count Unicode code points (matching 3.3's length semantics).
- **Source map artifact:** `dist/<slug>/wpx/sourcemap.json`, schema `wpx-sourcemap/v1`: `{ "version": 1, "sources": […], "mappings": [ { "generated": "src/…php:41", "wpx": "plugin.wpx:12:5-30" } … ] }`, one entry per generated construct region (function, endpoint handler, template segment…), emitted by codegen from WPIR spans (4.2 §5). Plus the in-code `// wpx:` comments (3.5 D-130) for humans reading raw PHP.
- The map is **advisory tooling data**: deleting it changes no runtime behaviour; Phase 9 debuggers consume it.

## 5. Build Pipeline (D-150)

`wpx build` executes, in order (each step's failure is a stage diagnostic; the build stops before assembly on any `Error`):

1. **Load project:** read `wpx.toml` (root app; library roots likewise), verify header↔manifest (E-WPX244), check declared `requires` per 3.6 §6/D-169 (E-WPX267 **error** only below the technical minimum, PHP 8.3/WP 6.5; **warning** above the tested ceiling, PHP 8.5/WP 7.2, or below a moved support-window floor — the build proceeds) and select the WP/PHP/core registry snapshots keyed by version (4.1 §6) against the §4 pair-restricted matrix.
2. **Verify locks:** `wpx.lock` hashes vs pinned WPX sources and `composer.lock` hash (E-WPX243), and the lock's recorded spec/compiler/registry versions vs the selected snapshots (3.6 §9 — an older compiler refuses a newer lock; migration is forward-only). `--update-lock` is the only path that rewrites locks.
3. **Resolve graph** (4.1 §5) — imports, artifacts globals (E-WPX251), cycles (E-WPX240).
4. **Compile** (§3 of 4.1): lex/parse/resolve/check/lower/generate into a staging tree (`wpx check` stops after lowering — §7).
5. **Composer:** `composer install --no-scripts --no-interaction --no-plugins` into `vendor/`, namespace-rewrite to `<RootSlug>\Vendor\…`, record `composer audit` output in the build summary (warning, not error, in v0.1 — 05 §3.4). Global-function/constant collisions from rewrites are reported as warnings (05 §3.4 residual risk).
6. **Assemble** `dist/<slug>/` (3.5 §3 layout): sorted file emission, helpers, autoload map, sourcemap (§4), build summary (`wpx/build-summary.txt`: warnings, audit digest, compiler/spec/registry versions, lock hashes). The generated registration sequence is preserved in import/declaration order and attached per 3.5 §3/D-165; sorted file emission/autoload order never infers registration order (3.2 §4.3; Appendix B B.5).
7. **Determinism:** no timestamps or absolute paths inside `dist/`; map iterations sorted; identical locks + sources + compiler version ⇒ identical `dist/` bytes **except `wpx/build-summary.txt`** (test obligation, 4.4; 4.1 §5, 05 §3.4).

## 6. Caching (D-150 cont.)

Per-stage content-hash cache under `.wpx-cache/` (project-local, never committed): key = `(stage, compiler_version, spec_version, selected WP/PHP/core registry snapshot ids, hash(wpx.lock), hash(composer.lock) where the stage consumes it, input_hashes…)`; value = that stage's output bytes/dump. Rules: lock/manifest/snapshot changes invalidate via those explicit key inputs; cache hits are **invisible** (identical output byte-for-byte — except the build summary, which is regenerated, never served from cache, §5); a corrupt/mismatched entry is discarded silently and recomputed. The cache may be deleted at any time with zero semantic effect. (Parallel per-file work, 4.1 §5, fills the cache; it never bypasses §5's verification steps 1–2.)

## 7. CLI / Driver Contract (D-151)

Single binary `wpx` (Rust, 4.1 D-138) over a `wpx-driver` library crate:

| Command | Behaviour |
|---|---|
| `wpx build` | full pipeline (§5) → `dist/<slug>/`; exit 0 on success (warnings allowed), 1 on any error diagnostic, 2 on IO/internal failure |
| `wpx check` | steps 1–3 plus lex/parse/resolve/check/lower only (no PHP generation, composer, or assembly); same exit codes — the CI/LSP fast path |
| `wpx build --format json` | diagnostics as JSON records (§2) on stdout; human summary on stderr |

Exit-code contract: **0** success · **1** diagnostics contained errors · **2** driver/internal failure (IO incl. unreadable/malformed lockfile, compiler bug); a lock integrity mismatch is E-WPX243 → exit 1. Phase 9 (scaffolding, watch, LSP) builds on the same driver API; LSP maps `check` diagnostics directly.

## 8. Traceability

| Infrastructure rule | Source |
|---|---|
| Diagnostic codes stable/never reused; hints from spec | 3.1 §8; 3.6 §7 |
| Warning vs error severities | 3.4 §3 matrix; 3.6 §6 (E-WPX267 split); 05 §3.8 and 06 §3.12 registries |
| Parser determinism the recovery respects | 3.1 §9.1 |
| Lock verification + composer hardening steps | 05 §3.4 |
| Deterministic output/manifest discipline | 05 §§3.4–3.5; 3.2 §3.4 |
| `// wpx:` comments + strict_types | 3.5 D-130; 06 §3.10 |
| Library `unsafe php` reporting surface | 05 §3.1; 06 §3.12 (E-WPX258) |
| Matrix check at load (E-WPX267) | 3.6 §6 |

## 9. Acceptance Status (honest)

| Criterion | Status |
|---|---|
| Diagnostic record + accumulation/severity rules | ✅ |
| Bounded recovery + no-partial-output | ✅ |
| Span model + source-map schema | ✅ |
| Pipeline order incl. lock/composer steps | ✅ |
| Determinism requirements | ✅ (as obligations; untested) |
| Cache keying/invalidation | ✅ |
| CLI modes + exit codes | ✅ |
| Implemented | ❌ **untested** — Phase 5.6 |
| Review complete | ✅ Dec 2026 (owner-authorized; 35 findings across 4.1–4.4 fixed) |

## Appendix A — Recorded tensions

1. **Accumulate vs stop-at-first-error.** 3.1's codes were written as single-diagnostic hints; showing *all* files' errors in one run is better UX and required by 4.1 §5's merge rule, at the cost of possible duplicate cascades. Mitigation in §2/§3 (per-file caps, related spans, later-stage blocking) bounds the noise; Phase 5.6 owns the final tuning.
2. **Source maps vs Phase 9 deferral.** BLUEPRINT §5 defers "source maps (Phase 9)" as a *tooling* feature; §4 decides only the emitted artifact's schema now so Phase 5 codegen doesn't paint Phase 9 into a corner. The debugger experience stays Phase 9.

---

*Next: 4.4 Testing Infrastructure — corpus formats, harness layers, and the skeleton Phase 5 grows into the real suites.*
