use wpx_ast::Span;
use wpx_diagnostics::{Diagnostic, Phase};
use crate::keyword::Keyword;
use crate::token::{Token, TokenKind, Trivia};

#[derive(Clone, Debug, PartialEq)]
enum PhpState {
    Code,
    Sq,
    Dq,
    Interp,
    InterpSq,
    InterpDq,
    Heredoc(String),
    Backtick,
    LineComment,
    BlockComment,
}

pub struct Lexer {
    src: Vec<char>,
    byte_offsets: Vec<usize>,
    pos: usize,
    file_id: u32,
    diags: Vec<Diagnostic>,
    trivia: Vec<Trivia>,
}

pub struct Lexed {
    pub tokens: Vec<Token>,
    pub diagnostics: Vec<Diagnostic>,
    pub trivia: Vec<Trivia>,
}

impl Lexer {
    pub fn lex(source: &str, file_id: u32) -> Lexed {
        let src_chars: Vec<char> = source.chars().collect();
        let mut byte_offsets = Vec::with_capacity(src_chars.len() + 1);
        let mut b = 0;
        for &c in &src_chars {
            byte_offsets.push(b);
            b += c.len_utf8();
        }
        byte_offsets.push(b);
        let mut lx = Lexer { src: src_chars, byte_offsets, pos: 0, file_id, diags: Vec::new(), trivia: Vec::new() };
        lx.lex_all()
    }

    fn span_from(&self, start: usize, end: usize) -> Span {
        let s = if start < self.byte_offsets.len() { self.byte_offsets[start] } else { *self.byte_offsets.last().unwrap_or(&0) };
        let e = if end < self.byte_offsets.len() { self.byte_offsets[end] } else { *self.byte_offsets.last().unwrap_or(&0) };
        Span::new(self.file_id, s as u32, e as u32)
    }
    fn cur(&self) -> Option<char> { self.src.get(self.pos).copied() }
    fn peek(&self, n: usize) -> Option<char> { self.src.get(self.pos + n).copied() }
    fn err(&mut self, code: &str, msg: &str, span: Span, hint: Option<&str>) {
        self.diags.push(Diagnostic::error(code, msg.to_string(), span, hint.map(|h| h.to_string()), Phase::Lex));
    }

    fn lex_all(&mut self) -> Lexed {
        if self.cur() == Some('\u{feff}') { self.pos += 1; }
        let mut raw_tokens: Vec<Token> = Vec::new();
        while let Some(c) = self.cur() {
            if c == ' ' || c == '\t' { self.pos += 1; continue; }
            if c == '\n' {
                let sp = self.span_from(self.pos, self.pos + 1);
                raw_tokens.push(Token { kind: TokenKind::Newline, span: sp });
                self.pos += 1;
                continue;
            }
            if c == '\r' {
                let start = self.pos;
                self.pos += 1;
                if self.cur() == Some('\n') { self.pos += 1; }
                let sp = self.span_from(start, self.pos);
                raw_tokens.push(Token { kind: TokenKind::Newline, span: sp });
                continue;
            }
            if c == '/' && self.peek(1) == Some('/') {
                self.pos += 2;
                let mut content = String::new();
                while let Some(ch) = self.cur() {
                    if ch == '\n' || ch == '\r' { break; }
                    content.push(ch);
                    self.pos += 1;
                }
                self.trivia.push(Trivia::Comment(content));
                continue;
            }
            if c == '/' && self.peek(1) == Some('*') {
                let sp = self.span_from(self.pos, self.pos + 2);
                self.err("E-WPX117", "block comments are deferred; use `//`", sp, Some("use `//`"));
                self.pos += 2;
                while let Some(ch) = self.cur() {
                    if ch == '*' && self.peek(1) == Some('/') { self.pos += 2; break; }
                    self.pos += 1;
                }
                continue;
            }
            if c == '"' { raw_tokens.push(self.scan_string()); continue; }
            if c == '\'' {
                let start = self.pos;
                self.pos += 1;
                let mut s = String::new();
                while let Some(ch) = self.cur() {
                    if ch == '\n' || ch == '\r' { break; }
                    if ch == '\'' { self.pos += 1; break; }
                    if ch == '\\' {
                        s.push(ch);
                        self.pos += 1;
                        if let Some(n) = self.cur() { s.push(n); self.pos += 1; }
                        continue;
                    }
                    s.push(ch);
                    self.pos += 1;
                }
                let sp = self.span_from(start, self.pos);
                self.err("E-WPX105", "single-quoted string", sp, Some("use double quotes"));
                raw_tokens.push(Token { kind: TokenKind::Str(s), span: sp });
                continue;
            }
            if c == ';' {
                let sp = self.span_from(self.pos, self.pos + 1);
                self.err("E-WPX102", "semicolon is not WPX syntax", sp, Some("WPX uses newlines, not semicolons"));
                self.pos += 1;
                continue;
            }
            if c == '$' {
                let sp = self.span_from(self.pos, self.pos + 1);
                self.err("E-WPX111", "$ outside unsafe php", sp, Some("PHP variables ($) live only inside unsafe php"));
                self.pos += 1;
                continue;
            }
            if c == '#' {
                if self.peek(1) == Some('[') {
                    let sp = self.span_from(self.pos, self.pos + 2);
                    self.err("E-WPX112", "PHP attributes not in v0.1", sp, None);
                    self.pos += 2;
                } else {
                    let sp = self.span_from(self.pos, self.pos + 1);
                    self.err("E-WPX118", "# is a PHP-ism WPX never has", sp, Some("use `//`"));
                    self.pos += 1;
                }
                continue;
            }
            if c == '@' || c == '\\' || c == '%' || c == '^' || c == '~' {
                let sp = self.span_from(self.pos, self.pos + 1);
                self.err("E-WPX118", "native PHP outside unsafe php", sp, Some("native PHP lives in unsafe php"));
                self.pos += 1;
                continue;
            }
            if c == '`' {
                let sp = self.span_from(self.pos, self.pos + 1);
                self.err("E-WPX118", "backtick shell exec is PHP-only", sp, Some("native PHP lives in unsafe php"));
                self.pos += 1;
                while let Some(ch) = self.cur() {
                    if ch == '\\' { self.pos += 1; if self.cur().is_some() { self.pos += 1; } continue; }
                    if ch == '`' { self.pos += 1; break; }
                    self.pos += 1;
                }
                continue;
            }
            if c == '&' && self.peek(1) != Some('&') {
                let sp = self.span_from(self.pos, self.pos + 1);
                self.err("E-WPX118", "& is not a WPX operator", sp, Some("native operators live in unsafe php"));
                self.pos += 1;
                continue;
            }
            if c == '|' && self.peek(1) != Some('|') {
                let sp = self.span_from(self.pos, self.pos + 1);
                self.err("E-WPX118", "| is not a WPX operator", sp, Some("native operators live in unsafe php"));
                self.pos += 1;
                continue;
            }
            if c == '<' && self.peek(1) == Some('<') {
                let sp = self.span_from(self.pos, self.pos + 2);
                self.err("E-WPX118", "<< is not a WPX operator", sp, Some("native operators live in unsafe php"));
                self.pos += 2;
                continue;
            }
            if c == '<' && self.peek(1) == Some('?') {
                let sp = self.span_from(self.pos, self.pos + 2);
                self.err("E-WPX118", "PHP tags belong only inside unsafe php", sp, Some("PHP tags belong only inside unsafe php"));
                self.pos += 2;
                continue;
            }
            if c == '?' && self.peek(1) == Some('>') {
                let sp = self.span_from(self.pos, self.pos + 2);
                self.err("E-WPX118", "PHP tags belong only inside unsafe php", sp, Some("PHP tags belong only inside unsafe php"));
                self.pos += 2;
                continue;
            }
            if c == '-' && self.peek(1) == Some('>') {
                let sp = self.span_from(self.pos, self.pos + 2);
                self.err("E-WPX118", "-> is not a WPX operator", sp, Some("use ."));
                self.pos += 2;
                continue;
            }
            if c == ':' && self.peek(1) == Some(':') {
                let sp = self.span_from(self.pos, self.pos + 2);
                self.err("E-WPX118", ":: is not a WPX operator", sp, Some("use ."));
                self.pos += 2;
                continue;
            }
            if c.is_ascii_digit() { raw_tokens.push(self.scan_number()); continue; }
            if c.is_ascii_alphabetic() || c == '_' {
                let start = self.pos;
                while let Some(d) = self.cur() {
                    if d.is_ascii_alphanumeric() || d == '_' { self.pos += 1; } else { break; }
                }
                let name: String = self.src[start..self.pos].iter().collect();
                let sp = self.span_from(start, self.pos);
                if name == "unsafe" {
                    if let Some(ts) = self.try_consume_php_body(start, sp) {
                        for t in ts { raw_tokens.push(t); }
                        continue;
                    }
                }
                self.check_word(&name, sp);
                if let Some(kw) = Keyword::from_str(&name) {
                    raw_tokens.push(Token { kind: TokenKind::Keyword(kw), span: sp });
                } else {
                    raw_tokens.push(Token { kind: TokenKind::Ident(name), span: sp });
                }
                continue;
            }
            if !c.is_ascii() && c.is_alphabetic() {
                let start = self.pos;
                while let Some(d) = self.cur() {
                    if d.is_alphanumeric() || d == '_' { self.pos += 1; } else { break; }
                }
                let sp = self.span_from(start, self.pos);
                self.err("E-WPX107", "non-ASCII identifier", sp, None);
                raw_tokens.push(Token { kind: TokenKind::Ident("".to_string()), span: sp });
                continue;
            }
            raw_tokens.push(self.scan_punct());
        }
        raw_tokens.push(Token { kind: TokenKind::Eof, span: self.span_from(self.pos, self.pos) });
        let tokens = self.suppress_newlines(raw_tokens);
        Lexed { tokens, diagnostics: self.diags.clone(), trivia: self.trivia.clone() }
    }

    fn check_word(&mut self, name: &str, sp: Span) {
        let (code, hint): (&str, Option<&str>) = match name {
            "extends" | "implements" | "interface" | "trait" => ("E-WPX117", Some("inheritance/interfaces are not in v0.1")),
            "edit" => ("E-WPX117", Some("Gutenberg edit is deferred to Phase 8")),
            "try" | "catch" | "throw" | "finally" => ("E-WPX118", Some("WPX has no exceptions; use Result<T> + ? / match")),
            "foreach" => ("E-WPX118", Some("use for x in list or for k in map.keys()")),
            "switch" => ("E-WPX118", Some("use match")),
            "do" => ("E-WPX118", Some("use while")),
            "new" => ("E-WPX118", Some("construct classes by name; Composer classes live in unsafe php")),
            "echo" | "print" => ("E-WPX118", Some("use a template { ... } block")),
            "function" => ("E-WPX118", Some("use fn")),
            "namespace" | "use" => ("E-WPX118", Some("WPX files are namespaced by package")),
            _ => return,
        };
        self.err(code, "deferred or PHP-only construct", sp, hint);
    }

    fn skip_ws_comments(&mut self) {
        loop {
            match self.cur() {
                Some(' ') | Some('\t') | Some('\n') | Some('\r') => { self.pos += 1; }
                Some('/') if self.peek(1) == Some('/') => {
                    while let Some(ch) = self.cur() {
                        if ch == '\n' || ch == '\r' { break; }
                        self.pos += 1;
                    }
                }
                _ => break,
            }
        }
    }

    fn try_consume_php_body(&mut self, unsafe_start: usize, unsafe_span: Span) -> Option<Vec<Token>> {
        let saved = self.pos;
        self.skip_ws_comments();
        let php_start = self.pos;
        let mut name = String::new();
        while let Some(d) = self.cur() {
            if d.is_ascii_alphanumeric() || d == '_' { name.push(d); self.pos += 1; } else { break; }
        }
        if name != "php" { self.pos = saved; return None; }
        let php_end = self.pos;
        self.skip_ws_comments();
        if self.cur() != Some('{') { self.pos = saved; return None; }
        let open_brace = self.pos;
        self.pos += 1;
        let body_start = self.pos;
        let (raw, mut diags) = self.scan_php_body();
        self.diags.append(&mut diags);
        let body_end = if self.pos > body_start { self.pos - 1 } else { self.pos };
        let close_pos = body_end;
        let _ = unsafe_start;
        Some(vec![
            Token { kind: TokenKind::Keyword(Keyword::Unsafe), span: unsafe_span },
            Token { kind: TokenKind::Ident("php".to_string()), span: self.span_from(php_start, php_end) },
            Token { kind: TokenKind::LBrace, span: self.span_from(open_brace, open_brace + 1) },
            Token { kind: TokenKind::RawPhp(raw), span: self.span_from(body_start, body_end) },
            Token { kind: TokenKind::RBrace, span: self.span_from(close_pos, close_pos + 1) },
        ])
    }

    fn scan_php_body(&mut self) -> (String, Vec<Diagnostic>) {
        let start_pos = self.pos;
        let mut raw = String::new();
        let mut depth: i32 = 1;
        let mut state = PhpState::Code;
        let mut interp_depth: i32 = 0;
        loop {
            if self.pos >= self.src.len() {
                let sp = self.span_from(start_pos, self.pos);
                let code = if matches!(state, PhpState::Code | PhpState::LineComment) { "E-WPX104" } else { "E-WPX119" };
                let msg = if code == "E-WPX104" { "unterminated unsafe php block" } else { "unterminated PHP string/comment/heredoc/backtick inside unsafe php" };
                return (raw, vec![Diagnostic::error(code, msg.to_string(), sp, None, Phase::Lex)]);
            }
            let c = self.src[self.pos];
            let st = state.clone();
            match st {
                PhpState::Code => {
                    if (c == '<' && self.peek(1) == Some('?')) || (c == '?' && self.peek(1) == Some('>')) {
                        let sp = self.span_from(self.pos, self.pos + 2);
                        return (raw, vec![Diagnostic::error("E-WPX103", "PHP tag inside unsafe php".to_string(), sp, None, Phase::Lex)]);
                    }
                    if c == '{' { depth += 1; raw.push(c); self.pos += 1; continue; }
                    if c == '}' {
                        depth -= 1;
                        if depth == 0 { self.pos += 1; return (raw, vec![]); }
                        raw.push(c); self.pos += 1; continue;
                    }
                    if c == '\'' { state = PhpState::Sq; raw.push(c); self.pos += 1; continue; }
                    if c == '"' { state = PhpState::Dq; raw.push(c); self.pos += 1; continue; }
                    if c == '`' { state = PhpState::Backtick; raw.push(c); self.pos += 1; continue; }
                    if c == '#' && self.peek(1) == Some('[') { raw.push_str("#["); self.pos += 2; continue; }
                    if c == '#' || (c == '/' && self.peek(1) == Some('/')) { state = PhpState::LineComment; raw.push(c); self.pos += 1; continue; }
                    if c == '/' && self.peek(1) == Some('*') { state = PhpState::BlockComment; raw.push_str("/*"); self.pos += 2; continue; }
                    if c == '<' && self.peek(1) == Some('<') && self.peek(2) == Some('<') {
                        raw.push_str("<<<");
                        self.pos += 3;
                        while matches!(self.cur(), Some(' ') | Some('\t')) { raw.push(self.cur().unwrap()); self.pos += 1; }
                        let mut label = String::new();
                        if matches!(self.cur(), Some('"') | Some('\'')) {
                            let q = self.cur().unwrap();
                            raw.push(q); self.pos += 1;
                            while let Some(ch) = self.cur() {
                                if ch == q { break; }
                                label.push(ch); raw.push(ch); self.pos += 1;
                            }
                            if self.cur() == Some(q) { raw.push(q); self.pos += 1; }
                        } else {
                            while let Some(ch) = self.cur() {
                                if ch.is_ascii_alphanumeric() || ch == '_' { label.push(ch); raw.push(ch); self.pos += 1; } else { break; }
                            }
                        }
                        while let Some(ch) = self.cur() {
                            if ch == '\n' { break; }
                            raw.push(ch); self.pos += 1;
                        }
                        state = PhpState::Heredoc(label);
                        continue;
                    }
                    raw.push(c); self.pos += 1;
                }
                PhpState::Sq => {
                    if c == '\\' {
                        raw.push(c); self.pos += 1;
                        if self.pos < self.src.len() { raw.push(self.src[self.pos]); self.pos += 1; }
                        continue;
                    }
                    if c == '\'' { state = PhpState::Code; }
                    raw.push(c); self.pos += 1;
                }
                PhpState::Dq => {
                    if c == '\\' {
                        raw.push(c); self.pos += 1;
                        if self.pos < self.src.len() { raw.push(self.src[self.pos]); self.pos += 1; }
                        continue;
                    }
                    if c == '"' { state = PhpState::Code; raw.push(c); self.pos += 1; continue; }
                    if (c == '{' && self.peek(1) == Some('$')) || (c == '$' && self.peek(1) == Some('{')) {
                        state = PhpState::Interp; interp_depth = 1;
                        raw.push(c); raw.push(self.src[self.pos + 1]); self.pos += 2;
                        continue;
                    }
                    raw.push(c); self.pos += 1;
                }
                PhpState::Interp => {
                    if c == '{' { interp_depth += 1; raw.push(c); self.pos += 1; continue; }
                    if c == '}' {
                        interp_depth -= 1; raw.push(c); self.pos += 1;
                        if interp_depth == 0 { state = PhpState::Dq; }
                        continue;
                    }
                    if c == '"' { state = PhpState::InterpDq; raw.push(c); self.pos += 1; continue; }
                    if c == '\'' { state = PhpState::InterpSq; raw.push(c); self.pos += 1; continue; }
                    raw.push(c); self.pos += 1;
                }
                PhpState::InterpDq => {
                    if c == '\\' {
                        raw.push(c); self.pos += 1;
                        if self.pos < self.src.len() { raw.push(self.src[self.pos]); self.pos += 1; }
                        continue;
                    }
                    if c == '"' { state = PhpState::Interp; }
                    raw.push(c); self.pos += 1;
                }
                PhpState::InterpSq => {
                    if c == '\\' {
                        raw.push(c); self.pos += 1;
                        if self.pos < self.src.len() { raw.push(self.src[self.pos]); self.pos += 1; }
                        continue;
                    }
                    if c == '\'' { state = PhpState::Interp; }
                    raw.push(c); self.pos += 1;
                }
                PhpState::Backtick => {
                    if c == '\\' {
                        raw.push(c); self.pos += 1;
                        if self.pos < self.src.len() { raw.push(self.src[self.pos]); self.pos += 1; }
                        continue;
                    }
                    if c == '`' { state = PhpState::Code; }
                    raw.push(c); self.pos += 1;
                }
                PhpState::Heredoc(label) => {
                    if !label.is_empty() && (self.pos == 0 || self.src[self.pos - 1] == '\n') {
                        let mut j = self.pos;
                        while j < self.src.len() && (self.src[j] == ' ' || self.src[j] == '\t') { j += 1; }
                        if j + label.len() <= self.src.len() {
                            let cand: String = self.src[j..j + label.len()].iter().collect();
                            let after = j + label.len();
                            let ok_next = after >= self.src.len() || !(self.src[after].is_ascii_alphanumeric() || self.src[after] == '_');
                            if cand == label && ok_next {
                                for k in self.pos..after { raw.push(self.src[k]); }
                                self.pos = after;
                                state = PhpState::Code;
                                continue;
                            }
                        }
                    }
                    raw.push(c); self.pos += 1;
                }
                PhpState::LineComment => {
                    if c == '?' && self.peek(1) == Some('>') {
                        let sp = self.span_from(self.pos, self.pos + 2);
                        return (raw, vec![Diagnostic::error("E-WPX103", "PHP close tag in line comment".to_string(), sp, None, Phase::Lex)]);
                    }
                    raw.push(c); self.pos += 1;
                    if c == '\n' { state = PhpState::Code; }
                }
                PhpState::BlockComment => {
                    if c == '*' && self.peek(1) == Some('/') {
                        raw.push_str("*/"); self.pos += 2; state = PhpState::Code; continue;
                    }
                    raw.push(c); self.pos += 1;
                }
            }
        }
    }

    fn suppress_newlines(&mut self, tokens: Vec<Token>) -> Vec<Token> {
        fn is_prev_cont(k: &TokenKind) -> bool {
            matches!(k, TokenKind::Plus | TokenKind::Minus | TokenKind::Star | TokenKind::Slash | TokenKind::EqEq | TokenKind::NotEq | TokenKind::Lt | TokenKind::LtEq | TokenKind::GtEq | TokenKind::AndAnd | TokenKind::OrOr | TokenKind::QuestionQuestion | TokenKind::Comma | TokenKind::Eq | TokenKind::Colon | TokenKind::FatArrow | TokenKind::Dot | TokenKind::LBrace | TokenKind::LParen | TokenKind::LBracket | TokenKind::Keyword(Keyword::Return) | TokenKind::Keyword(Keyword::Else))
        }
        fn is_next_cont(k: &TokenKind) -> bool {
            matches!(k, TokenKind::Dot | TokenKind::QuestionQuestion | TokenKind::AndAnd | TokenKind::OrOr | TokenKind::Comma | TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace | TokenKind::FatArrow | TokenKind::Keyword(Keyword::Else))
        }
        let mut out: Vec<Token> = Vec::new();
        let mut stack: Vec<char> = Vec::new();
        let mut prev_non_nl: Option<TokenKind> = None;
        let mut i = 0;
        while i < tokens.len() {
            let tok = &tokens[i];
            if tok.kind == TokenKind::Newline {
                let mut j = i + 1;
                while j < tokens.len() && tokens[j].kind == TokenKind::Newline { j += 1; }
                let next_kind: Option<&TokenKind> = tokens.get(j).map(|t| &t.kind);
                let innermost = stack.last().copied();
                let drop = (innermost == Some('(') || innermost == Some('['))
                    || prev_non_nl.as_ref().map(|k| is_prev_cont(k)).unwrap_or(false)
                    || next_kind.map(|k| is_next_cont(k)).unwrap_or(false);
                if !drop {
                    let already = matches!(out.last().map(|t| &t.kind), Some(TokenKind::Newline));
                    if !already { out.push(tok.clone()); }
                }
                i = j;
                continue;
            }
            match tok.kind {
                TokenKind::LParen => stack.push('('),
                TokenKind::LBracket => stack.push('['),
                TokenKind::LBrace => stack.push('{'),
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    let want = match tok.kind { TokenKind::RParen => '(', TokenKind::RBracket => '[', _ => '{' };
                    if stack.last() == Some(&want) {
                        stack.pop();
                    } else {
                        self.err("E-WPX116", "unbalanced delimiter", tok.span, None);
                        if let Some(pos) = stack.iter().rposition(|&c| c == want) { stack.remove(pos); }
                    }
                }
                TokenKind::Eof => {
                    if !stack.is_empty() {
                        self.err("E-WPX116", "unbalanced delimiter / unexpected EOF", tok.span, None);
                    }
                }
                _ => {}
            }
            prev_non_nl = Some(tok.kind.clone());
            out.push(tok.clone());
            i += 1;
        }
        out
    }

    fn scan_number(&mut self) -> Token {
        let start = self.pos;
        while let Some(c) = self.cur() {
            if c.is_ascii_digit() { self.pos += 1; } else { break; }
        }
        let digits_end = self.pos;
        let digits: String = self.src[start..digits_end].iter().collect();
        let next = self.cur();
        let mut bad110 = false;
        if next == Some('.') {
            if let Some(d) = self.peek(1) {
                if d.is_ascii_digit() {
                    bad110 = true;
                    self.pos += 1;
                    while let Some(c) = self.cur() { if c.is_ascii_digit() { self.pos += 1; } else { break; } }
                }
            }
        }
        if matches!(next, Some('e') | Some('E')) && !bad110 {
            bad110 = true;
            self.pos += 1;
            if matches!(self.cur(), Some('+') | Some('-')) { self.pos += 1; }
            while let Some(c) = self.cur() { if c.is_ascii_digit() { self.pos += 1; } else { break; } }
        }
        if digits == "0" && matches!(next, Some('x') | Some('X') | Some('b') | Some('B') | Some('o') | Some('O')) && !bad110 {
            bad110 = true;
            self.pos += 1;
            while let Some(c) = self.cur() { if c.is_ascii_alphanumeric() || c == '_' { self.pos += 1; } else { break; } }
        }
        if bad110 {
            let sp = self.span_from(start, self.pos);
            self.err("E-WPX110", "non-integer numeric literal", sp, Some("WPX has no float literals; use decimal(\"1.5\")"));
            return Token { kind: TokenKind::Int("0".to_string()), span: sp };
        }
        if next == Some('_') {
            self.pos += 1;
            while let Some(c) = self.cur() { if c.is_ascii_alphanumeric() || c == '_' { self.pos += 1; } else { break; } }
            let sp = self.span_from(start, self.pos);
            self.err("E-WPX110", "non-integer numeric literal", sp, Some("WPX has no float literals; use decimal(\"1.5\")"));
            return Token { kind: TokenKind::Int("0".to_string()), span: sp };
        }
        if let Some(c) = next {
            if c.is_ascii_alphabetic() {
                self.pos += 1;
                while let Some(cc) = self.cur() { if cc.is_ascii_alphanumeric() || cc == '_' { self.pos += 1; } else { break; } }
                let sp = self.span_from(start, self.pos);
                self.err("E-WPX107", "malformed numeric/identifier", sp, None);
                return Token { kind: TokenKind::Int("0".to_string()), span: sp };
            }
        }
        Token { kind: TokenKind::Int(digits), span: self.span_from(start, digits_end) }
    }

    fn scan_string(&mut self) -> Token {
        let start = self.pos;
        self.pos += 1;
        let mut s = String::new();
        loop {
            match self.cur() {
                None => {
                    let sp = self.span_from(start, self.pos);
                    self.err("E-WPX101", "unterminated string literal", sp, None);
                    return Token { kind: TokenKind::Str(s), span: sp };
                }
                Some('\n') | Some('\r') => {
                    let sp = self.span_from(start, self.pos);
                    self.err("E-WPX101", "unterminated string literal", sp, None);
                    return Token { kind: TokenKind::Str(s), span: sp };
                }
                Some('"') => { self.pos += 1; break; }
                Some('\\') => {
                    let esc_start = self.pos;
                    self.pos += 1;
                    match self.cur() {
                        None => break,
                        Some('"') => { s.push('"'); self.pos += 1; }
                        Some('\\') => { s.push('\\'); self.pos += 1; }
                        Some('n') => { s.push('\n'); self.pos += 1; }
                        Some('t') => { s.push('\t'); self.pos += 1; }
                        Some('r') => { s.push('\r'); self.pos += 1; }
                        Some('u') => {
                            self.pos += 1;
                            if self.cur() != Some('{') {
                                let sp = self.span_from(esc_start, self.pos);
                                self.err("E-WPX106", "invalid escape sequence", sp, None);
                                continue;
                            }
                            self.pos += 1;
                            let mut hex = String::new();
                            while let Some(h) = self.cur() {
                                if h == '}' { break; }
                                if h == '\n' || h == '\r' { break; }
                                hex.push(h);
                                self.pos += 1;
                            }
                            if self.cur() == Some('}') { self.pos += 1; } else {
                                let sp = self.span_from(esc_start, self.pos);
                                self.err("E-WPX106", "invalid escape sequence", sp, None);
                                continue;
                            }
                            let valid = !hex.is_empty() && hex.len() <= 6 && hex.chars().all(|c| c.is_ascii_hexdigit());
                            if !valid {
                                let sp = self.span_from(esc_start, self.pos);
                                self.err("E-WPX106", "invalid escape sequence", sp, None);
                                continue;
                            }
                            match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                                Some(ch) => s.push(ch),
                                None => {
                                    let sp = self.span_from(esc_start, self.pos);
                                    self.err("E-WPX106", "invalid escape sequence", sp, None);
                                }
                            }
                        }
                        Some(o) => {
                            let sp = self.span_from(esc_start, self.pos + 1);
                            self.err("E-WPX106", "invalid escape sequence", sp, None);
                            s.push(o);
                            self.pos += 1;
                        }
                    }
                }
                Some(c) => { s.push(c); self.pos += 1; }
            }
        }
        let sp = self.span_from(start, self.pos);
        Token { kind: TokenKind::Str(s), span: sp }
    }

    fn scan_punct(&mut self) -> Token {
        let start = self.pos;
        let c = self.cur().unwrap();
        let (kind, len): (TokenKind, usize) = match c {
            '+' => (TokenKind::Plus, 1),
            '-' => (TokenKind::Minus, 1),
            '*' => (TokenKind::Star, 1),
            '/' => (TokenKind::Slash, 1),
            '(' => (TokenKind::LParen, 1),
            ')' => (TokenKind::RParen, 1),
            '[' => (TokenKind::LBracket, 1),
            ']' => (TokenKind::RBracket, 1),
            '{' => (TokenKind::LBrace, 1),
            '}' => (TokenKind::RBrace, 1),
            ',' => (TokenKind::Comma, 1),
            '.' => (TokenKind::Dot, 1),
            ':' => (TokenKind::Colon, 1),
            '?' => {
                if self.peek(1) == Some('?') { (TokenKind::QuestionQuestion, 2) } else { (TokenKind::Question, 1) }
            }
            '!' => {
                if self.peek(1) == Some('=') { (TokenKind::NotEq, 2) } else { (TokenKind::Bang, 1) }
            }
            '=' => {
                if self.peek(1) == Some('=') { (TokenKind::EqEq, 2) }
                else if self.peek(1) == Some('>') { (TokenKind::FatArrow, 2) }
                else { (TokenKind::Eq, 1) }
            }
            '<' => {
                if self.peek(1) == Some('=') { (TokenKind::LtEq, 2) } else { (TokenKind::Lt, 1) }
            }
            '>' => {
                if self.peek(1) == Some('=') { (TokenKind::GtEq, 2) } else { (TokenKind::Gt, 1) }
            }
            '&' => {
                if self.peek(1) == Some('&') { (TokenKind::AndAnd, 2) } else { (TokenKind::Ident("&".to_string()), 1) }
            }
            '|' => {
                if self.peek(1) == Some('|') { (TokenKind::OrOr, 2) } else { (TokenKind::Ident("|".to_string()), 1) }
            }
            _ => (TokenKind::Ident(c.to_string()), 1),
        };
        self.pos += len;
        Token { kind, span: self.span_from(start, self.pos) }
    }
}
