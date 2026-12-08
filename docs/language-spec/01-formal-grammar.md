# WPX Language Specification — 3.1 Formal Grammar

**Version:** 0.1 (Draft for Review)
**Phase:** 3 — Language Specification
**Status:** 🔨 Draft — awaiting review
**Base:** Style C (**Natural**) · **Governing docs:** `01-language-philosophy.md` v0.3 (approved) · `02-syntax-exploration.md` v0.6 (evidence) · `03-syntax-design.md` v0.3.3 (approved — all surface constructs) · `04-type-system.md` v0.3 (approved — type forms, records, patterns) · `05-packages-modules.md` v0.3 (approved — imports, `pub`, file kinds) · `06-native-interop.md` v0.2 (approved — `unsafe php` contract, E-WPX255–258)

> **What this document is:** the **normative syntax** of WPX v0.1 — every token, every production, the newline rule, the PHP-body lexer mode, precedence, and the syntax-error codes. It converts the approved design (03/04/05/06) into a grammar a parser can be written from, without adding language surface.
>
> **What it is not:** semantics (3.2), type checking (3.3), security rules (3.4), PHP output shapes (3.5), or supported-version policy (3.6). Where a rule is semantic, this document points to the owning milestone instead of deciding it again.

> **Draft notes (decisions taken here):**
> 1. **Statement termination is formal:** NEWLINE is a token; a deterministic suppression pass removes newlines that cannot end a statement (chains, open brackets, operators, commas). There are **no semicolons**. (D-62)
> 2. **`unsafe php` is captured as one raw token** by a PHP-state lexer (strings, comments, heredoc/nowdoc, `#[` attributes), never by counting raw `}`. PHP open/close tags inside the block are rejected. (D-65)
> 3. **String interpolation is not in v0.1** — resolving the 03 §3.2 / 04 §7 deferral; `+` concatenation remains the only form. (D-64)
> 4. **Brace disambiguation is LL(2):** `{ ident : … }` is a record literal, other braces are a block; `{}` is decided by position. (D-66)
> 5. **Syntax errors get their own range:** E-WPX100–119; 120–199 reserved. (D-67)

---

## 0. Milestone Template

| Field | Content |
|-------|---------|
| **Objective** | Define WPX v0.1 tokens and grammar precisely enough to implement a lexer/parser with no open syntax questions, including the PHP-body lexer mode that 06 §3.2 delegates here, and define valid vs. invalid syntax with stable error codes. |
| **Deliverables** | D-62…D-71 · lexical grammar · newline/continuation rule · `unsafe php` lexer algorithm · full EBNF for every approved construct · precedence table · valid/invalid examples · syntax-error registry E-WPX100–119 · traceability · Appendix A |
| **Dependencies** | ✅ 01 v0.3 · ✅ 02 v0.6 · ✅ 03 v0.3.3 · ✅ 04 v0.3 · ✅ 05 v0.3 · ✅ 06 v0.2 · **produces:** 3.2 semantics, 3.5 compilation rules, Phase 4.1 parser architecture, Phase 5.1 lexer/parser |
| **Acceptance criteria** | ① every construct in 03 §3–§4 and 05 §3.2 has a production ② no approved syntax is changed ③ `unsafe php` closing-brace lexing is fully specified (strings/comments/heredoc/nowdoc, no raw `}` counting) ④ newline rule is deterministic and illustrated ⑤ precedence is total ⑥ valid/invalid examples cover each error code ⑦ codes are single-meaning and outside existing ranges ⑧ section-ID citations only |
| **Testing** | Parse each approved example by hand against the grammar (§7) · walk the `unsafe php` state machine on adversarial bodies (§4.5) · run the newline-suppression table on the capstone's multi-line chains · failure matrix (§7.2) · review cycle |

---

## 1. Scope: Decides vs Defers

**Decides now:** token classes and keyword policy (§3) · newline/statement termination (§3.7) · PHP-body lexer mode (§4) · full EBNF (§5) · precedence (§6) · valid/invalid syntax (§7) · syntax-error codes E-WPX100–119 (§8).

**Defers:**

| Topic | Goes to |
|---|---|
| What each construct *means*; evaluation order; declaration vs. runtime behavior | **3.2 Language Semantics** |
| Type checking, inference, conversions, `==`/truthiness, record/query typing | **3.3 Type Rules** |
| Auto-escaping contexts, `unsafe php` output warnings, capability checks | **3.4 Security Semantics** |
| WPX→PHP shapes for every construct; generated file layout | **3.5 Compilation Rules** |
| Supported PHP/WordPress versions, backwards-compatibility policy | **3.6 Compatibility Rules** (also D-04) |
| Parser recovery strategy, diagnostic formatting, source maps | Phase 4.3 (Diagnostics) |
| Lexer/parser implementation language and libraries | Phase 4.1 / 5.1 (see also D-02) |
| Gutenberg `edit` half | Phase 8 (D-12) |
| String interpolation, block comments, non-empty map literals, named arguments | post-v0.1 (additive; §11) |

---

## 2. Decision Log — D-62 … D-71

| ID | Decision | Chosen | Where |
|----|----------|--------|-------|
| D-62 | Statement termination | **NEWLINE token + deterministic continuation suppression; one statement per line; no semicolons** | §3.7 |
| D-63 | Comments | **`//` line comments only** in v0.1; block comments are E-WPX113 | §3.3 |
| D-64 | String literals | **double-quoted, single-line, fixed escapes; no interpolation in v0.1** | §3.5 |
| D-65 | `unsafe php` lexing | **one RAW token, scanned in PHP lexical state; PHP tags forbidden; `$` outside is E-WPX111** | §4 |
| D-66 | Brace disambiguation | **LL(2): `{ ident : … }` = record; otherwise block; `{}` decided by position** | §5.11 |
| D-67 | Syntax-error range | **E-WPX100–119 allocated; 120–199 reserved** | §8 |
| D-68 | Identifier/keyword policy | **ASCII identifiers; hard keywords vs. contextual keywords; `_` reserved** | §3.4 |
| D-69 | Numeric literals | **signed integers only; no float literals (E-WPX110); decimals via `decimal("…")`** | §3.5 |
| D-70 | Template productions | **fixed grammar: `table of`, `columns`, elements `tag(attrs){…}`, `raw()`/`link()`; call-shaped items in templates are markup** | §5.9 |
| D-71 | Metadata separators | **`,` or newline in header/menu/attributes/postType; newline only in model/endpoint/class/block bodies** | §5.4–§5.5 |

**Cost classification:** keywords and separators are **cheap surface** (formatter/codemod; 03 §2.1). The newline rule (D-62) and the PHP-body lexer mode (D-65) are **locked**: changing them changes every source file or the native boundary. The no-interpolation decision (D-64) is **additive-later** — adding interpolation later cannot break existing programs.

---

## 3. Lexical Grammar

### 3.1 Source text

| Property | Rule |
|---|---|
| Encoding | **UTF-8**. A UTF-8 BOM is accepted and ignored. |
| Line endings | `LF` or `CRLF`; both produce one `NEWLINE` token. The compiler normalizes to `LF` internally. |
| Final newline | Optional. |
| Identifiers | **ASCII only** (§3.4). Non-ASCII text is legal only inside strings/comments and inside `unsafe php`. |
| Whitespace | Space (U+0020) and tab (U+0009) separate tokens; otherwise insignificant. |

### 3.2 Token classes

| Class | Examples | Notes |
|---|---|---|
| `IDENT` | `student`, `Student`, `MAX_PAGE`, `studentId` | `[A-Za-z_][A-Za-z0-9_]*`, `_` alone reserved |
| `INT` | `0`, `42` | unsigned decimal digits; a leading `-` is formed into a signed literal by the parser (§3.5); no separators, no float |
| `STRING` | `"Students"`, `"dashicons-groups"`, `""` | double-quoted, single-line |
| `NEWLINE` | end of line | subject to the suppression pass (§3.7) |
| Keyword | `fn`, `let`, `model`, `if`, … | matched case-sensitively (§3.4) |
| Operator/punctuation | `+ - * / == != <= >= < > = && \|\| ! ?? ? . , : => ( ) [ ] { }` | longest match (§3.6) |
| `RAW_PHP` | the body of `unsafe php { … }` | produced only by the PHP-mode lexer (§4) |
| `EOF` | end of file | parser sentinel |

### 3.3 Whitespace and comments (D-63)

```
comment   = "//", { any character except newline } ;
```

- A `//` comment runs to the end of the line; the `NEWLINE` is still emitted (so a comment-only line is a statement separator).
- `//` inside a string is text, not a comment.
- **Block comments are not part of v0.1.** `/*` produces **E-WPX113** with the hint *"use `//`"*. (Additive later; no evidence in 01/02/03.)
- A bare `#` outside `unsafe php` is **E-WPX113** with the same hint. `#[` is **E-WPX112** (PHP attributes).

### 3.4 Identifiers and keywords (D-68)

**Identifier:** `[A-Za-z_][A-Za-z0-9_]*`. `_` alone is the match wildcard and is **not** an identifier. A digit immediately followed by a letter is a malformed identifier (**E-WPX107**) unless it is a numeric form — `0x`/`0b`/`0o` prefixes, `.`/`e`/`E` continuations, or `_` separators — which are **E-WPX110** (§3.5). Non-ASCII identifier characters are **E-WPX107**.

**Hard keywords** (never identifiers):

`plugin` · `header` · `import` · `from` · `as` · `fn` · `let` · `const` · `pub` · `class` · `model` · `postType` · `endpoint` · `hook` · `filter` · `admin_page` · `block` · `unsafe` · `transaction` · `match` · `template` · `if` · `else` · `for` · `in` · `while` · `break` · `continue` · `return` · `true` · `false` · `null` · `self` · `_`

**Contextual keywords** (reserved only where the grammar lists them; usable as identifiers elsewhere):

`storage` · `table` · `post_meta` · `post_type` · `primary` · `default` · `auto` · `now` · `uuid` · `validate` · `required` · `email` · `permission` · `public` · `capability` · `csrf` · `core` · `form` · `ajax` · `custom` · `action` · `paginate` · `params` · `max` · `sanitize` · `content` · `menu` · `label` · `position` · `icon` · `title` · `category` · `attributes` · `render` · `columns` · `of` · `raw` · `link` · `php` · `version` · `name` · `slug` · `requires` · `api` · `drop_on_uninstall` · `show_ui` · `supports` · `show_in_rest` · `rest_base`

`success`/`failure` are ordinary identifiers in expressions (constructors) and literal markers only inside `match` patterns (04 D-28). The HTTP verbs `GET`/`HEAD`/`POST`/`PUT`/`PATCH`/`DELETE` are matched contextually only after `endpoint`.

**Built-in type names** (`int`, `string`, `bool`, `decimal`, `datetime`, `email`, `void`, `list`, `map`, `Result`) are **contextual** too: they are matched in type position, but remain legal identifiers elsewhere. `decimal(10, 2)` is a type production (§5.8), not a call.

**Deferred/rejected words.** The following words are recognized outside `unsafe php` and produce **E-WPX113** with a targeted hint instead of a confusing generic error:

| Word(s) | Hint |
|---|---|
| `try` `catch` `throw` `finally` | *WPX has no exceptions; use `Result<T>` + `?` / `match`* |
| `extends` `implements` `interface` `trait` | *inheritance/interfaces are not in v0.1 (04 D-25)* |
| `foreach` | *use `for x in list` or `for k in map.keys()`* |
| `switch` | *use `match`* |
| `do` | *use `while`* |
| `new` | *construct classes by name; Composer classes live in `unsafe php`* |
| `echo` `print` | *use a `template { … }` block* |
| `function` | *use `fn`* |
| `namespace` `use` | *WPX files are namespaced by package (05 §3.3)* |
| `#[` | *attributes are not in v0.1 (E-WPX112)* |
| `edit` | *Gutenberg `edit` is deferred to Phase 8 (D-12)* |

> **Naming note:** `postType` is the **one camelCase keyword** inherited from 03 §5. It is approved surface; changing it is cheap but requires a reviewed decision, so this grammar keeps it exactly.

### 3.5 Literals (D-64, D-69)

```
int      = [ "-" ], digit, { digit } ;
string   = '"', { string_char | escape }, '"' ;
escape   = "\\", ( '"' | "\\" | "n" | "t" | "r" | "u", "{", hex, { hex }, "}" ) ;
bool     = "true" | "false" ;
literal  = int | string | bool | "null" ;
```

- **Integers only.** A numeric form with `.`, an exponent (`1e3`), a base prefix (`0x10`), or a digit separator (`1_000`) is **E-WPX110** with the hint *"WPX has no float literals; use `decimal("1.5")`"* (type system: no `float`, 04 D-16). Any other digit immediately followed by a letter (`2x`) is E-WPX107 (§3.4).
- The lexer emits `-` as the subtraction token; `literal` accepts `"-", INT` only in prefix position. So `-1` is a signed literal (`x = -1`, `f(-1)`), while `a-1` is subtraction (`a` `-` `1`). **There is no general unary minus** in v0.1; `-x` is not an expression. (No approved example needs it.)
- **String literals are single-line.** An unescaped newline inside a string is **E-WPX101** (unterminated). Multi-line text is built with `+` or emitted by a template.
- **Escapes:** `\"`, `\\`, `\n`, `\t`, `\r`, `\u{1–6 hex}`. Any other escape is **E-WPX106**.
- **Single quotes are not WPX strings:** `'…'` is **E-WPX105** with the hint *"use double quotes"*. (`'…'` remains PHP syntax inside `unsafe php`.)
- **No interpolation.** `"Hello {name}"` is the literal characters `Hello {name}`; use `"Hello " + name`. This resolves the 03 §3.2 / 04 §7 deferral (D-64); interpolation can be added later without breaking existing strings.

### 3.6 Operators and punctuation

```
+  -  *  /  ==  !=  <=  >=  <  >  =  &&  ||  !  ??  ?  .  ,  :  =>  (  )  [  ]  {  }
```

- **Longest match:** `??` before `?`, `==` before `=`, `=>` before `=`, `<=`/`>=` before `<`/`>`.
- **`;` is not a WPX token.** It produces **E-WPX102** with the hint *"WPX uses newlines, not semicolons"*.
- `$` outside `unsafe php` is **E-WPX111** with the hint *"PHP variables (`$`) live only inside `unsafe php`"*.
- `<?`, `?>`, and `<?=` outside `unsafe php` are **E-WPX113** (PHP tags belong to the native block).
- `%`, `&`, `|`, `^`, `~`, `::`, `->`, and the shift forms `<<`/`>>` are not WPX operators and appear only inside `unsafe php`; outside the block they are **E-WPX113** (for `::`/`->`, the hint is *"use `.`"*). The one exception is `>>`: it lexes as **two `>` tokens** (never a shift), so nested generics such as `Result<map<string, decimal>>` close correctly.

### 3.7 Newlines and statement termination (D-62)

WPX has **one statement per line** and **no semicolons**. The lexer emits `NEWLINE`; a deterministic pass then removes newlines that cannot terminate a statement.

**Definitions** (tokens after comments are removed):

```
PREV_CONT = { "+", "-", "*", "/", "==", "!=", "<", "<=", ">=",
              "&&", "||", "??", ",", "=", ":", "=>", ".", "{", "(", "[",
              "return", "else" }
NEXT_CONT = { ".", "??", "&&", "||", ",", ")", "]", "}", "=>", "else" }
```

**Pass (linear, single scan):**

1. While inside `(` … `)` or `[` … `]`, **drop** every `NEWLINE`.
2. Otherwise, drop a `NEWLINE` if the previous non-newline token ∈ `PREV_CONT` **or** the next non-newline token ∈ `NEXT_CONT`.
3. Collapse consecutive `NEWLINE`s to one.
4. Keep every other `NEWLINE` as a statement separator.

**Consequences (representative; the chain/record cases appear in §7):**

| Source | Newline decision | Why |
|---|---|---|
| `return Student.where(…)`<br>`.select(…)` | dropped | next = `.` |
| `let x =`<br>`5` | dropped | prev = `=` |
| `Enrollment.create({`<br>`student: …` | dropped | inside `(`; also prev = `{` |
| `… .limit(50) as student`<br>`columns {` | **kept** | next = identifier |
| `}`<br>`else {` | dropped | next = `else` |
| `return`<br>`expr` | dropped | prev = `return` (expression continuation); `return` followed by `}` still has no expression |
| `student.save()?`<br>`let course = …` | **kept** | `?` finishes a postfix expression or nullable type; it is not in `PREV_CONT` |
| `ids: list<int>`<br>`name: string` | **kept** | `>` closes a type argument list; it is not an expression continuation |
| `a`<br>`-1` | **kept** — two statements; `-1` is a signed literal | put `-` at the end of the previous line for binary subtraction |
| `foo()`<br>`bar()` | **kept** | two statements; `bar()` is not a continuation |

**Statement rule:** a block is `{ NEWLINE* statement (NEWLINE+ statement)* NEWLINE* }`. Two statements on one line are **E-WPX109** (hint: *"put each statement on its own line"*). A single inline statement or body (`if x { return "" }`, `td { student.name }`) is legal because a block/body may contain one item with zero surrounding newlines.

> **Opening braces stay on the header line.** `{` is not in `NEXT_CONT`, and `)`/`]` are not in `PREV_CONT`, so a newline before a construct's `{` is kept and the construct fails. WPX uses K&R braces (`fn f(): T {`, `if x {`, `model M {`), matching every approved example. (After `else`, `=`, or `return`, the newline is already suppressed, so a block expression may start on the next line in those positions.)

> **Why `-` is not in `NEXT_CONT`:** a line beginning with `-1` is a signed literal (an expression statement), while allowing it as a continuation would make `a\n-1` ambiguous. Arithmetic continuations must put the operator at the **end** of the line (`a +\n b` is allowed via `PREV_CONT`; `a\n+ b` is not).
>
> **Why `>` is not in `PREV_CONT`:** the same character closes generic type arguments (`list<int>`, `Result<void>`). Treating a line-ending `>` as a continuation would swallow the next member (`ids: list<int>` followed by `name: string`). A line ending in `>` therefore ends at the type; a multi-line comparison using `>` must keep `a > b` on one line (or end the previous line with `>=`, which is unaffected). `<`, `<=`, and `>=` remain continuation tokens.

---

## 4. The PHP-Body Lexer Mode (`unsafe php`) (D-65)

06 §3.2 makes this a **Phase 3.1 obligation**: the closing brace of `unsafe php { … }` is found by **PHP lexical state**, never by counting raw `}`.

### 4.1 Trigger and capture

1. The lexer sees the hard keyword `unsafe`, then the contextual word `php`, then `{`.
2. Everything from just after that `{` to the matching `}` is captured as **one `RAW_PHP` token**, including newlines and comments.
3. The matching `}` is consumed; WPX lexing resumes at the next character.
4. The block is **opaque to the WPX lexer**: no WPX comments, strings, keywords, or newlines are recognized inside.

```
php_body = "{", RAW_PHP, "}" ;
```

### 4.2 PHP lexical states

The scanner starts in `CODE` with `depth = 1` (the opening `{` was consumed) and switches states only as PHP would:

| State | Entered by | Exits on | Braces counted? |
|---|---|---|---|
| `CODE` | default | — | **yes** (`{` +1, `}` −1) |
| `SQ` (single-quoted) | `'` | unescaped `'` (`\` escapes the next char) | no |
| `DQ` (double-quoted) | `"` | unescaped `"` (`\` escapes the next char) | no — interpolation braces stay inside the string |
| `HEREDOC` / `NOWDOC` | `<<<` | a line whose first non-space text is the closing label (optionally followed by `;`, `,`, `)`, or end of line) | no |
| `LINE_COMMENT` | `//` or `#` (but **not** `#[`) | newline | no |
| `BLOCK_COMMENT` | `/*` | `*/` | no |

- `#[` is a **PHP 8 attribute**, not a `#` comment: both characters are treated as `CODE`, and any braces in attribute arguments are counted normally.
- `<<<` is unambiguously a heredoc/nowdoc opener in PHP (the shift operator is `<<`).
- The heredoc label may be bare (`<<<TXT`), double-quoted (`<<<"TXT"`), or nowdoc (`<<<'TXT'`). The closing label may be indented (PHP 7.3+). `parse_label` consumes `<<<`, the optional quoted label, and the rest of the opening line; the body is then read in `HEREDOC` state.
- A `}` inside any of the non-code states does **not** change `depth`.

### 4.3 Forbidden tags and failures

| Situation | Code | Why |
|---|---|---|
| any `<?` (`<?php`, `<?=`, or a short `<?`) or `?>` **in `CODE` state** | **E-WPX103** | the block is emitted into an already-open PHP file; a mode switch would end the generated file's PHP region and print raw output |
| A tag appearing only inside a string/comment/heredoc | *allowed* | it is text, not a tag |
| EOF in `CODE` or `LINE_COMMENT` before `depth` reaches 0 | **E-WPX104** | unterminated `unsafe php` block |
| EOF while still in `SQ`/`DQ`/`HEREDOC`/`BLOCK_COMMENT` | **E-WPX113** | unterminated PHP string/heredoc/comment inside the block |
| `unsafe php` used as an expression (`let x = unsafe php { … }`) | **E-WPX115** | statement-only (06 D-50) |
| `unsafe php` at module level (outside a body) | **E-WPX114** | declaration-only modules (05 D-47) |
| `$`, `::`, `->`, `<?`, `?>` outside the block | **E-WPX111** / **E-WPX113** | native PHP is visually confined to the block (03 D-6) |

### 4.4 Algorithm (normative pseudocode)

```
scan_php_body(after_open_brace):
    depth = 1; state = CODE; body_start = cursor
    loop:
        if cursor == EOF:
            if state in {SQ, DQ, HEREDOC, BLOCK_COMMENT}: fail(E-WPX113)
            else: fail(E-WPX104)
        switch state:
            CODE:
                if peek(2) in {"<?", "?>"}: fail(E-WPX103)
                if char == "{": depth += 1; advance
                elif char == "}":
                    depth -= 1
                    if depth == 0: return RAW_PHP(body_start, cursor), cursor+1
                    advance
                elif char == "'": state = SQ; advance
                elif char == '"': state = DQ; advance
                elif char == "#" and next == "[": advance 2        # attribute
                elif char == "#" or peek(2) == "//": state = LINE_COMMENT; advance
                elif peek(2) == "/*": state = BLOCK_COMMENT; advance 2
                elif peek(3) == "<<<": state = HEREDOC; parse_label(); advance
                else: advance
            SQ:  if char == "\\": advance 2
                 elif char == "'": state = CODE; advance
                 else: advance
            DQ:  if char == "\\": advance 2
                 elif char == '"': state = CODE; advance
                 else: advance
            HEREDOC:
                 if at_line_start and closing_label_matches(): state = CODE; advance past label
                 else: advance
            LINE_COMMENT:
                 if char == "\n": state = CODE
                 advance
            BLOCK_COMMENT:
                 if peek(2) == "*/": state = CODE; advance 2
                 else: advance
```

The scan is **linear** in the size of the block and does not backtrack.

### 4.5 Worked trace (adversarial body)

```rust
unsafe php {
    // } a brace in a comment does not close the block
    $a = "text with } and {$x} interpolation";
    $b = 'single } quote';
    $c = <<<TXT
    heredoc } line
    TXT;
    /* } block comment */
    $calc = new \LegacyCalculator();
    return $calc->compute($a);
}
```

| Step | State | `depth` | Event |
|---|---|---|---|
| `// }` | `LINE_COMMENT` | 1 | `}` ignored |
| `"text … } … {$x}"` | `DQ` | 1 | every `}` ignored, including interpolation |
| `'single } quote'` | `SQ` | 1 | `}` ignored |
| `<<<TXT … TXT` | `HEREDOC` | 1 | `}` ignored; closing label at line start returns to `CODE` |
| `/* } */` | `BLOCK_COMMENT` | 1 | `}` ignored |
| `return …;` | `CODE` | 1 | ordinary code |
| final `}` | `CODE` | 1 → 0 | block closes |

### 4.6 Interaction with class rewriting

After capture, the compiler may re-lex `RAW_PHP` as **PHP tokens** for the two rewrites in 06 §3.3 (Composer vendoring; `WPX\*` helpers). That rewrite never changes WPX grammar and never rewrites text inside strings (06 D-51). Everything else is emitted byte-for-byte, except that the build normalizes line endings to `LF` (documented, not silent). `declare(strict_types=1)` is emitted by the generated file, not by the user (06 D-58).

---

## 5. Grammar (EBNF)

### 5.1 Notation

- `rule = … ;` — production.
- `{ x }` — zero or more; `[ x ]` — optional; `( x )` — grouping; `|` — alternative.
- `"literal"` — a terminal token; uppercase names (`NEWLINE`, `IDENT`, `INT`, `STRING`, `RAW_PHP`, `EOF`) are lexical tokens from §3–§4.
- `nl` abbreviates `NEWLINE` **after** the suppression pass of §3.7 (so at most one between statements).
- `(* … *)` — comment.
- Alternatives are ordered where noted; otherwise the grammar is LL(2) with the documented lookaheads (§5.11).
- **Empty construct bodies are admitted** (`header {}`, `endpoint GET "/x" {}`, `model M {}`). Required-content rules — header fields, `permission`, `storage`, at least one `match` arm — are **semantic** (3.2/3.4) so their own codes (E-WPX201, E-WPX233, …) fire instead of a generic syntax error.

### 5.2 Compilation units

```
file          = { nl }, ( app_file | module_file ) ;
app_file      = { import_decl, nl }, plugin_decl, { nl } ;
module_file   = { nl }, { import_decl, nl }, [ top_decl, { nl, top_decl } ], { nl } ;
```

- **App file:** imports at the top, then exactly one `plugin { }` (05 §3.2). E-WPX246 (not exactly one plugin) is semantic.
- **Module/library file:** imports, then declarations, no `plugin`/`header` (05 D-34). A file is one or the other; mixing is E-WPX246/E-WPX250 (semantic).
- Imports are legal only **before** declarations in a file (05 §3.2). The app entry's imports may also appear inside `plugin { }` (§5.3).
- Statements are not module productions. The parser recognizes a statement at file top level and reports **E-WPX114** (declaration-only modules, 05 D-47) instead of a generic E-WPX100.

### 5.3 Plugin container, header, imports

```
plugin_decl   = "plugin", IDENT, "{", { nl }, header_decl,
                { nl, import_decl },
                { nl, top_decl },
                { nl }, "}" ;

header_decl   = "header", "{", { nl }, [ header_entry,
                { meta_sep, header_entry }, [ "," ] ], { nl }, "}" ;
header_entry  = "name", ":", STRING
              | "slug", ":", STRING
              | "version", ":", STRING
              | "requires", ":", requirement, { ",", requirement }
              | "api", ":", "version", STRING
              | "drop_on_uninstall", ":", bool ;
requirement   = IDENT, STRING ;          (* php ">=8.1", wordpress ">=6.4" *)

import_decl   = "import", ( STRING
              | "{", IDENT, [ "as", IDENT ], { ",", IDENT, [ "as", IDENT ] }, "}",
                "from", source ) ;
source        = STRING | package_id ;
package_id    = IDENT, { ( "/" | "-" ), IDENT } ;   (* acme/student-core *)

meta_sep      = nl | "," ;
```

**Notes:**

- `header` is required and first inside `plugin` (03 §4.1; 05 D-35).
- `import "path.wpx"` = bare (include + register); `import { A, B as C } from …` = named (bind only) — 05 D-36. Bare package imports (`import "acme/x"`) parse but are E-WPX242 (semantic).
- Local paths are quoted strings ending in `.wpx`; package IDs may be quoted (`from "acme/student-core"`, 05 §3.2) or unquoted (`from acme/student-core`). A package ID is contiguous — whitespace inside it is rejected by the resolver (05 E-WPX242).
- `meta_sep` allows both the multi-line header of 03 and the inline comma form of 05 §4.1.
- Because `requires` uses `,` between requirements, a comma after a requirement always begins another requirement; end the `requires` line with a newline before the next header entry. (`name: "x", slug: "y"` remains valid inline: those entries have no internal comma list.)

### 5.4 Functions, classes, models

```
top_decl      = [ "pub" ], decl ;
decl          = fn_decl | class_decl | model_decl | posttype_decl
              | endpoint_decl | hook_decl | filter_decl | admin_page_decl | block_decl ;

fn_decl       = "fn", IDENT, "(", [ param_list ], ")", [ ":", type ], block ;
param_list    = param, { ",", param } ;
param         = IDENT, ":", type, [ "=", const_expr ] ;
const_expr    = literal ;

class_decl    = "class", IDENT, "{", { nl },
                [ class_member, { nl, class_member } ], { nl }, "}" ;
class_member  = field_decl | fn_decl ;
field_decl    = ( "let" | "const" ), IDENT, ":", type, [ "=", expr ] ;

model_decl    = "model", IDENT, "{", { nl },
                [ model_member, { nl, model_member } ], { nl }, "}" ;
model_member  = "storage", ":", ( "table" | "post_meta" )
              | "table", ":", STRING
              | "post_type", ":", STRING
              | model_field
              | fn_decl ;
model_field   = IDENT, ":", type, [ field_options ] ;
field_options = "{", { nl }, field_option, { ",", { nl }, field_option }, [ "," ], { nl }, "}" ;
field_option  = "primary"
              | "default", ":", literal
              | "auto", ":", ( "now" | "uuid" )
              | "validate", ":", constraint ;
```

**Notes:**

- `pub` (04 D-24) is allowed on any top-level declaration by the grammar; 05 §3.3 decides which declarations a library may export, and E-WPX250 rejects registrable constructs in libraries.
- Model metadata lines (`storage:`, `table:`, `post_type:`) are recognized **before** `model_field` (LL(1) by keyword + `:`); this resolves the `storage: table` case, where `table` would otherwise also parse as a type name.
- Model fields are declarations: **newline-separated only** (D-71). A field's option braces are inline (`{ primary }`, `{ default: "0" }`).
- `decimal(10, 2)` in a field is a `type` (§5.8), not a call.
- Business methods (`fn is_full(): bool`) are `model_member`s, matching 04 §3.8 and 03 §7's `course.is_full()`.
- **No constructor syntax:** fields are the constructor, positional in declaration order (04 §3.7). No `extends`/`implements` (04 D-25 → E-WPX113).

### 5.5 WordPress constructs

```
posttype_decl = "postType", STRING, "{", { nl }, [ posttype_entry,
                { meta_sep, posttype_entry }, [ "," ] ], { nl }, "}" ;
posttype_entry = "label", ":", STRING
               | "public", ":", bool
               | "show_ui", ":", bool
               | "supports", ":", list_lit
               | "show_in_rest", ":", bool
               | "rest_base", ":", STRING ;

endpoint_decl = "endpoint", http_method, STRING, "{", { nl }, [ endpoint_item,
                { nl, endpoint_item } ], { nl }, "}" ;
http_method   = "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE" ;
endpoint_item = permission_entry | csrf_entry | action_entry | paginate_entry
              | params_entry | sanitize_block | validate_block | statement ;
permission_entry = "permission", ":", ( "public" | capability_call ) ;
capability_call  = "capability", "(", STRING, ")" ;
csrf_entry    = "csrf", ":", ( "core" | "form" | "ajax" | "custom" ) ;
action_entry  = "action", ":", STRING ;
paginate_entry = "paginate", ":", "default", INT, ",", "max", INT ;
params_entry  = "params", ":", "{", { nl }, [ param, { ",", { nl }, param }, [ "," ] ], { nl }, "}" ;

sanitize_block = "sanitize", "{", { nl }, [ sanitize_entry,
                 { nl, sanitize_entry } ], { nl }, "}" ;
sanitize_entry = IDENT, ":", sanitizer ;
sanitizer      = IDENT, { ".", IDENT } ;          (* trim.strip_tags *)

validate_block = "validate", "{", { nl }, [ validate_entry,
                 { nl, validate_entry } ], { nl }, "}" ;
validate_entry = IDENT, ":", constraint ;
constraint     = c_atom, { [ "." ], c_atom } ;    (* dotted or space-joined *)
c_atom         = "required" | "email" | IDENT, "(", [ arg_list ], ")" ;

hook_decl     = "hook", IDENT, "(", [ param_list ], ")", block ;
filter_decl   = "filter", IDENT, "(", [ param_list ], ")", ":", type, block ;

admin_page_decl = "admin_page", STRING, "{", { nl }, [ admin_item,
                  { nl, admin_item } ], { nl }, "}" ;
admin_item    = "title", ":", STRING
              | permission_entry
              | menu_block
              | "content", template_body ;
menu_block    = "menu", "{", { nl }, [ menu_entry, { meta_sep, menu_entry }, [ "," ] ], { nl }, "}" ;
menu_entry    = "label", ":", STRING | "position", ":", INT | "icon", ":", STRING ;

block_decl    = "block", STRING, "{", { nl }, [ block_item,
                { nl, block_item } ], { nl }, "}" ;
block_item    = "title", ":", STRING
              | "category", ":", STRING
              | attributes_block
              | render_decl ;
attributes_block = "attributes", "{", { nl }, [ attribute_entry,
                   { meta_sep, attribute_entry }, [ "," ] ], { nl }, "}" ;
attribute_entry  = IDENT, ":", type, [ "=", literal ] ;
render_decl   = "render", "(", IDENT, ")", block ;
```

**Notes:**

- `endpoint` metadata lines are recognized by `IDENT ":"` at item start; the keyword set is fixed (`permission`, `csrf`, `action`, `paginate`, `params`). `csrf: custom`/`csrf: ajax` are completed by a sibling `action: "name"` line (03 §4.3); missing/invalid combinations are semantic (3.4).
- `paginate` owns `page`/`per_page`; `params` must not redeclare them when `paginate` is present (03 §4.3 — semantic check, not grammar).
- `sanitize` entries are **pipelines** (`trim.strip_tags`), not method calls (04 §3.11).
- `validate` accepts the two approved spellings — `required.length(2, 100)` (model/endpoint examples) and `required string(2, 100)` (03's endpoint/capstone). `[ "." ]` makes the separator optional; 3.2 will fix a canonical formatter spelling (Appendix A).
- `block` attributes may keep WordPress's camelCase spelling (`studentId`) — WP-defined names are exempt (03 §5).
- `render` takes the implicit `attributes` parameter by name; `edit` is not a v0.1 production (E-WPX113, Phase 8).

### 5.6 Statements

```
block          = "{", { nl }, [ statement, { nl, statement } ], { nl }, "}" ;
statement      = let_stmt | const_stmt | assign_stmt | return_stmt
               | if_stmt | for_stmt | while_stmt | break_stmt | continue_stmt
               | unsafe_stmt | transaction_stmt | expr_stmt ;

let_stmt       = "let", IDENT, [ ":", type ], "=", expr ;
const_stmt     = "const", IDENT, [ ":", type ], "=", expr ;
assign_stmt    = place, "=", expr ;
place          = ( IDENT | "self" ), { ".", IDENT | "[", expr, "]" } ;
return_stmt    = "return", [ expr ] ;
if_stmt        = "if", expr, block, { "else", "if", expr, block }, [ "else", block ] ;
for_stmt       = "for", IDENT, "in", expr, block ;
while_stmt     = "while", expr, block ;
break_stmt     = "break" ;
continue_stmt  = "continue" ;
unsafe_stmt    = "unsafe", "php", php_body ;
transaction_stmt = "transaction", block ;
expr_stmt      = expr ;
```

**Notes:**

- Assignment targets (`place`) are identifiers or `self`, with member/index access only — never a call. `x = y` is a statement, not an expression; **assignment does not yield a value**.
- `if`/`for`/`while`/`transaction` bodies are statement blocks; `template {}` is a different body (§5.9).
- `break`/`continue` are legal only inside loops (3.2 semantic).
- `match` is an expression; in statement position it is an `expr_stmt` (03 §3.4).
- A block may be used as an expression; its value is its last expression-statement (03 §3.4, §5.11).

### 5.7 Expressions and precedence

```
expr           = coalesce ;
coalesce       = or_expr, [ "??", coalesce ] ;              (* right-assoc *)
or_expr        = and_expr, { "||", and_expr } ;
and_expr       = equality, { "&&", equality } ;
equality       = comparison, { ( "==" | "!=" ), comparison } ;
comparison     = additive, { ( "<" | "<=" | ">" | ">=" ), additive } ;
additive       = multiplicative, { ( "+" | "-" ), multiplicative } ;
multiplicative = unary, { ( "*" | "/" ), unary } ;
unary          = [ "!" ], postfix ;
postfix        = primary, { ".", IDENT
                          | "[", expr, "]"
                          | "(", [ arg_list ], ")"
                          | "?" } ;
arg_list       = expr, { ",", expr } ;

primary        = literal
               | IDENT
               | "self"
               | "(", { nl }, expr, { nl }, ")"
               | list_lit
               | brace_expr
               | "match", expr, match_body
               | "template", template_body ;

list_lit       = "[", { nl }, [ expr, { ",", { nl }, expr }, [ "," ] ], { nl }, "]" ;
brace_expr     = record_lit | empty_lit | block ;           (* §5.11 *)
record_lit     = "{", { nl }, [ record_entry, { ",", { nl }, record_entry }, [ "," ] ], { nl }, "}" ;
empty_lit      = "{", { nl }, "}" ;                         (* empty map/record; context-typed by 3.3 *)
record_entry   = IDENT, ":", expr ;

match_body     = "{", { nl }, [ match_arm, { ",", { nl }, match_arm }, [ "," ] ], { nl }, "}" ;
match_arm      = pattern, "=>", expr ;
pattern        = literal | "_"
               | "success", "(", IDENT, ")"
               | "failure", "(", IDENT, ")" ;
```

**Notes:**

- The `?` postfix is **failure propagation** (03 §3.5); `T?` is the nullable type suffix (§5.8). Lexer longest-match keeps `??` distinct from `?`.
- `success(v)` / `failure(code, msg)` are ordinary call expressions (`IDENT` + `postfix "(" … ")"`); their context typing is 3.3. `success(x)` / `failure(x)` are the **only** constructor patterns (04 D-28).
- `match` subjects and patterns are exactly 04 §3.9: `int`, `string`, `bool`, `Result`, `T?` thereof; literal patterns, `_`, `success(x)`, `failure(x)`. Pattern **type** checks are 3.3; the grammar admits them.
- `empty_lit` has the same token shape as an empty `block`; position decides (§5.11): after `=>` it is an empty block, while in value position it is the empty literal that 3.3 types from context (04 §3.6).
- There are **no named arguments:** the parser recognizes `IDENT ":"` inside a call's `arg_list` and reports E-WPX113 with the hint *"use a record literal: `f({ x: 1 })`"* (not a generic E-WPX100). Calls are positional (03 §3.2).
- `true`/`false`/`null` are literals, not identifiers.

### 5.8 Types

```
type      = base_type, { "?" | "??" } ;   (* `??` in type position = two nullable suffixes *)
base_type = "decimal", "(", INT, ",", INT, ")"
          | IDENT, [ "<", type, { ",", type }, ">" ] ;
```

- Approved forms (04 D-16): `int`, `string`, `bool`, `decimal`, `decimal(p,s)`, `datetime`, `email`, `void`, `T?`, `list<T>`, `map<K,V>`, `Result<T>`, and instance/record types.
- `T??` parses and is normalized to `T?` (04 §3.6). The lexer emits `??` as one token (longest match); in **type position** the parser treats it as two nullable suffixes, while in expression position it remains the coalesce operator (§5.7).
- `void` is legal only as `Result<void>` (04 §3.6) — a type rule, not grammar.
- No `float`, no `any` (04 D-16/§3.12) — those are *identifiers* to the grammar and are rejected by 3.3. (`float` as a type name is a type-rule error, not a syntax error.)

### 5.9 Templates (D-70)

```
template_body  = "{", { nl }, [ template_item, { nl, template_item } ], { nl }, "}" ;
template_item  = table_block | columns_block | markup_element | template_output
               | unsafe_stmt | return_stmt ;

table_block    = "table", "of", expr, [ "as", IDENT ] ;
columns_block  = "columns", template_body ;

markup_element = IDENT, [ element_parens ], template_body
               | IDENT, element_parens ;
element_parens = "(", { nl }, [ attr_list | expr ], { nl }, ")" ;
attr_list      = attr, { ",", { nl }, attr } ;
attr           = IDENT, ":", expr ;
template_output = expr ;
```

**Rules:**

1. **A template body is markup, not a function body.** It contains `table of`/`columns` items, markup elements, and **output expressions** (`student.name`, `"text"`). Declarations, `if`/`for`/`while`, `let`, and `transaction` belong in the enclosing function body (03 §4.6's `render` example puts `let`/`if` outside `template {}`). The only statement forms admitted are `unsafe php` and `return` — admitted **so their own codes fire**: `unsafe php` in output position = E-WPX257, `return` inside a template = E-WPX256 (06 §3.2). Both are semantic rejections, not syntax errors.
2. **Call-shaped items are markup.** Inside a template, `IDENT ( … )` is an element/helper (`div(class: "…")`, `raw(x)`, `link(x)`), **not** an ordinary function call. Side effects belong in `unsafe php` or outside the template. `element_parens` is LL(2): `IDENT ":"` selects the attribute list (`class: "card"`), anything else is one expression argument (`raw(student.bio_html)`, `link(student.email)`).
3. **Bare expressions are output.** `student.name`, `"text"`, `1 + 2` are `template_output` and emit escaped text in HTML context (3.4).
4. **Element children** use the same `template_body` grammar: `div(class: "card") { student.name }`, `td { student.name }`.
5. **`table of`** takes an ordinary expression (the method chain) and may bind the row variable with `as name` — always explicit (03 §5). `columns { … }` is a fixed template tag whose children are `td` elements. `table of` / `columns` are matched before the generic element form (`table(...)` remains an ordinary HTML element).
6. **`raw(...)`/`link(...)`** are ordinary `markup_element`s by grammar; their escaping meanings are fixed in 3.4 (03 §4.5/§4.6, 02 Scenario 11).
7. A template body is **not** a statement block: `block` and `template_body` are distinct productions, so `content { … }` and `template { … }` never accept model/endpoint declarations.

### 5.10 `unsafe php`

```
unsafe_stmt = "unsafe", "php", php_body ;
php_body    = "{", RAW_PHP, "}" ;
```

The `RAW_PHP` token is produced only by the mode in §4. `unsafe php` is **statement-only** and **body-only** (06 D-50; E-WPX114/E-WPX115). Although `unsafe` appears in no expression or module production, the parser recognizes it there and emits E-WPX115 (expression position) or E-WPX114 (module level) instead of a generic E-WPX100. Its `return` interacts with compiler-owned flow (`transaction`, `template`) as E-WPX256 (06 §3.2; semantic, 3.4).

### 5.11 Brace disambiguation (D-66)

`{` starts five things: a statement block, a record literal, the empty literal, a `match` body, or a `template` body. The parser decides deterministically:

| Context | Decision |
|---|---|
| After `match <expr>` | `match_body` (mandatory) |
| After `template` / `content` / `columns` / `render(…)` / `if`/`for`/`while`/`transaction`/`else` | the construct's own body |
| In expression position after `=>` | **empty `{}` = block**; otherwise `{ IDENT ":" … }` = record, else block |
| In expression position after `=` / `(` / `,` / `return` | **empty `{}` = empty literal** (context-typed per 04 §3.6); otherwise `{ IDENT ":" … }` = record, else block |
| At statement start | `{}` is an empty block; `{ IDENT ":" … }` is a record expression statement; any other `{ … }` is a block expression |

The lookahead is at most **two tokens after the opening `{`** (`IDENT`, then `:`); a block is the fallback. There is no label syntax in WPX, so `IDENT ":"` inside braces is unambiguously a record key. This rule is why `success(_) => {}` (03 §4.4) is an empty **block**, while `Enrollment.create({ student: … })` is a record.

---

## 6. Precedence and Associativity

Highest → lowest:

| Level | Operators | Associativity | Notes |
|---|---|---|---|
| 1 | `.` `[]` `()` `?` | left | postfix; `?` binds to the preceding call/member |
| 2 | `!` | prefix | `bool` only (04 §3.4) |
| 3 | `*` `/` | left | decimal scale rules 03 §3.6d; div-by-zero 04 E-WPX232/236 |
| 4 | `+` `-` | left | `+` concatenates strings; decimal rules 03 §3.6d |
| 5 | `<` `<=` `>` `>=` | left | decimal/widening comparisons |
| 6 | `==` `!=` | left | strict; decimal numeric (03 §3.4/§3.6d); cross-type E-WPX235 |
| 7 | `&&` | left | `bool` only |
| 8 | `\|\|` | left | `bool` only |
| 9 | `??` | **right** | `a ?? b ?? c` = `a ?? (b ?? c)` (04 D-30) |

`=` is a **statement**, not an operator (no chained assignment). `=>` belongs to `match` arms only. There is no unary minus; a leading `-` is part of an integer literal. `:` is not an operator outside metadata, types, and records.

**Worked precedence:** `a + b * c == d && e ?? f` parses as `((((a + (b * c)) == d) && e) ?? f)`.

---

## 7. Valid and Invalid Syntax

### 7.1 Valid examples (drawn from approved docs)

> **Snippets are fragments.** A declaration belongs inside `plugin { … }` in an app entry, or at file top level in a library file (05 §3.2). Statement examples are shown inside an implied function body. Each fragment is syntactically valid in its implied context.

**7.1.1 Minimal plugin (03 §4.1).**

```rust
plugin Demo {
    header {
        name: "Demo"
        slug: "demo"
        version: "0.1.0"
        requires: php ">=8.1", wordpress ">=6.4"
        api: version "v1"
        drop_on_uninstall: false
    }

    fn hello(name: string): string {
        return "Hello " + name
    }
}
```

**7.1.2 Model + endpoint with metadata, sanitize/validate (03 §4.2–§4.3).**

```rust
model Student {
    storage: table
    table: "students"

    id: int { primary }
    name: string { validate: required.length(2, 100) }
    email: email { validate: required }
    balance: decimal(10, 2) { default: "0" }
    status: string { default: "active" }
    created_at: datetime { auto: now }
}

endpoint POST "/students" {
    permission: capability("edit_posts")
    csrf: core

    sanitize {
        name: trim.strip_tags
        email: lower.trim
    }
    validate {
        name: required string(2, 100)
        email: required email
    }

    return Student.create(validated())
}
```

**7.1.3 Multi-line method chain (03 §4.3) — newline suppression.**

```rust
return Student.where(Student.status == "active")
    .select(Student.id, Student.name, Student.email)
    .order(Student.created_at, Order.desc)
    .page(page, per_page)
```

**7.1.4 Multi-line record argument (03 §7).**

```rust
Enrollment.create({
    student: student.id,
    course: course.id,
})
```

**7.1.5 Inline single-statement blocks (03 §4.4/§4.6).**

```rust
if student == null { return "" }
```

**7.1.6 `match` with an empty block arm and a side-effect arm (03 §4.4).**

```rust
match Student.refresh(post_id) {
    success(_) => {},
    failure(e) => { error_log(e.message) },
}
```

**7.1.7 `unsafe php` with braces in comments/strings/heredoc (06 §3.2; §4.5).**

```rust
fn legacy_bonus(amount: decimal): decimal {
    unsafe php {
        // } ignored
        $text = "closing } inside a string";
        $doc = <<<TXT
        heredoc } line
        TXT;
        $legacy = new \LegacyCalculator();
        return $legacy->compute($amount);
    }
}
```

**7.1.8 Admin page with the fixed template grammar (03 §4.5).**

```rust
admin_page "students" {
    title: "Students"
    permission: capability("edit_posts")
    menu { label: "Students", position: 20, icon: "dashicons-groups" }

    content {
        table of Student.all()
            .order(Student.created_at, Order.desc)
            .limit(50) as student
        columns {
            td { student.name }
            td { link(student.email) }
            td { raw(student.bio_html) }
        }
    }
}
```

**7.1.9 Imports — bare and named with alias (05 §3.2).**

```rust
import "endpoints/students.wpx"
import { Student as CoreStudent } from "acme/student-core"
import { Student } from "../models/student.wpx"
```

**7.1.10 `postType` + `post_meta` pairing (03 §4.2).**

```rust
postType "student" {
    label: "Students"
    public: false
    show_ui: true
    supports: ["title", "editor"]
    show_in_rest: true
    rest_base: "students"
}

model StudentMeta {
    storage: post_meta
    post_type: "student"
    id: int { primary }
}
```

**7.1.11 Transaction with `?` and map literal (03 §7).**

```rust
fn enroll(student_id: int, course_id: int): Result<Enrollment> {
    transaction {
        let student = Student.lock(student_id)?
        let course = Course.find_or_fail(course_id)?

        if student.balance < course.fee {
            return failure("insufficient_balance", "Insufficient balance.")
        }

        student.balance = student.balance - course.fee
        student.save()?

        Enrollment.create({
            student: student.id,
            course: course.id,
        })?
    }

    return success(Enrollment.of(student_id, course_id))
}
```

### 7.2 Invalid examples (failure matrix)

| # | Snippet | Code | Meaning |
|---|---|---|---|
| 1 | `let x = 1;` | **E-WPX102** | semicolons are not WPX |
| 2 | `let x = 1 let y = 2` | **E-WPX109** | two statements on one line |
| 3 | `let x = "abc` (EOF) | **E-WPX101** | unterminated string |
| 4 | `let x = 'abc'` | **E-WPX105** | single-quoted string |
| 5 | `let x = "a\q"` | **E-WPX106** | invalid escape |
| 6 | `let class = 1` | **E-WPX108** | hard keyword as identifier |
| 7 | `let x = 1.5` | **E-WPX110** | float literal |
| 8 | `let x = $y` | **E-WPX111** | `$` outside `unsafe php` |
| 9 | `#[Route] fn f() {}` | **E-WPX112** | PHP attributes not in v0.1 |
| 10 | `try { … }` | **E-WPX113** | no exceptions; use `Result`/`match` |
| 11 | `f(x: 1)` | **E-WPX113** | named arguments removed; use a record literal |
| 12 | `/* comment */` | **E-WPX113** | block comments not in v0.1 |
| 13 | `foo()` at file top level | **E-WPX114** | module declarations only; statements need a body |
| 14 | `let x = unsafe php { return 1 }` | **E-WPX115** | `unsafe php` is a statement |
| 15 | `fn f() {` … EOF | **E-WPX116** | unbalanced delimiter |
| 16 | `unsafe php { ?> }` | **E-WPX103** | PHP close tag inside the block |
| 17 | `unsafe php {` … EOF | **E-WPX104** | unterminated `unsafe php` |
| 18 | `unsafe php { $s = "x; }` … EOF | **E-WPX113** | unterminated PHP string inside the block |
| 19 | `model M { id: int name: string }` | **E-WPX109** | two model members on one line |
| 20 | `endpoint GET /students { … }` | **E-WPX100** | path must be a string |
| 21 | `let x = -y` | **E-WPX100** | no unary minus (only signed literals) |
| 22 | `let 2x = 1` | **E-WPX107** | malformed identifier (digit-letter, not a numeric form) |
| 23 | `Student.where(…)?.select(…)` | *valid* | `?` then `.` is a legal postfix chain (E-WPX220 is semantic) |

> Row 23 is included deliberately: `)? .name` is syntactically valid even where 3.3 rejects it. Syntax and semantics stay separate.

---

## 8. Syntax-Error Registry (E-WPX100–119) (D-67)

All codes below are **compile-time syntax/lexing errors**; none is a warning. 120–199 are reserved for later Phase 3 milestones (no meaning assigned here).

| Code | Meaning | Typical trigger |
|---|---|---|
| **E-WPX100** | unexpected token / malformed construct | `endpoint GET /x`, `let x = -y`, missing `)`, `x = 1 = 2` |
| **E-WPX101** | unterminated string literal | string hits newline/EOF |
| **E-WPX102** | semicolon is not WPX syntax | `;` outside `unsafe php` |
| **E-WPX103** | PHP open/close tag inside `unsafe php` | `<?` (including `<?php`, `<?=`) or `?>` in code state |
| **E-WPX104** | unterminated `unsafe php` block | EOF before matching `}` |
| **E-WPX105** | single-quoted string | `'text'` in WPX source |
| **E-WPX106** | invalid escape sequence | `"\q"` |
| **E-WPX107** | invalid identifier | non-ASCII identifier; digit-letter sequence that is not a numeric form (`2x`) |
| **E-WPX108** | reserved keyword used as an identifier | `let class = 1`, `let _ = 1` |
| **E-WPX109** | missing statement separator | two statements/members on one line |
| **E-WPX110** | non-integer numeric literal | `1.5`, `1e3`, `0x10`, `1_000` |
| **E-WPX111** | `$` outside `unsafe php` | `let x = $y` |
| **E-WPX112** | PHP attribute syntax | `#[…]` outside `unsafe php` |
| **E-WPX113** | construct not in WPX v0.1 | block comment, `try`/`throw`, `extends`, `new`, `echo`, named argument, `edit`, unterminated PHP string inside a block |
| **E-WPX114** | statement at module level | `foo()` or `unsafe php {…}` at file top |
| **E-WPX115** | `unsafe php` used as an expression | `let x = unsafe php { … }` |
| **E-WPX116** | unbalanced delimiter / unexpected EOF | unclosed `{`, `(`, `[` |
| **E-WPX117–119** | *reserved* | — |
| **E-WPX120–199** | *reserved for later Phase 3 milestones* | — |

**Single-meaning rule (D-61 applied):** a code is used for one diagnostic class only; sub-cases carry hints, not new codes. Existing ranges 201–258 are untouched.

---

## 9. Determinism, Coverage, and Constraint Audit

### 9.1 Determinism and complexity

| Property | Argument |
|---|---|
| **LL(2)** | Every ambiguous choice is resolved by at most two lookahead tokens: `{ IDENT :` (record vs. block), `permission :` / `sanitize {` / `params :` vs. expression (endpoint metadata), `table of` vs. element `table` (template), `match expr {` (match body). No backtracking is required. |
| **Linear lexing** | Comments, strings, and the PHP-body scan each advance monotonically; no re-reading. |
| **Linear newline pass** | One forward scan; `PREV_CONT`/`NEXT_CONT` membership is O(1). |
| **No parser generator requirement** | The grammar is directly implementable as recursive descent (the Phase 4.1/5.1 plan). |

### 9.2 Constraint audit (01 §7 step 3 — design-level; untested)

| Constraint | Grammar-level check | Verdict |
|---|---|---|
| **C1 Safety** | `unsafe php` is visibly delimited and the only place `$`/`::`/`->`/PHP tags appear; output escaping constructs are grammatical (`raw`/`link` are visible); deny-by-default metadata is present (`permission`, `csrf`) | ✅ design / ⚠️ **untested** |
| **C2 Performance** | Lexing/parsing are linear; no runtime engine; the `unsafe php` scan is single-pass | ✅ design / ⚠️ **untested** |
| **C3 Power (never trapped)** | `unsafe php` accepts arbitrary PHP (subject only to tags/EOF); Composer classes parse; no construct requires rewriting the file | ✅ design / ⚠️ **untested** |
| **C4 Feasibility (veto)** | Grammar is LL(2) with documented lookaheads; the PHP-body mode is a small state machine; no approved syntax was changed | ✅ design / ⚠️ **untested** |

---

## 10. Traceability

| Production / rule | Source |
|---|---|
| `plugin`, `header`, `import` forms | 03 §4.1; 05 §3.2 |
| `model`, `storage`, `post_type`, field options | 03 §4.2; 04 D-31 |
| `postType` + metadata | 03 §4.2 |
| `endpoint`, methods, `permission`/`csrf`/`paginate`/`params` | 03 §4.3; 02 Scenarios 2/7 |
| `sanitize` pipeline / `validate` constraint | 03 §4.3; 04 §3.12 |
| `hook` / `filter` | 03 §4.4; 02 Scenario 3 |
| `admin_page`, `menu`, `content` | 03 §4.5; 02 Scenarios 5/11 |
| `block`, `attributes`, `render` | 03 §4.6; 02 Scenario 10; D-12 |
| `fn`, `let`, `const`, `class`, `self` | 03 §3.1–§3.3 |
| `if`/`else`, `for`, `while`, `break`, `continue`, `match` | 03 §3.4; 04 §3.9 |
| `Result<T>`, `success`/`failure`, `?`, `transaction` | 03 §3.5–§3.6; 04 §3.2/§3.6 |
| Type forms, records, patterns | 04 §3.1, §3.6, §3.9, §3.12 |
| Template grammar (`table of`, `columns`, elements, `raw`/`link`) | 03 §4.5–§4.6, §5; 02 Scenario 11 |
| `unsafe php` body lexing | 06 §3.2 (Phase 3.1 obligation); 02 §4.1 |
| `pub`, package IDs, aliases | 05 D-36/D-37 |
| `postType` naming and WP-defined camelCase | 03 §5 (naming rules) |

**Coverage check:** every construct named in 03 §3–§4 and every import form in 05 §3.2 has a production. The two constructs without a production are explicitly deferred by their owning docs: Gutenberg `edit` (Phase 8, D-12) and typed WP object wrappers (Phase 6, D-52).

---

## 11. Deferrals (honest list, with destinations)

| Deferred item | Destination |
|---|---|
| String interpolation (`"Hello {name}"`) | **post-v0.1** — D-64 decides *not now*; additive later (03 §3.2 / 04 §7 deferral resolved) |
| Block comments `/* … */` | post-v0.1 — D-63; `//` covers v0.1 |
| Non-empty map literals | post-v0.1 — v0.1 builds maps with `{}` + index assignment (04 §3.6); records cover fixed keys |
| Named arguments | post-v0.1 — 03 §3.2/04 §3.7; use records |
| Unary minus / negative expressions | post-v0.1 — signed integer literals only (D-69) |
| `edit` (Gutenberg half) | Phase 8 (D-12) |
| Typed WP object wrappers (`Post`, `User`, `Term`) | Phase 6 (D-52) |
| Parser error recovery, diagnostic UX | Phase 4.3 |
| Parser/lexer implementation | Phase 5.1 |
| `pub` on fields/members | post-v0.1 (04 D-25) |
| Additional `match` patterns | post-v0.1 (04 §7) |
| Non-ASCII identifiers | not planned; `unsafe php` is the escape hatch |
| Formatter's canonical constraint spelling | **3.2** (Appendix A) |

---

## 12. Acceptance Status (honest)

| Criterion | Status |
|---|---|
| Lexical grammar defined (encoding, comments, identifiers, keywords, literals, operators) | ✅ |
| Statement termination deterministic and illustrated | ✅ |
| `unsafe php` PHP-state lexer specified + adversarial trace | ✅ |
| Full EBNF for all approved constructs | ✅ |
| Type forms and patterns match 04 | ✅ |
| Template grammar fixed (`table of`/`columns`/elements/`raw`/`link`) | ✅ |
| Precedence/associativity total | ✅ |
| Valid/invalid examples cover all allocated codes | ✅ |
| Codes single-meaning and outside 201–258 | ✅ |
| No approved syntax changed / no new language feature added | ✅ (interpolation/block comments/float literals explicitly deferred/rejected) |
| Citations by section ID only | ✅ |
| Reviewed and approved by owner | ❌ not yet |
| Milestone 3.1 marked complete | ❌ not until approval |

---

## Appendix A — Issues found in approved docs (not changed here, or changed as noted)

1. **05 §4.1–§4.2 compact sketches use `;` and `…`.** `model Student { storage: table; … }` is illustrative compression, but a semicolon is **E-WPX102** and `…` is not a token. The grammar admits only the multi-line form. *Recommendation: reformat those sketches in 05's next revision; not edited in this grammar cycle to avoid touching approved content beyond the grammar's scope.*
2. **Two approved spellings of a validation chain.** 03 §4.2 uses `required.length(2, 100)` and 03 §4.3/§7 uses `required string(2, 100)`. The grammar accepts both (`constraint = c_atom { [ "." ] c_atom }`); **3.2 should fix one canonical formatter spelling** so documents and generated code do not drift.
3. **String interpolation deferral resolved here.** 03 §3.2 and 04 §7 deferred interpolation to 3.1; D-64 decides **no interpolation in v0.1**. This is a decision, not a doc defect; listed so reviewers can trace it.
4. **05 §4.1 inline `header { … }` example ends with `…`.** Illustrative only; the grammar's `header` admits the six approved fields, and their presence is a semantic requirement (3.2), not a syntax one.
5. **No contradictions found** between 03/04/05/06 and the grammar's construct set. `postType` remains the one camelCase keyword (03 §5); it is preserved exactly.

---

*Next: 3.2 Language Semantics — evaluation order, construct meaning, and the semantic checks this grammar deliberately leaves out (types, escape contexts, capability checks).*
