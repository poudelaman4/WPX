use wpx_ast::*;
use wpx_diagnostics::{Diagnostic, Phase};
use wpx_lexer::keyword::Keyword;
use wpx_lexer::{Lexer, Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    file_id: u32,
    diags: Vec<Diagnostic>,
    capped: bool,
    parse_count: usize,
    nest_depth: usize,
    chain_count: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum BraceCtx {
    Value,
    AfterArrow,
}

impl Parser {
    pub fn parse(source: &str, file_id: u32) -> Result<CompilationUnit, Vec<Diagnostic>> {
        let lexed = Lexer::lex(source, file_id);
        let mut p = Parser { tokens: lexed.tokens, pos: 0, file_id, diags: lexed.diagnostics, capped: false, parse_count: 0, nest_depth: 0, chain_count: 0 };
        let unit = p.parse_compilation_unit();
        if p.diags.is_empty() { Ok(unit) } else { Err(p.diags) }
    }

    fn cur_ref(&self) -> &TokenKind {
        self.tokens.get(self.pos).map(|t| &t.kind).unwrap_or(&TokenKind::Eof)
    }
    fn peek_kind(&self, n: usize) -> TokenKind {
        self.tokens.get(self.pos + n).map(|t| t.kind.clone()).unwrap_or(TokenKind::Eof)
    }
    fn cur_span(&self) -> Span {
        self.tokens.get(self.pos).map(|t| t.span).unwrap_or(Span::new(self.file_id, 0, 0))
    }
    fn prev_span(&self) -> Span {
        if self.pos > 0 { self.tokens[self.pos - 1].span } else { self.cur_span() }
    }
    fn at_eof(&self) -> bool { matches!(self.cur_ref(), TokenKind::Eof) }
    fn is_nl(&self) -> bool { matches!(self.cur_ref(), TokenKind::Newline) }
    fn skip_nl(&mut self) { while self.is_nl() { self.pos += 1; } }
    fn eat_kind(&mut self, kind: &TokenKind) -> bool {
        if self.cur_ref() == kind { self.pos += 1; true } else { false }
    }
    fn error(&mut self, code: &str, msg: &str, span: Span, hint: Option<&str>) {
        if self.capped { return; }
        if self.parse_count >= 50 {
            self.diags.push(Diagnostic::error("E-WPX100", "too many errors; file abandoned".to_string(), span, None, Phase::Parse));
            self.capped = true;
            return;
        }
        self.parse_count += 1;
        self.diags.push(Diagnostic::error(code, msg.to_string(), span, hint.map(|h| h.to_string()), Phase::Parse));
    }
    fn error_cur(&mut self, code: &str, msg: &str, hint: Option<&str>) {
        let sp = self.cur_span();
        self.error(code, msg, sp, hint);
    }
    fn expect_kind(&mut self, kind: &TokenKind, what: &str) -> bool {
        if self.eat_kind(kind) { true } else {
            self.error_cur("E-WPX100", &format!("expected {}", what), None);
            false
        }
    }
    fn expect_ident_word(&mut self, word: &str) -> bool {
        if let TokenKind::Ident(s) = self.cur_ref() {
            if s == word { self.pos += 1; return true; }
        }
        self.error_cur("E-WPX100", &format!("expected `{}`", word), None);
        false
    }
    fn peek_ident(&self, word: &str) -> bool {
        matches!(self.cur_ref(), TokenKind::Ident(s) if s == word)
    }
    fn peek_ident_at(&self, off: usize, word: &str) -> bool {
        matches!(self.peek_kind(off), TokenKind::Ident(s) if s == word)
    }
    fn eat_ident_word(&mut self, word: &str) -> bool {
        if self.peek_ident(word) { self.pos += 1; true } else { false }
    }

    fn expect_ident(&mut self) -> Ident {
        match self.cur_ref().clone() {
            TokenKind::Ident(s) => { let sp = self.cur_span(); self.pos += 1; Ident::new(s, sp) }
            TokenKind::Keyword(k) => {
                let sp = self.cur_span();
                self.error("E-WPX108", "reserved keyword used as an identifier", sp, None);
                self.pos += 1;
                Ident::new(keyword_str(&k), sp)
            }
            _ => {
                let sp = self.cur_span();
                self.error_cur("E-WPX100", "expected identifier", None);
                Ident::new("", sp)
            }
        }
    }

    fn expect_string(&mut self) -> String {
        match self.cur_ref().clone() {
            TokenKind::Str(s) => { self.pos += 1; s }
            TokenKind::Ident(s) => {
                self.error_cur("E-WPX100", "expected quoted string", Some("package IDs and paths are quoted strings"));
                self.pos += 1;
                s
            }
            _ => { self.error_cur("E-WPX100", "expected quoted string", Some("package IDs and paths are quoted strings")); String::new() }
        }
    }

    fn parse_signed(&mut self, digits: &str, neg: bool, span: Span) -> i64 {
        match digits.parse::<u128>() {
            Ok(mag) => {
                let v: i128 = if neg { -(mag as i128) } else { mag as i128 };
                if v < i64::MIN as i128 || v > i64::MAX as i128 {
                    self.error("E-WPX100", "integer literal out of range", span, None);
                    0
                } else {
                    v as i64
                }
            }
            Err(_) => {
                self.error("E-WPX100", "integer literal out of range", span, None);
                0
            }
        }
    }

    fn parse_int_token(&mut self) -> i64 {
        match self.cur_ref().clone() {
            TokenKind::Int(s) => {
                let sp = self.cur_span();
                self.pos += 1;
                match s.parse::<i64>() {
                    Ok(v) => v,
                    Err(_) => { self.error("E-WPX100", "integer literal out of range", sp, None); 0 }
                }
            }
            _ => { self.error_cur("E-WPX100", "expected integer", None); 0 }
        }
    }

    fn parse_bool(&mut self) -> bool {
        match self.cur_ref() {
            TokenKind::Keyword(Keyword::True) => { self.pos += 1; true }
            TokenKind::Keyword(Keyword::False) => { self.pos += 1; false }
            _ => {
                let _ = self.parse_literal();
                false
            }
        }
    }

    fn parse_literal(&mut self) -> Literal {
        match self.cur_ref().clone() {
            TokenKind::Keyword(Keyword::True) => { self.pos += 1; Literal::Bool(true) }
            TokenKind::Keyword(Keyword::False) => { self.pos += 1; Literal::Bool(false) }
            TokenKind::Keyword(Keyword::Null) => { self.pos += 1; Literal::Null }
            TokenKind::Str(s) => { self.pos += 1; Literal::Str(s) }
            TokenKind::Int(s) => {
                let sp = self.cur_span();
                self.pos += 1;
                match s.parse::<i64>() { Ok(v) => Literal::Int(v), Err(_) => { self.error("E-WPX100", "integer literal out of range", sp, None); Literal::Int(0) } }
            }
            TokenKind::Minus => {
                let sp = self.cur_span();
                self.pos += 1;
                match self.cur_ref().clone() {
                    TokenKind::Int(s) => {
                        self.pos += 1;
                        Literal::Int(self.parse_signed(&s, true, sp))
                    }
                    _ => {
                        self.error("E-WPX100", "no unary minus (only signed literals)", sp, Some("use 0 - x"));
                        Literal::Int(0)
                    }
                }
            }
            _ => { self.error_cur("E-WPX100", "expected literal", None); Literal::Null }
        }
    }

    fn sync_line(&mut self) {
        while !self.at_eof() && !self.is_nl() && !matches!(self.cur_ref(), TokenKind::RBrace) {
            self.pos += 1;
        }
        if self.is_nl() { self.pos += 1; }
    }

    fn after_item_sep(&mut self, context_rbrace: bool) {
        if self.at_eof() { return; }
        if matches!(self.cur_ref(), TokenKind::RBrace) && context_rbrace { return; }
        if self.is_nl() { self.skip_nl(); return; }
        self.error_cur("E-WPX109", "missing statement separator", Some("put each statement on its own line"));
        self.sync_line();
    }

    fn parse_compilation_unit(&mut self) -> CompilationUnit {
        self.skip_nl();
        let start = self.cur_span();
        let mut imports = Vec::new();
        while matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Import)) {
            imports.push(self.parse_import());
            if self.is_nl() { self.skip_nl(); }
            else if self.at_eof() { break; }
            else if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Import) | TokenKind::Keyword(Keyword::Plugin)) {
                self.error_cur("E-WPX109", "missing statement separator", Some("put each statement on its own line"));
            }
        }
        self.skip_nl();
        if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Plugin)) {
            let plugin = self.parse_plugin();
            let end = self.prev_span();
            CompilationUnit::App(AppFile { imports, plugin, span: Span::merge(start, end) })
        } else {
            let mut decls = Vec::new();
            loop {
                self.skip_nl();
                if self.at_eof() { break; }
                let before = self.pos;
                if self.is_top_decl_start() {
                    decls.push(self.parse_top_decl(false));
                    if self.is_nl() { self.skip_nl(); }
                    else if !self.at_eof() {
                        self.error_cur("E-WPX109", "missing statement separator", Some("put each statement on its own line"));
                        self.sync_line();
                    }
                } else if self.is_statement_start() {
                    self.error_cur("E-WPX114", "statement at module level", Some("declaration-only modules"));
                    let _ = self.parse_statement();
                    self.sync_line();
                } else {
                    self.error_cur("E-WPX100", "unexpected token at module level", None);
                    self.sync_line();
                }
                if self.pos == before && !self.at_eof() { self.pos += 1; }
            }
            let end = self.prev_span();
            CompilationUnit::Module(ModuleFile { imports, decls, span: Span::merge(start, end) })
        }
    }

    fn parse_plugin(&mut self) -> PluginDecl {
        let start = self.cur_span();
        self.pos += 1;
        let name = self.expect_ident();
        self.expect_kind(&TokenKind::LBrace, "`{` after plugin name");
        self.skip_nl();
        let header = if self.peek_ident("header") {
            self.parse_header()
        } else {
            self.error_cur("E-WPX100", "expected header in plugin", None);
            HeaderDecl { entries: vec![], span: self.cur_span() }
        };
        let mut imports = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Import)) {
                imports.push(self.parse_import());
                continue;
            }
            break;
        }
        let mut decls = Vec::new();
        loop {
            self.skip_nl();
            if self.at_eof() || matches!(self.cur_ref(), TokenKind::RBrace) { break; }
            let before = self.pos;
            if self.is_top_decl_start() {
                decls.push(self.parse_top_decl(false));
                if self.is_nl() { self.skip_nl(); }
                else if !matches!(self.cur_ref(), TokenKind::RBrace) && !self.at_eof() {
                    self.error_cur("E-WPX109", "missing statement separator", Some("put each statement on its own line"));
                    self.sync_line();
                }
            } else if self.is_statement_start() {
                self.error_cur("E-WPX114", "statement at module level", Some("declaration-only modules"));
                let _ = self.parse_statement();
                self.sync_line();
            } else {
                self.error_cur("E-WPX100", "unexpected token in plugin", None);
                self.sync_line();
            }
            if self.pos == before && !self.at_eof() && !matches!(self.cur_ref(), TokenKind::RBrace) { self.pos += 1; }
        }
        self.skip_nl();
        self.expect_kind(&TokenKind::RBrace, "`}`");
        PluginDecl { name, header, imports, decls, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_header(&mut self) -> HeaderDecl {
        let start = self.cur_span();
        self.pos += 1;
        self.expect_kind(&TokenKind::LBrace, "`{` after header");
        self.skip_nl();
        let mut entries = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
            let estart = self.cur_span();
            if self.peek_ident("name") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.expect_string();
                entries.push(HeaderEntry::Name { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("slug") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.expect_string();
                entries.push(HeaderEntry::Slug { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("version") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.expect_string();
                entries.push(HeaderEntry::Version { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("requires") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let mut reqs = Vec::new();
                loop {
                    let target = match self.cur_ref().clone() {
                        TokenKind::Ident(s) => { self.pos += 1; s }
                        _ => { self.error_cur("E-WPX100", "expected requirement target", None); String::new() }
                    };
                    let constraint = self.expect_string();
                    reqs.push(Requirement { target, constraint });
                    if self.eat_kind(&TokenKind::Comma) {
                        if matches!(self.cur_ref(), TokenKind::Ident(_)) && matches!(self.peek_kind(1), TokenKind::Str(_)) {
                            continue;
                        } else { break; }
                    }
                    break;
                }
                entries.push(HeaderEntry::Requires { requirements: reqs, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("api") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                self.expect_ident_word("version");
                let v = self.expect_string();
                entries.push(HeaderEntry::ApiVersion { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("drop_on_uninstall") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.parse_bool();
                entries.push(HeaderEntry::DropOnUninstall { value: v, span: Span::merge(estart, self.prev_span()) });
            } else {
                self.error_cur("E-WPX100", "unknown header entry", None);
                self.sync_line();
                continue;
            }
            if self.eat_kind(&TokenKind::Comma) {
                self.skip_nl();
                continue;
            }
            if self.is_nl() { self.skip_nl(); continue; }
            if matches!(self.cur_ref(), TokenKind::RBrace) { break; }
            if self.at_eof() { break; }
            self.error_cur("E-WPX100", "expected header separator", None);
            self.sync_line();
        }
        self.expect_kind(&TokenKind::RBrace, "`}`");
        HeaderDecl { entries, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_import(&mut self) -> ImportDecl {
        let start = self.cur_span();
        self.pos += 1;
        match self.cur_ref().clone() {
            TokenKind::Str(s) => {
                self.pos += 1;
                ImportDecl::Bare { source: s, span: Span::merge(start, self.prev_span()) }
            }
            TokenKind::LBrace => {
                self.pos += 1;
                self.skip_nl();
                let mut names = Vec::new();
                loop {
                    if matches!(self.cur_ref(), TokenKind::RBrace) { break; }
                    let n = self.expect_ident();
                    let alias = if self.eat_kind(&TokenKind::Keyword(Keyword::As)) { Some(self.expect_ident()) } else { None };
                    names.push(ImportName { name: n, alias });
                    self.skip_nl();
                    if self.eat_kind(&TokenKind::Comma) {
                        self.skip_nl();
                        if matches!(self.cur_ref(), TokenKind::RBrace) {
                            self.error_cur("E-WPX100", "expected import name after `,`", None);
                            break;
                        }
                        continue;
                    }
                    break;
                }
                self.expect_kind(&TokenKind::RBrace, "`}`");
                self.expect_ident_word("from");
                let source = self.expect_string();
                ImportDecl::Named { names, source, span: Span::merge(start, self.prev_span()) }
            }
            _ => {
                self.error_cur("E-WPX100", "expected import source", Some("package IDs are quoted strings"));
                ImportDecl::Bare { source: String::new(), span: start }
            }
        }
    }

    fn is_top_decl_start(&self) -> bool {
        matches!(self.cur_ref(),
            TokenKind::Keyword(Keyword::Pub) | TokenKind::Keyword(Keyword::Fn) | TokenKind::Keyword(Keyword::Class) | TokenKind::Keyword(Keyword::Model) | TokenKind::Keyword(Keyword::Endpoint) | TokenKind::Keyword(Keyword::Const) | TokenKind::Keyword(Keyword::Let))
            || matches!(self.cur_ref(), TokenKind::Ident(s) if matches!(s.as_str(), "postType" | "taxonomy" | "hook" | "filter" | "admin_page" | "block" | "component"))
    }

    fn is_statement_start(&self) -> bool {
        matches!(self.cur_ref(),
            TokenKind::Keyword(Keyword::Let) | TokenKind::Keyword(Keyword::Const) | TokenKind::Keyword(Keyword::Return)
            | TokenKind::Keyword(Keyword::If) | TokenKind::Keyword(Keyword::For) | TokenKind::Keyword(Keyword::While)
            | TokenKind::Keyword(Keyword::Break) | TokenKind::Keyword(Keyword::Continue) | TokenKind::Keyword(Keyword::Unsafe)
            | TokenKind::Keyword(Keyword::Transaction) | TokenKind::Keyword(Keyword::Match) | TokenKind::Keyword(Keyword::Template)
            | TokenKind::Keyword(Keyword::True) | TokenKind::Keyword(Keyword::False) | TokenKind::Keyword(Keyword::Null)
            | TokenKind::Keyword(Keyword::Self_) | TokenKind::Keyword(Keyword::Underscore)
            | TokenKind::Ident(_) | TokenKind::Str(_) | TokenKind::Int(_) | TokenKind::Minus | TokenKind::Bang
            | TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace)
    }

    fn parse_top_decl(&mut self, _in_class: bool) -> TopDecl {
        let public = self.eat_kind(&TokenKind::Keyword(Keyword::Pub));
        match self.cur_ref().clone() {
            TokenKind::Keyword(Keyword::Const) | TokenKind::Keyword(Keyword::Let) => {
                let start = self.cur_span();
                let is_const = matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Const));
                self.pos += 1;
                let name = if !is_const && matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Underscore)) {
                    let sp = self.cur_span();
                    self.pos += 1;
                    Ident::new("_", sp)
                } else {
                    self.expect_ident()
                };
                let ty = if self.eat_kind(&TokenKind::Colon) { Some(self.parse_type()) } else { None };
                self.expect_kind(&TokenKind::Eq, "`=`");
                let value = self.parse_expr();
                TopDecl::ModuleBinding(ModuleBinding { public, is_const, name, ty, value, span: Span::merge(start, self.prev_span()) })
            }
            TokenKind::Keyword(Keyword::Fn) => TopDecl::Fn(self.parse_fn_decl(public)),
            TokenKind::Keyword(Keyword::Class) => TopDecl::Class(self.parse_class_decl(public)),
            TokenKind::Keyword(Keyword::Model) => TopDecl::Model(self.parse_model_decl(public)),
            TokenKind::Keyword(Keyword::Endpoint) => TopDecl::Endpoint(self.parse_endpoint_decl(public)),
            TokenKind::Ident(s) if s == "postType" => TopDecl::PostType(self.parse_posttype_decl(public)),
            TokenKind::Ident(s) if s == "taxonomy" => TopDecl::Taxonomy(self.parse_taxonomy_decl(public)),
            TokenKind::Ident(s) if s == "hook" => TopDecl::Hook(self.parse_hook_decl(public)),
            TokenKind::Ident(s) if s == "filter" => TopDecl::Filter(self.parse_filter_decl(public)),
            TokenKind::Ident(s) if s == "admin_page" => TopDecl::AdminPage(self.parse_admin_page_decl(public)),
            TokenKind::Ident(s) if s == "block" => TopDecl::Block(self.parse_block_decl(public)),
            TokenKind::Ident(s) if s == "component" => TopDecl::Component(self.parse_component_decl(public)),
            _ => {
                self.error_cur("E-WPX100", "expected declaration", None);
                let sp = self.cur_span();
                TopDecl::Fn(FnDecl { public, name: Ident::new("", sp), params: vec![], return_type: None, body: Block { statements: vec![], span: sp }, span: sp })
            }
        }
    }

    fn parse_params_parens(&mut self) -> Vec<Param> {
        let mut params = Vec::new();
        if !self.eat_kind(&TokenKind::LParen) {
            self.error_cur("E-WPX100", "expected `(`", None);
            return params;
        }
        self.skip_nl();
        if self.eat_kind(&TokenKind::RParen) { return params; }
        loop {
            params.push(self.parse_param());
            self.skip_nl();
            if self.eat_kind(&TokenKind::Comma) {
                self.skip_nl();
                if matches!(self.cur_ref(), TokenKind::RParen) {
                    self.error_cur("E-WPX100", "expected parameter after `,`", None);
                    break;
                }
                continue;
            }
            break;
        }
        self.skip_nl();
        self.expect_kind(&TokenKind::RParen, "`)`");
        params
    }

    fn parse_param(&mut self) -> Param {
        let start = self.cur_span();
        let name = self.expect_ident();
        self.expect_kind(&TokenKind::Colon, "`:`");
        let ty = self.parse_type();
        let default = if self.eat_kind(&TokenKind::Eq) { Some(self.parse_literal()) } else { None };
        Param { name, ty, default, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_fn_decl(&mut self, public: bool) -> FnDecl {
        let start = self.cur_span();
        self.pos += 1;
        let name = self.expect_ident();
        let params = self.parse_params_parens();
        let return_type = if self.eat_kind(&TokenKind::Colon) { Some(self.parse_type()) } else { None };
        let body = self.parse_block();
        FnDecl { public, name, params, return_type, body, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_class_decl(&mut self, public: bool) -> ClassDecl {
        let start = self.cur_span();
        self.pos += 1;
        let name = self.expect_ident();
        self.expect_kind(&TokenKind::LBrace, "`{`");
        self.skip_nl();
        let mut members = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
            if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Fn)) {
                members.push(ClassMember::Fn(self.parse_fn_decl(false)));
            } else if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Let) | TokenKind::Keyword(Keyword::Const)) {
                let mstart = self.cur_span();
                let is_const = matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Const));
                self.pos += 1;
                let fname = self.expect_ident();
                self.expect_kind(&TokenKind::Colon, "`:`");
                let ty = self.parse_type();
                let default = if self.eat_kind(&TokenKind::Eq) { Some(self.parse_expr()) } else { None };
                members.push(ClassMember::Field { is_const, name: fname, ty, default, span: Span::merge(mstart, self.prev_span()) });
            } else {
                self.error_cur("E-WPX100", "expected class member", None);
                self.sync_line();
                continue;
            }
            self.after_item_sep(true);
        }
        self.expect_kind(&TokenKind::RBrace, "`}`");
        ClassDecl { public, name, members, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_model_decl(&mut self, public: bool) -> ModelDecl {
        let start = self.cur_span();
        self.pos += 1;
        let name = self.expect_ident();
        self.expect_kind(&TokenKind::LBrace, "`{`");
        self.skip_nl();
        let mut members = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
            let mstart = self.cur_span();
            if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Fn)) {
                members.push(ModelMember::Fn(self.parse_fn_decl(false)));
            } else if let TokenKind::Ident(idname) = self.cur_ref().clone() {
                let after_colon_str = matches!(self.peek_kind(1), TokenKind::Colon) && matches!(self.peek_kind(2), TokenKind::Str(_));
                let after_colon_kind = matches!(self.peek_kind(1), TokenKind::Colon) && matches!(self.peek_kind(2), TokenKind::Ident(ref s) if s == "table" || s == "post_meta");
                if idname == "storage" && after_colon_kind {
                    self.pos += 2;
                    let kind = match self.cur_ref().clone() {
                        TokenKind::Ident(s) if s == "post_meta" => StorageKind::PostMeta,
                        _ => StorageKind::Table,
                    };
                    self.pos += 1;
                    members.push(ModelMember::Storage { kind, span: Span::merge(mstart, self.prev_span()) });
                } else if idname == "table" && after_colon_str {
                    self.pos += 2;
                    let v = self.expect_string();
                    members.push(ModelMember::Table { name: v, span: Span::merge(mstart, self.prev_span()) });
                } else if idname == "post_type" && after_colon_str {
                    self.pos += 2;
                    let v = self.expect_string();
                    members.push(ModelMember::PostType { name: v, span: Span::merge(mstart, self.prev_span()) });
                } else {
                    let field = self.parse_model_field();
                    members.push(ModelMember::Field(field));
                }
            } else {
                self.error_cur("E-WPX100", "expected model member", None);
                self.sync_line();
                continue;
            }
            self.after_item_sep(true);
        }
        self.expect_kind(&TokenKind::RBrace, "`}`");
        ModelDecl { public, name, members, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_model_field(&mut self) -> ModelField {
        let start = self.cur_span();
        let name = self.expect_ident();
        self.expect_kind(&TokenKind::Colon, "`:`");
        let ty = self.parse_type();
        let options = if matches!(self.cur_ref(), TokenKind::LBrace) {
            self.parse_field_options()
        } else { FieldOptions::default() };
        ModelField { name, ty, options, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_field_options(&mut self) -> FieldOptions {
        let mut opts = FieldOptions::default();
        self.pos += 1;
        self.skip_nl();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
            if self.peek_ident("primary") {
                self.pos += 1;
                opts.primary = true;
            } else if self.peek_ident("default") {
                self.pos += 1;
                self.expect_kind(&TokenKind::Colon, "`:`");
                opts.default = Some(self.parse_literal());
            } else if self.peek_ident("auto") {
                self.pos += 1;
                self.expect_kind(&TokenKind::Colon, "`:`");
                opts.auto = match self.cur_ref().clone() {
                    TokenKind::Ident(s) if s == "uuid" => { self.pos += 1; Some(AutoKind::Uuid) }
                    TokenKind::Ident(s) if s == "now" => { self.pos += 1; Some(AutoKind::Now) }
                    _ => { self.error_cur("E-WPX100", "expected now or uuid", None); None }
                };
            } else if self.peek_ident("validate") {
                self.pos += 1;
                self.expect_kind(&TokenKind::Colon, "`:`");
                opts.validate = Some(self.parse_constraint());
            } else if self.peek_ident("index") {
                self.pos += 1;
                opts.index = true;
            } else if self.peek_ident("unique") {
                self.pos += 1;
                opts.unique = true;
            } else {
                self.error_cur("E-WPX100", "unknown field option", None);
                self.sync_line();
                continue;
            }
            self.skip_nl();
            if self.eat_kind(&TokenKind::Comma) { self.skip_nl(); continue; }
            break;
        }
        self.skip_nl();
        self.expect_kind(&TokenKind::RBrace, "`}`");
        opts
    }

    fn parse_constraint(&mut self) -> Constraint {
        let start = self.cur_span();
        let mut atoms = Vec::new();
        loop {
            if matches!(self.cur_ref(), TokenKind::Ident(_)) {
                atoms.push(self.parse_constraint_atom());
            } else if matches!(self.cur_ref(), TokenKind::Dot) {
                self.pos += 1;
                if matches!(self.cur_ref(), TokenKind::Ident(_)) {
                    atoms.push(self.parse_constraint_atom());
                } else {
                    self.error_cur("E-WPX100", "expected constraint atom after `.`", None);
                    break;
                }
            } else { break; }
            if matches!(self.cur_ref(), TokenKind::Dot) { continue; }
            if matches!(self.cur_ref(), TokenKind::Ident(_)) { continue; }
            break;
        }
        if atoms.is_empty() {
            self.error_cur("E-WPX100", "expected constraint", None);
        }
        Constraint { atoms, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_constraint_atom(&mut self) -> ConstraintAtom {
        let start = self.cur_span();
        let name = match self.cur_ref().clone() {
            TokenKind::Ident(s) => { self.pos += 1; s }
            _ => { self.error_cur("E-WPX100", "expected constraint name", None); String::new() }
        };
        let args = if matches!(self.cur_ref(), TokenKind::LParen) { self.parse_call_args() } else { vec![] };
        ConstraintAtom { name, args, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_posttype_decl(&mut self, public: bool) -> PostTypeDecl {
        let start = self.cur_span();
        self.pos += 1;
        let name = self.expect_string();
        self.expect_kind(&TokenKind::LBrace, "`{`");
        self.skip_nl();
        let mut entries = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
            let estart = self.cur_span();
            if self.peek_ident("label") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.expect_string();
                entries.push(PostTypeEntry::Label { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("public") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.parse_bool();
                entries.push(PostTypeEntry::Public { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("show_ui") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.parse_bool();
                entries.push(PostTypeEntry::ShowUi { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("supports") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let e = self.parse_expr();
                let items = match e { Expr::List { items, .. } => items, other => { self.error("E-WPX100", "supports expects a list literal", other.span(), None); vec![] } };
                entries.push(PostTypeEntry::Supports { value: items, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("show_in_rest") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.parse_bool();
                entries.push(PostTypeEntry::ShowInRest { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("rest_base") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.expect_string();
                entries.push(PostTypeEntry::RestBase { value: v, span: Span::merge(estart, self.prev_span()) });
            } else {
                self.error_cur("E-WPX100", "unknown postType entry", None);
                self.sync_line();
                continue;
            }
            if self.eat_kind(&TokenKind::Comma) { self.skip_nl(); continue; }
            if self.is_nl() { self.skip_nl(); continue; }
            if matches!(self.cur_ref(), TokenKind::RBrace) { break; }
            if self.at_eof() { break; }
            self.error_cur("E-WPX100", "expected postType entry separator", None);
            self.sync_line();
        }
        self.expect_kind(&TokenKind::RBrace, "`}`");
        PostTypeDecl { public, name, entries, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_taxonomy_decl(&mut self, public: bool) -> TaxonomyDecl {
        let start = self.cur_span();
        self.pos += 1;
        let slug = self.expect_string();
        self.expect_kind(&TokenKind::LBrace, "`{`");
        self.skip_nl();
        let mut entries = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
            let estart = self.cur_span();
            if self.peek_ident("for") || matches!(self.cur_ref(), TokenKind::Keyword(Keyword::For)) {
                self.pos += 1;
                self.expect_kind(&TokenKind::Colon, "`:`");
                let post_types = self.parse_string_list();
                entries.push(TaxonomyEntry::For { post_types, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("label") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.expect_string();
                entries.push(TaxonomyEntry::Label { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("public") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.parse_bool();
                entries.push(TaxonomyEntry::Public { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("hierarchical") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.parse_bool();
                entries.push(TaxonomyEntry::Hierarchical { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("show_ui") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.parse_bool();
                entries.push(TaxonomyEntry::ShowUi { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("show_in_rest") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.parse_bool();
                entries.push(TaxonomyEntry::ShowInRest { value: v, span: Span::merge(estart, self.prev_span()) });
            } else if self.peek_ident("rest_base") {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.expect_string();
                entries.push(TaxonomyEntry::RestBase { value: v, span: Span::merge(estart, self.prev_span()) });
            } else {
                self.error_cur("E-WPX100", "unknown taxonomy entry", None);
                self.sync_line();
                continue;
            }
            if self.eat_kind(&TokenKind::Comma) { self.skip_nl(); continue; }
            if self.is_nl() { self.skip_nl(); continue; }
            if matches!(self.cur_ref(), TokenKind::RBrace) { break; }
            if self.at_eof() { break; }
            self.error_cur("E-WPX100", "expected taxonomy entry separator", None);
            self.sync_line();
        }
        self.expect_kind(&TokenKind::RBrace, "`}`");
        TaxonomyDecl { public, slug, entries, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_string_list(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        self.expect_kind(&TokenKind::LBracket, "`[`");
        self.skip_nl();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBracket) || self.at_eof() { break; }
            match self.cur_ref().clone() {
                TokenKind::Str(v) => {
                    self.pos += 1;
                    out.push(v);
                }
                _ => {
                    self.error_cur("E-WPX100", "expected string in list", None);
                    self.sync_line();
                }
            }
            self.skip_nl();
            if self.eat_kind(&TokenKind::Comma) { self.skip_nl(); continue; }
            break;
        }
        self.skip_nl();
        self.expect_kind(&TokenKind::RBracket, "`]`");
        out
    }

    fn parse_permission(&mut self) -> Permission {
        let start = self.cur_span();
        self.expect_ident_word("permission");
        self.expect_kind(&TokenKind::Colon, "`:`");
        if self.peek_ident("public") {
            self.pos += 1;
            Permission { kind: PermissionKind::Public, span: Span::merge(start, self.prev_span()) }
        } else if self.peek_ident("capability") {
            self.pos += 1;
            self.expect_kind(&TokenKind::LParen, "`(`");
            let cap = self.expect_string();
            self.expect_kind(&TokenKind::RParen, "`)`");
            Permission { kind: PermissionKind::Capability(cap), span: Span::merge(start, self.prev_span()) }
        } else {
            self.error_cur("E-WPX100", "expected public or capability(...)", None);
            Permission { kind: PermissionKind::Public, span: start }
        }
    }

    fn parse_endpoint_decl(&mut self, public: bool) -> EndpointDecl {
        let start = self.cur_span();
        self.pos += 1;
        let method = match self.cur_ref().clone() {
            TokenKind::Ident(s) => {
                let sp = self.cur_span();
                self.pos += 1;
                match s.as_str() {
                    "GET" => HttpMethod::Get,
                    "HEAD" => HttpMethod::Head,
                    "POST" => HttpMethod::Post,
                    "PUT" => HttpMethod::Put,
                    "PATCH" => HttpMethod::Patch,
                    "DELETE" => HttpMethod::Delete,
                    _ => { self.error("E-WPX100", "expected HTTP method", sp, None); HttpMethod::Get }
                }
            }
            _ => { self.error_cur("E-WPX100", "expected HTTP method", None); HttpMethod::Get }
        };
        let path = self.expect_string();
        self.expect_kind(&TokenKind::LBrace, "`{`");
        self.skip_nl();
        let mut items = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
            let istart = self.cur_span();
            if self.peek_ident("permission") && matches!(self.peek_kind(1), TokenKind::Colon) {
                let p = self.parse_permission();
                items.push(EndpointItem::Permission { permission: p, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("csrf") && matches!(self.peek_kind(1), TokenKind::Colon) {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let kind = match self.cur_ref().clone() {
                    TokenKind::Ident(s) => {
                        self.pos += 1;
                        match s.as_str() {
                            "core" => CsrfKind::Core,
                            "form" => CsrfKind::Form,
                            "ajax" => CsrfKind::Ajax,
                            "custom" => CsrfKind::Custom,
                            _ => { self.error("E-WPX100", "unknown csrf kind", istart, None); CsrfKind::Core }
                        }
                    }
                    _ => { self.error_cur("E-WPX100", "expected csrf kind", None); CsrfKind::Core }
                };
                items.push(EndpointItem::Csrf { kind, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("action") && matches!(self.peek_kind(1), TokenKind::Colon) {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.expect_string();
                items.push(EndpointItem::Action { name: v, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("paginate") && matches!(self.peek_kind(1), TokenKind::Colon) {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                self.expect_ident_word("default");
                let d = self.parse_int_token();
                self.expect_kind(&TokenKind::Comma, "`,`");
                self.expect_ident_word("max");
                let m = self.parse_int_token();
                items.push(EndpointItem::Paginate { default: d, max: m, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("params") && matches!(self.peek_kind(1), TokenKind::Colon) {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                self.expect_kind(&TokenKind::LBrace, "`{`");
                self.skip_nl();
                let mut params = Vec::new();
                loop {
                    self.skip_nl();
                    if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
                    params.push(self.parse_param());
                    self.skip_nl();
                    if self.eat_kind(&TokenKind::Comma) { self.skip_nl(); continue; }
                    break;
                }
                self.expect_kind(&TokenKind::RBrace, "`}`");
                items.push(EndpointItem::Params { params, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("sanitize") && matches!(self.peek_kind(1), TokenKind::LBrace) {
                self.pos += 1;
                self.expect_kind(&TokenKind::LBrace, "`{`");
                self.skip_nl();
                let mut entries = Vec::new();
                loop {
                    self.skip_nl();
                    if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
                    let estart = self.cur_span();
                    let ename = self.expect_ident();
                    self.expect_kind(&TokenKind::Colon, "`:`");
                    let mut pipeline = Vec::new();
                    pipeline.push(self.expect_ident().name);
                    while self.eat_kind(&TokenKind::Dot) {
                        pipeline.push(self.expect_ident().name);
                    }
                    entries.push(SanitizeEntry { name: ename, pipeline, span: Span::merge(estart, self.prev_span()) });
                    self.after_item_sep(true);
                }
                self.expect_kind(&TokenKind::RBrace, "`}`");
                items.push(EndpointItem::Sanitize { entries, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("validate") && matches!(self.peek_kind(1), TokenKind::LBrace) {
                self.pos += 1;
                self.expect_kind(&TokenKind::LBrace, "`{`");
                self.skip_nl();
                let mut entries = Vec::new();
                loop {
                    self.skip_nl();
                    if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
                    let estart = self.cur_span();
                    let ename = self.expect_ident();
                    self.expect_kind(&TokenKind::Colon, "`:`");
                    let constraint = self.parse_constraint();
                    entries.push(ValidateEntry { name: ename, constraint, span: Span::merge(estart, self.prev_span()) });
                    self.after_item_sep(true);
                }
                self.expect_kind(&TokenKind::RBrace, "`}`");
                items.push(EndpointItem::Validate { entries, span: Span::merge(istart, self.prev_span()) });
            } else {
                let stmt = self.parse_statement();
                items.push(EndpointItem::Statement(stmt));
            }
            self.after_item_sep(true);
        }
        self.expect_kind(&TokenKind::RBrace, "`}`");
        EndpointDecl { public, method, path, items, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_hook_decl(&mut self, public: bool) -> HookDecl {
        let start = self.cur_span();
        self.pos += 1;
        let name = self.expect_ident();
        let params = if matches!(self.cur_ref(), TokenKind::LParen) { self.parse_params_parens() } else { vec![] };
        let (priority, body) = self.parse_registration_body();
        HookDecl { public, name, params, priority, body, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_filter_decl(&mut self, public: bool) -> FilterDecl {
        let start = self.cur_span();
        self.pos += 1;
        let name = self.expect_ident();
        let params = if matches!(self.cur_ref(), TokenKind::LParen) { self.parse_params_parens() } else { vec![] };
        self.expect_kind(&TokenKind::Colon, "`:`");
        let return_type = self.parse_type();
        let (priority, body) = self.parse_registration_body();
        FilterDecl { public, name, params, return_type, priority, body, span: Span::merge(start, self.prev_span()) }
    }

    /// Hook/filter body: an optional `priority: INT` line, then statements
    /// (Phase 6 addendum D-171). The line is metadata only when followed by `:`.
    fn parse_registration_body(&mut self) -> (Option<i64>, Block) {
        let start = self.cur_span();
        self.expect_kind(&TokenKind::LBrace, "`{`");
        self.skip_nl();
        let mut priority = None;
        if self.peek_ident("priority") && matches!(self.peek_kind(1), TokenKind::Colon) {
            self.pos += 1;
            self.expect_kind(&TokenKind::Colon, "`:`");
            let negate = self.eat_kind(&TokenKind::Minus);
            match self.cur_ref().clone() {
                TokenKind::Int(v) => {
                    let sp = self.cur_span();
                    self.pos += 1;
                    match v.parse::<i64>() {
                        Ok(mut n) => {
                            if negate {
                                n = -n;
                            }
                            priority = Some(n);
                        }
                        Err(_) => self.error("E-WPX100", "priority integer out of range", sp, None),
                    }
                }
                _ => {
                    self.error_cur("E-WPX100", "priority expects an integer", None);
                }
            }
            self.skip_nl();
        }
        let mut statements = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() {
                break;
            }
            if !self.is_statement_start() {
                self.error_cur("E-WPX100", "expected statement", None);
                self.sync_line();
                continue;
            }
            statements.push(self.parse_statement());
            self.skip_nl();
        }
        let end = self.cur_span();
        self.expect_kind(&TokenKind::RBrace, "`}`");
        (priority, Block { statements, span: Span::merge(start, end) })
    }

    fn parse_attr_name(&mut self) -> String {
        let mut parts: Vec<String> = Vec::new();
        parts.push(self.parse_attr_part());
        while matches!(self.cur_ref(), TokenKind::Minus) {
            let n1 = self.peek_kind(1);
            if matches!(n1, TokenKind::Ident(_) | TokenKind::Keyword(_)) {
                if matches!(n1, TokenKind::Keyword(Keyword::Underscore)) { break; }
                self.pos += 1;
                parts.push(self.parse_attr_part());
            } else { break; }
        }
        parts.join("-")
    }

    fn parse_attr_part(&mut self) -> String {
        match self.cur_ref().clone() {
            TokenKind::Ident(s) => { self.pos += 1; s }
            TokenKind::Keyword(k) => {
                let sp = self.cur_span();
                if k == Keyword::Underscore {
                    self.error("E-WPX100", "expected attribute name", sp, None);
                    self.pos += 1;
                    return "_".to_string();
                }
                self.pos += 1;
                keyword_str(&k).to_string()
            }
            _ => { self.error_cur("E-WPX100", "expected attribute name", None); String::new() }
        }
    }

    fn parse_admin_page_decl(&mut self, public: bool) -> AdminPageDecl {
        let start = self.cur_span();
        self.pos += 1;
        let slug = self.expect_string();
        self.expect_kind(&TokenKind::LBrace, "`{`");
        self.skip_nl();
        let mut items = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
            let istart = self.cur_span();
            if self.peek_ident("title") && matches!(self.peek_kind(1), TokenKind::Colon) {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.expect_string();
                items.push(AdminItem::Title { value: v, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("permission") && matches!(self.peek_kind(1), TokenKind::Colon) {
                let p = self.parse_permission();
                items.push(AdminItem::Permission { permission: p, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("menu") && matches!(self.peek_kind(1), TokenKind::LBrace) {
                self.pos += 1;
                self.expect_kind(&TokenKind::LBrace, "`{`");
                self.skip_nl();
                let mut entries = Vec::new();
                loop {
                    self.skip_nl();
                    if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
                    let estart = self.cur_span();
                    if self.peek_ident("label") {
                        self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                        let v = self.expect_string();
                        entries.push(MenuEntry::Label { value: v, span: Span::merge(estart, self.prev_span()) });
                    } else if self.peek_ident("position") {
                        self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                        let v = self.parse_int_token();
                        entries.push(MenuEntry::Position { value: v, span: Span::merge(estart, self.prev_span()) });
                    } else if self.peek_ident("icon") {
                        self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                        let v = self.expect_string();
                        entries.push(MenuEntry::Icon { value: v, span: Span::merge(estart, self.prev_span()) });
                    } else {
                        self.error_cur("E-WPX100", "unknown menu entry", None);
                        self.sync_line();
                        continue;
                    }
                    if self.eat_kind(&TokenKind::Comma) { self.skip_nl(); continue; }
                    if self.is_nl() { self.skip_nl(); continue; }
                    if matches!(self.cur_ref(), TokenKind::RBrace) { break; }
                    if self.at_eof() { break; }
                    self.error_cur("E-WPX100", "expected menu separator", None);
                    self.sync_line();
                }
                self.expect_kind(&TokenKind::RBrace, "`}`");
                items.push(AdminItem::Menu { entries, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("content") {
                self.pos += 1;
                let (titems, _) = self.parse_template_body();
                items.push(AdminItem::Content { items: titems, span: Span::merge(istart, self.prev_span()) });
            } else {
                self.error_cur("E-WPX100", "unknown admin_page item", None);
                self.sync_line();
                continue;
            }
            self.after_item_sep(true);
        }
        self.expect_kind(&TokenKind::RBrace, "`}`");
        AdminPageDecl { public, slug, items, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_block_decl(&mut self, public: bool) -> BlockDecl {
        let start = self.cur_span();
        self.pos += 1;
        let name = self.expect_string();
        self.expect_kind(&TokenKind::LBrace, "`{`");
        self.skip_nl();
        let mut items = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
            let istart = self.cur_span();
            if self.peek_ident("title") && matches!(self.peek_kind(1), TokenKind::Colon) {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.expect_string();
                items.push(BlockItem::Title { value: v, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("category") && matches!(self.peek_kind(1), TokenKind::Colon) {
                self.pos += 1; self.expect_kind(&TokenKind::Colon, "`:`");
                let v = self.expect_string();
                items.push(BlockItem::Category { value: v, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("permission") && matches!(self.peek_kind(1), TokenKind::Colon) {
                let p = self.parse_permission();
                items.push(BlockItem::Permission { permission: p, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("attributes") && matches!(self.peek_kind(1), TokenKind::LBrace) {
                self.pos += 1;
                self.expect_kind(&TokenKind::LBrace, "`{`");
                self.skip_nl();
                let mut entries = Vec::new();
                loop {
                    self.skip_nl();
                    if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
                    let estart = self.cur_span();
                    let aname = self.parse_attr_name();
                    self.expect_kind(&TokenKind::Colon, "`:`");
                    let ty = self.parse_type();
                    let default = if self.eat_kind(&TokenKind::Eq) { Some(self.parse_literal()) } else { None };
                    entries.push(AttributeEntry { name: aname, ty, default, span: Span::merge(estart, self.prev_span()) });
                    if self.eat_kind(&TokenKind::Comma) { self.skip_nl(); continue; }
                    if self.is_nl() { self.skip_nl(); continue; }
                    if matches!(self.cur_ref(), TokenKind::RBrace) { break; }
                    if self.at_eof() { break; }
                    self.error_cur("E-WPX100", "expected attribute separator", None);
                    self.sync_line();
                }
                self.expect_kind(&TokenKind::RBrace, "`}`");
                items.push(BlockItem::Attributes { entries, span: Span::merge(istart, self.prev_span()) });
            } else if self.peek_ident("render") || self.peek_ident("edit") {
                let is_edit = self.peek_ident("edit");
                self.pos += 1;
                self.expect_kind(&TokenKind::LParen, "`(`");
                let param = self.expect_ident();
                let mut set_param = None;
                if is_edit && self.eat_kind(&TokenKind::Comma) {
                    set_param = Some(self.expect_ident());
                }
                self.expect_kind(&TokenKind::RParen, "`)`");
                let body = self.parse_block();
                let span = Span::merge(istart, self.prev_span());
                if is_edit {
                    items.push(BlockItem::Edit { attributes_param: param, set_attributes_param: set_param, body, span });
                } else {
                    items.push(BlockItem::Render { attributes_param: param, body, span });
                }
            } else {
                self.error_cur("E-WPX100", "unknown block item", None);
                self.sync_line();
                continue;
            }
            self.after_item_sep(true);
        }
        self.expect_kind(&TokenKind::RBrace, "`}`");
        BlockDecl { public, name, items, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_component_decl(&mut self, public: bool) -> ComponentDecl {
        let start = self.cur_span();
        self.pos += 1;
        let name = self.expect_ident();
        let params = self.parse_params_parens();
        let body = self.parse_block();
        ComponentDecl { public, name, params, body, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_block(&mut self) -> Block {
        let start = self.cur_span();
        if self.nest_depth > 128 {
            self.error_cur("E-WPX100", "block too deeply nested", None);
            self.sync_line();
            return Block { statements: vec![], span: start };
        }
        if !self.eat_kind(&TokenKind::LBrace) {
            self.error_cur("E-WPX100", "expected `{`", None);
            return Block { statements: vec![], span: start };
        }
        self.nest_depth += 1;
        let stmts = self.parse_block_body();
        self.nest_depth -= 1;
        if self.at_eof() {
            self.error_cur("E-WPX116", "unbalanced delimiter / unexpected EOF", None);
        } else {
            self.expect_kind(&TokenKind::RBrace, "`}`");
        }
        Block { statements: stmts, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_block_body(&mut self) -> Vec<Statement> {
        let mut stmts = Vec::new();
        self.skip_nl();
        loop {
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
            let before = self.pos;
            let stmt = self.parse_statement();
            stmts.push(stmt);
            if self.pos == before {
                if !self.at_eof() && !matches!(self.cur_ref(), TokenKind::RBrace) { self.pos += 1; }
                continue;
            }
            if matches!(self.cur_ref(), TokenKind::RBrace) { break; }
            if self.at_eof() { break; }
            if self.is_nl() { self.skip_nl(); continue; }
            self.error_cur("E-WPX109", "missing statement separator", Some("put each statement on its own line"));
            self.sync_line();
        }
        stmts
    }

    fn parse_statement(&mut self) -> Statement {
        self.chain_count = 0;
        let start = self.cur_span();
        match self.cur_ref().clone() {
            TokenKind::Keyword(Keyword::Let) => {
                self.pos += 1;
                let name = if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Underscore)) {
                    let sp = self.cur_span();
                    self.pos += 1;
                    BindingName::Discard { span: sp }
                } else {
                    BindingName::Name(self.expect_ident())
                };
                let ty = if self.eat_kind(&TokenKind::Colon) { Some(self.parse_type()) } else { None };
                self.expect_kind(&TokenKind::Eq, "`=`");
                let value = self.parse_expr();
                Statement::Let { name, ty, value, span: Span::merge(start, self.prev_span()) }
            }
            TokenKind::Keyword(Keyword::Const) => {
                self.pos += 1;
                let name = self.expect_ident();
                let ty = if self.eat_kind(&TokenKind::Colon) { Some(self.parse_type()) } else { None };
                self.expect_kind(&TokenKind::Eq, "`=`");
                let value = self.parse_expr();
                Statement::Const { name, ty, value, span: Span::merge(start, self.prev_span()) }
            }
            TokenKind::Keyword(Keyword::Return) => {
                self.pos += 1;
                let value = if self.is_nl() || matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() {
                    None
                } else {
                    Some(self.parse_expr_ctx(BraceCtx::Value))
                };
                Statement::Return { value, span: Span::merge(start, self.prev_span()) }
            }
            TokenKind::Keyword(Keyword::If) => {
                self.pos += 1;
                let cond = self.parse_expr();
                let then_block = self.parse_block();
                let mut else_ifs = Vec::new();
                let mut else_block = None;
                loop {
                    let save = self.pos;
                    self.skip_nl();
                    if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Else)) {
                        self.pos += 1;
                        if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::If)) {
                            self.pos += 1;
                            let c = self.parse_expr();
                            let b = self.parse_block();
                            else_ifs.push((c, b));
                            continue;
                        } else {
                            else_block = Some(self.parse_block());
                            break;
                        }
                    }
                    self.pos = save;
                    break;
                }
                Statement::If { condition: cond, then_block, else_ifs, else_block, span: Span::merge(start, self.prev_span()) }
            }
            TokenKind::Keyword(Keyword::For) => {
                self.pos += 1;
                let name = self.expect_ident();
                if !matches!(self.cur_ref(), TokenKind::Keyword(Keyword::In)) {
                    self.error_cur("E-WPX100", "expected `in`", None);
                } else { self.pos += 1; }
                let iterable = self.parse_expr();
                let body = self.parse_block();
                Statement::For { name, iterable, body, span: Span::merge(start, self.prev_span()) }
            }
            TokenKind::Keyword(Keyword::While) => {
                self.pos += 1;
                let cond = self.parse_expr();
                let body = self.parse_block();
                Statement::While { condition: cond, body, span: Span::merge(start, self.prev_span()) }
            }
            TokenKind::Keyword(Keyword::Break) => { self.pos += 1; Statement::Break { span: start } }
            TokenKind::Keyword(Keyword::Continue) => { self.pos += 1; Statement::Continue { span: start } }
            TokenKind::Keyword(Keyword::Unsafe) => self.parse_unsafe_stmt(),
            TokenKind::Keyword(Keyword::Transaction) => {
                self.pos += 1;
                let body = self.parse_block();
                Statement::Transaction { body, span: Span::merge(start, self.prev_span()) }
            }
            TokenKind::LBrace => {
                if self.is_record_start_after_brace() {
                    let e = self.parse_expr();
                    let sp = e.span();
                    Statement::Expr { expr: e, span: sp }
                } else if self.is_empty_brace() {
                    let b = self.parse_block();
                    let sp = b.span;
                    Statement::Expr { expr: Expr::Block(b), span: sp }
                } else {
                    let b = self.parse_block();
                    let sp = b.span;
                    Statement::Expr { expr: Expr::Block(b), span: sp }
                }
            }
            _ => {
                let e = self.parse_expr();
                if matches!(self.cur_ref(), TokenKind::Eq) {
                    let espan = e.span();
                    if is_place(&e) {
                        self.pos += 1;
                        let v = self.parse_expr();
                        Statement::Assign { target: e, value: v, span: Span::merge(start, self.prev_span()) }
                    } else {
                        self.error("E-WPX100", "invalid assignment target", espan, Some("expected identifier or member/index place"));
                        self.pos += 1;
                        let _v = self.parse_expr();
                        Statement::Expr { expr: e, span: Span::merge(start, self.prev_span()) }
                    }
                } else {
                    let sp = e.span();
                    Statement::Expr { expr: e, span: sp }
                }
            }
        }
    }

    fn parse_unsafe_stmt(&mut self) -> Statement {
        let start = self.cur_span();
        self.pos += 1;
        self.expect_ident_word("php");
        self.expect_kind(&TokenKind::LBrace, "`{`");
        let raw = match self.cur_ref().clone() {
            TokenKind::RawPhp(s) => { self.pos += 1; s }
            _ => { self.error_cur("E-WPX100", "expected raw PHP body", None); String::new() }
        };
        self.expect_kind(&TokenKind::RBrace, "`}`");
        Statement::UnsafePhp { raw, span: Span::merge(start, self.prev_span()) }
    }

    fn is_empty_brace(&self) -> bool {
        if !matches!(self.cur_ref(), TokenKind::LBrace) { return false; }
        let mut i = self.pos + 1;
        while matches!(self.tokens.get(i).map(|t| &t.kind), Some(TokenKind::Newline)) { i += 1; }
        matches!(self.tokens.get(i).map(|t| &t.kind), Some(TokenKind::RBrace))
    }

    fn is_record_start_after_brace(&self) -> bool {
        if !matches!(self.cur_ref(), TokenKind::LBrace) { return false; }
        let mut i = self.pos + 1;
        while matches!(self.tokens.get(i).map(|t| &t.kind), Some(TokenKind::Newline)) { i += 1; }
        let key_ok = match self.tokens.get(i).map(|t| &t.kind) {
            Some(TokenKind::Ident(_)) | Some(TokenKind::Str(_)) => true,
            Some(TokenKind::Keyword(k)) => *k != Keyword::Underscore,
            _ => false,
        };
        if !key_ok { return false; }
        i += 1;
        while matches!(self.tokens.get(i).map(|t| &t.kind), Some(TokenKind::Newline)) { i += 1; }
        matches!(self.tokens.get(i).map(|t| &t.kind), Some(TokenKind::Colon))
    }

    fn parse_expr(&mut self) -> Expr { self.parse_expr_ctx(BraceCtx::Value) }

    fn parse_expr_ctx(&mut self, ctx: BraceCtx) -> Expr {
        if matches!(self.cur_ref(), TokenKind::LBrace) && self.is_empty_brace() {
            let start = self.cur_span();
            self.pos += 1;
            self.skip_nl();
            self.expect_kind(&TokenKind::RBrace, "`}`");
            let sp = Span::merge(start, self.prev_span());
            return if ctx == BraceCtx::AfterArrow {
                Expr::Block(Block { statements: vec![], span: sp })
            } else {
                Expr::Empty { span: sp }
            };
        }
        self.parse_coalesce_ctx(ctx)
    }

    fn parse_coalesce_ctx(&mut self, ctx: BraceCtx) -> Expr {
        self.chain_count += 1;
        if self.chain_count > 200 {
            self.error_cur("E-WPX100", "expression too deeply nested", None);
            return self.parse_or_ctx(ctx);
        }
        let lhs = self.parse_or_ctx(ctx);
        if matches!(self.cur_ref(), TokenKind::QuestionQuestion) {
            let start = lhs.span();
            self.pos += 1;
            let rhs = self.parse_coalesce_ctx(BraceCtx::Value);
            let sp = Span::merge(start, rhs.span());
            Expr::Coalesce { lhs: Box::new(lhs), rhs: Box::new(rhs), span: sp }
        } else { lhs }
    }
    fn parse_or_ctx(&mut self, ctx: BraceCtx) -> Expr {
        let mut e = self.parse_and_ctx(ctx);
        while matches!(self.cur_ref(), TokenKind::OrOr) {
            self.chain_count += 1; if self.chain_count > 200 { self.error_cur("E-WPX100", "expression too deeply nested", None); break; } let start = e.span();
            self.pos += 1;
            let r = self.parse_and_ctx(BraceCtx::Value);
            let sp = Span::merge(start, r.span());
            e = Expr::Binary { op: BinOp::Or, lhs: Box::new(e), rhs: Box::new(r), span: sp };
        }
        e
    }
    fn parse_and_ctx(&mut self, ctx: BraceCtx) -> Expr {
        let mut e = self.parse_equality_ctx(ctx);
        while matches!(self.cur_ref(), TokenKind::AndAnd) {
            self.chain_count += 1; if self.chain_count > 200 { self.error_cur("E-WPX100", "expression too deeply nested", None); break; } let start = e.span();
            self.pos += 1;
            let r = self.parse_equality_ctx(BraceCtx::Value);
            let sp = Span::merge(start, r.span());
            e = Expr::Binary { op: BinOp::And, lhs: Box::new(e), rhs: Box::new(r), span: sp };
        }
        e
    }
    fn parse_equality_ctx(&mut self, ctx: BraceCtx) -> Expr {
        let mut e = self.parse_comparison_ctx(ctx);
        loop {
            let op = match self.cur_ref() {
                TokenKind::EqEq => BinOp::Eq,
                TokenKind::NotEq => BinOp::Ne,
                _ => break,
            };
            self.chain_count += 1; if self.chain_count > 200 { self.error_cur("E-WPX100", "expression too deeply nested", None); break; } let start = e.span();
            self.pos += 1;
            let r = self.parse_comparison_ctx(BraceCtx::Value);
            let sp = Span::merge(start, r.span());
            e = Expr::Binary { op, lhs: Box::new(e), rhs: Box::new(r), span: sp };
        }
        e
    }
    fn parse_comparison_ctx(&mut self, ctx: BraceCtx) -> Expr {
        let mut e = self.parse_additive_ctx(ctx);
        loop {
            let op = match self.cur_ref() {
                TokenKind::Lt => BinOp::Lt,
                TokenKind::LtEq => BinOp::Le,
                TokenKind::Gt => BinOp::Gt,
                TokenKind::GtEq => BinOp::Ge,
                _ => break,
            };
            self.chain_count += 1; if self.chain_count > 200 { self.error_cur("E-WPX100", "expression too deeply nested", None); break; } let start = e.span();
            self.pos += 1;
            let r = self.parse_additive_ctx(BraceCtx::Value);
            let sp = Span::merge(start, r.span());
            e = Expr::Binary { op, lhs: Box::new(e), rhs: Box::new(r), span: sp };
        }
        e
    }
    fn parse_additive_ctx(&mut self, ctx: BraceCtx) -> Expr {
        let mut e = self.parse_multiplicative_ctx(ctx);
        loop {
            let op = match self.cur_ref() {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.chain_count += 1; if self.chain_count > 200 { self.error_cur("E-WPX100", "expression too deeply nested", None); break; } let start = e.span();
            self.pos += 1;
            let r = self.parse_multiplicative_ctx(BraceCtx::Value);
            let sp = Span::merge(start, r.span());
            e = Expr::Binary { op, lhs: Box::new(e), rhs: Box::new(r), span: sp };
        }
        e
    }
    fn parse_multiplicative_ctx(&mut self, ctx: BraceCtx) -> Expr {
        let mut e = self.parse_unary_ctx(ctx);
        loop {
            let op = match self.cur_ref() {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                _ => break,
            };
            self.chain_count += 1; if self.chain_count > 200 { self.error_cur("E-WPX100", "expression too deeply nested", None); break; } let start = e.span();
            self.pos += 1;
            let r = self.parse_unary_ctx(BraceCtx::Value);
            let sp = Span::merge(start, r.span());
            e = Expr::Binary { op, lhs: Box::new(e), rhs: Box::new(r), span: sp };
        }
        e
    }
    fn parse_unary_ctx(&mut self, ctx: BraceCtx) -> Expr {
        if matches!(self.cur_ref(), TokenKind::Bang) {
            let start = self.cur_span();
            self.pos += 1;
            let e = self.parse_postfix_ctx(BraceCtx::Value);
            let sp = Span::merge(start, e.span());
            return Expr::Unary { op: UnaryOp::Not, expr: Box::new(e), span: sp };
        }
        self.parse_postfix_ctx(ctx)
    }

    fn parse_postfix_ctx(&mut self, ctx: BraceCtx) -> Expr {
        let mut e = self.parse_primary_ctx(ctx);
        loop {
            match self.cur_ref().clone() {
                TokenKind::Dot => {
                    self.chain_count += 1; if self.chain_count > 200 { self.error_cur("E-WPX100", "expression too deeply nested", None); break; } let start = e.span();
                    self.pos += 1;
                    let name = self.expect_ident();
                    let sp = Span::merge(start, name.span);
                    e = Expr::Member { target: Box::new(e), name, span: sp };
                }
                TokenKind::LBracket => {
                    self.chain_count += 1; if self.chain_count > 200 { self.error_cur("E-WPX100", "expression too deeply nested", None); break; } let start = e.span();
                    self.pos += 1;
                    self.skip_nl();
                    let idx = self.parse_expr();
                    self.skip_nl();
                    self.expect_kind(&TokenKind::RBracket, "`]`");
                    let sp = Span::merge(start, self.prev_span());
                    e = Expr::Index { target: Box::new(e), index: Box::new(idx), span: sp };
                }
                TokenKind::LParen => {
                    self.chain_count += 1; if self.chain_count > 200 { self.error_cur("E-WPX100", "expression too deeply nested", None); break; } let start = e.span();
                    let args = self.parse_call_args();
                    let sp = Span::merge(start, self.prev_span());
                    e = Expr::Call { target: Box::new(e), args, span: sp };
                }
                TokenKind::Question => {
                    self.chain_count += 1; if self.chain_count > 200 { self.error_cur("E-WPX100", "expression too deeply nested", None); break; } let start = e.span();
                    self.pos += 1;
                    let sp = Span::merge(start, self.prev_span());
                    e = Expr::Try { expr: Box::new(e), span: sp };
                }
                _ => break,
            }
        }
        e
    }

    fn parse_call_args(&mut self) -> Vec<Expr> {
        let mut args = Vec::new();
        self.expect_kind(&TokenKind::LParen, "`(`");
        self.skip_nl();
        if self.eat_kind(&TokenKind::RParen) { return args; }
        loop {
            if self.is_named_arg_start() {
                let sp = self.cur_span();
                self.error("E-WPX117", "named arguments are deferred; use a record literal", sp, Some("use a record literal: f({ x: 1 })"));
                self.pos += 1;
                self.expect_kind(&TokenKind::Colon, "`:`");
            }
            args.push(self.parse_expr());
            self.skip_nl();
            if self.eat_kind(&TokenKind::Comma) {
                self.skip_nl();
                if matches!(self.cur_ref(), TokenKind::RParen) { break; }
                continue;
            }
            break;
        }
        self.skip_nl();
        self.expect_kind(&TokenKind::RParen, "`)`");
        args
    }

    fn is_named_arg_start(&self) -> bool {
        let cur_ok = match self.cur_ref() {
            TokenKind::Ident(_) => true,
            TokenKind::Keyword(k) => *k != Keyword::Underscore,
            _ => false,
        };
        cur_ok && matches!(self.peek_kind(1), TokenKind::Colon)
    }

    fn parse_primary_ctx(&mut self, ctx: BraceCtx) -> Expr {
        if self.nest_depth > 128 {
            self.error_cur("E-WPX100", "expression too deeply nested", None);
            return Expr::Lit { value: Literal::Null, span: self.cur_span() };
        }
        self.nest_depth += 1;
        let r = self.parse_primary_inner(ctx);
        self.nest_depth -= 1;
        r
    }

    fn parse_primary_inner(&mut self, _ctx: BraceCtx) -> Expr {
        let start = self.cur_span();
        match self.cur_ref().clone() {
            TokenKind::Int(s) => {
                self.pos += 1;
                let v = match s.parse::<i64>() { Ok(v) => v, Err(_) => { self.error("E-WPX100", "integer literal out of range", start, None); 0 } };
                Expr::Lit { value: Literal::Int(v), span: start }
            }
            TokenKind::Minus => {
                if let TokenKind::Int(s) = self.peek_kind(1) {
                    self.pos += 1;
                    self.pos += 1;
                    let v = self.parse_signed(&s, true, start);
                    Expr::Lit { value: Literal::Int(v), span: Span::merge(start, self.prev_span()) }
                } else {
                    self.pos += 1;
                    self.error("E-WPX100", "no unary minus (only signed literals)", start, Some("use 0 - x"));
                    self.parse_primary_ctx(BraceCtx::Value)
                }
            }
            TokenKind::Str(s) => { self.pos += 1; Expr::Lit { value: Literal::Str(s), span: start } }
            TokenKind::Keyword(Keyword::True) => { self.pos += 1; Expr::Lit { value: Literal::Bool(true), span: start } }
            TokenKind::Keyword(Keyword::False) => { self.pos += 1; Expr::Lit { value: Literal::Bool(false), span: start } }
            TokenKind::Keyword(Keyword::Null) => { self.pos += 1; Expr::Lit { value: Literal::Null, span: start } }
            TokenKind::Keyword(Keyword::Self_) => { self.pos += 1; Expr::Self_ { span: start } }
            TokenKind::Keyword(Keyword::Underscore) => {
                self.error_cur("E-WPX100", "`_` is only valid as discard/pattern", None);
                self.pos += 1;
                Expr::Lit { value: Literal::Null, span: start }
            }
            TokenKind::Keyword(Keyword::Unsafe) => {
                self.error("E-WPX115", "unsafe php is a statement", start, None);
                self.pos += 1;
                let _ = self.eat_ident_word("php");
                if matches!(self.cur_ref(), TokenKind::LBrace) {
                    self.pos += 1;
                    if matches!(self.cur_ref(), TokenKind::RawPhp(_)) { self.pos += 1; }
                    let _ = self.eat_kind(&TokenKind::RBrace);
                }
                Expr::Lit { value: Literal::Null, span: Span::merge(start, self.prev_span()) }
            }
            TokenKind::Ident(name) => {
                self.pos += 1;
                Expr::Ident(Ident::new(name, start))
            }
            TokenKind::LParen => {
                self.pos += 1;
                self.skip_nl();
                let e = self.parse_expr();
                self.skip_nl();
                self.expect_kind(&TokenKind::RParen, "`)`");
                e
            }
            TokenKind::LBracket => self.parse_list_lit(),
            TokenKind::LBrace => self.parse_brace_expr(),
            TokenKind::Keyword(Keyword::Match) => self.parse_match_expr(),
            TokenKind::Keyword(Keyword::Template) => {
                self.pos += 1;
                let (items, tend) = self.parse_template_body();
                Expr::Template { items, span: Span::merge(start, tend) }
            }
            TokenKind::Keyword(k) => {
                let _ = k;
                self.error_cur("E-WPX100", "unexpected token in expression", None);
                self.pos += 1;
                Expr::Lit { value: Literal::Null, span: start }
            }
            TokenKind::Newline | TokenKind::RBrace | TokenKind::RParen | TokenKind::RBracket | TokenKind::Comma | TokenKind::Colon | TokenKind::FatArrow | TokenKind::Eof => {
                if matches!(self.cur_ref(), TokenKind::Eof) {
                    self.error_cur("E-WPX116", "unexpected EOF", None);
                } else {
                    self.error_cur("E-WPX100", "expected expression", None);
                }
                Expr::Lit { value: Literal::Null, span: start }
            }
            _ => {
                self.error_cur("E-WPX100", "unexpected token in expression", None);
                self.pos += 1;
                Expr::Lit { value: Literal::Null, span: start }
            }
        }
    }

    fn parse_list_lit(&mut self) -> Expr {
        let start = self.cur_span();
        self.pos += 1;
        self.skip_nl();
        let mut items = Vec::new();
        if self.eat_kind(&TokenKind::RBracket) {
            return Expr::List { items, span: Span::merge(start, self.prev_span()) };
        }
        loop {
            items.push(self.parse_expr());
            self.skip_nl();
            if self.eat_kind(&TokenKind::Comma) {
                self.skip_nl();
                if matches!(self.cur_ref(), TokenKind::RBracket) { break; }
                continue;
            }
            break;
        }
        self.skip_nl();
        self.expect_kind(&TokenKind::RBracket, "`]`");
        Expr::List { items, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_brace_expr(&mut self) -> Expr {
        let start = self.cur_span();
        self.pos += 1;
        self.skip_nl();
        if matches!(self.cur_ref(), TokenKind::RBrace) {
            self.pos += 1;
            let sp = Span::merge(start, self.prev_span());
            return Expr::Block(Block { statements: vec![], span: sp });
        }
        if self.is_record_entry_start() {
            let mut entries = Vec::new();
            loop {
                let estart = self.cur_span();
                let key = self.parse_record_key();
                self.expect_kind(&TokenKind::Colon, "`:`");
                let value = self.parse_expr();
                entries.push(RecordEntry { key, value, span: Span::merge(estart, self.prev_span()) });
                self.skip_nl();
                if self.eat_kind(&TokenKind::Comma) {
                    self.skip_nl();
                    if matches!(self.cur_ref(), TokenKind::RBrace) { break; }
                    continue;
                }
                break;
            }
            self.skip_nl();
            self.expect_kind(&TokenKind::RBrace, "`}`");
            return Expr::Record { entries, span: Span::merge(start, self.prev_span()) };
        }
        let stmts = self.parse_block_body();
        if self.at_eof() {
            self.error_cur("E-WPX116", "unbalanced delimiter / unexpected EOF", None);
        } else {
            self.expect_kind(&TokenKind::RBrace, "`}`");
        }
        Expr::Block(Block { statements: stmts, span: Span::merge(start, self.prev_span()) })
    }

    fn is_record_entry_start(&self) -> bool {
        let key_ok = match self.cur_ref() {
            TokenKind::Ident(_) | TokenKind::Str(_) => true,
            TokenKind::Keyword(k) => *k != Keyword::Underscore,
            _ => false,
        };
        key_ok && matches!(self.peek_kind(1), TokenKind::Colon)
    }

    fn parse_record_key(&mut self) -> RecordKey {
        match self.cur_ref().clone() {
            TokenKind::Ident(s) => { self.pos += 1; RecordKey::Ident(s) }
            TokenKind::Str(s) => { self.pos += 1; RecordKey::Str(s) }
            TokenKind::Keyword(k) => {
                self.pos += 1;
                RecordKey::Keyword(keyword_str(&k).to_string())
            }
            _ => { self.error_cur("E-WPX100", "expected record key", None); RecordKey::Ident(String::new()) }
        }
    }

    fn parse_match_expr(&mut self) -> Expr {
        let start = self.cur_span();
        self.pos += 1;
        let subject = self.parse_expr();
        self.expect_kind(&TokenKind::LBrace, "`{` after match subject");
        self.skip_nl();
        let mut arms = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
            let astart = self.cur_span();
            let pattern = self.parse_pattern();
            self.expect_kind(&TokenKind::FatArrow, "`=>`");
            let value = self.parse_expr_ctx(BraceCtx::AfterArrow);
            arms.push(MatchArm { pattern, value, span: Span::merge(astart, self.prev_span()) });
            self.skip_nl();
            if self.eat_kind(&TokenKind::Comma) {
                self.skip_nl();
                if matches!(self.cur_ref(), TokenKind::RBrace) { break; }
                continue;
            }
            if matches!(self.cur_ref(), TokenKind::RBrace) { break; }
            self.error_cur("E-WPX100", "expected `,` or `}` in match", None);
            self.sync_line();
        }
        self.expect_kind(&TokenKind::RBrace, "`}`");
        Expr::Match { subject: Box::new(subject), arms, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_pattern(&mut self) -> Pattern {
        let start = self.cur_span();
        match self.cur_ref().clone() {
            TokenKind::Keyword(Keyword::Underscore) => { self.pos += 1; Pattern::Wildcard { span: start } }
            TokenKind::Minus => {
                let lit = self.parse_literal();
                Pattern::Literal(lit)
            }
            TokenKind::Int(_) | TokenKind::Str(_) | TokenKind::Keyword(Keyword::True) | TokenKind::Keyword(Keyword::False) | TokenKind::Keyword(Keyword::Null) => {
                let lit = self.parse_literal();
                Pattern::Literal(lit)
            }
            TokenKind::Ident(s) if s == "success" || s == "failure" => {
                let is_success = s == "success";
                self.pos += 1;
                self.expect_kind(&TokenKind::LParen, "`(`");
                let payload = if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Underscore)) {
                    let sp = self.cur_span();
                    self.pos += 1;
                    ConstructorPayload::Discard { span: sp }
                } else {
                    ConstructorPayload::Bind(self.expect_ident())
                };
                self.expect_kind(&TokenKind::RParen, "`)`");
                let sp = Span::merge(start, self.prev_span());
                if is_success { Pattern::Success { payload, span: sp } } else { Pattern::Failure { payload, span: sp } }
            }
            _ => {
                self.error_cur("E-WPX100", "expected pattern", None);
                Pattern::Wildcard { span: start }
            }
        }
    }

    fn parse_type(&mut self) -> Type {
        let start = self.cur_span();
        let base = self.parse_base_type();
        let mut nullable: u32 = 0;
        loop {
            if matches!(self.cur_ref(), TokenKind::QuestionQuestion) {
                self.pos += 1;
                nullable += 2;
            } else if matches!(self.cur_ref(), TokenKind::Question) {
                self.pos += 1;
                nullable += 1;
            } else { break; }
        }
        Type { base, nullable_count: nullable, span: Span::merge(start, self.prev_span()) }
    }

    fn parse_base_type(&mut self) -> TypeBase {
        if self.peek_ident("decimal") && matches!(self.peek_kind(1), TokenKind::LParen) {
            self.pos += 1;
            self.pos += 1;
            let precision = self.parse_int_token() as u32;
            self.expect_kind(&TokenKind::Comma, "`,`");
            let scale = self.parse_int_token() as u32;
            self.expect_kind(&TokenKind::RParen, "`)`");
            return TypeBase::Decimal { precision, scale };
        }
        let name = match self.cur_ref().clone() {
            TokenKind::Ident(s) => { self.pos += 1; s }
            TokenKind::Keyword(k) => {
                let sp = self.cur_span();
                self.error("E-WPX100", "expected type name", sp, None);
                self.pos += 1;
                keyword_str(&k).to_string()
            }
            _ => { self.error_cur("E-WPX100", "expected type name", None); String::new() }
        };
        let mut args = Vec::new();
        if self.eat_kind(&TokenKind::Lt) {
            self.skip_nl();
            loop {
                args.push(self.parse_type());
                self.skip_nl();
                if self.eat_kind(&TokenKind::Comma) { self.skip_nl(); continue; }
                break;
            }
            self.skip_nl();
            self.expect_kind(&TokenKind::Gt, "`>`");
        }
        TypeBase::Named { name, args }
    }

    fn parse_template_body(&mut self) -> (Vec<TemplateItem>, Span) {
        let start = self.cur_span();
        if self.nest_depth > 128 {
            self.error_cur("E-WPX100", "template too deeply nested", None);
            return (vec![], start);
        }
        self.nest_depth += 1;
        let out = self.parse_template_body_inner(start);
        self.nest_depth -= 1;
        out
    }

    fn parse_template_body_inner(&mut self, start: Span) -> (Vec<TemplateItem>, Span) {
        if !self.eat_kind(&TokenKind::LBrace) {
            self.error_cur("E-WPX100", "expected `{` for template body", None);
            return (vec![], start);
        }
        self.skip_nl();
        let mut items = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { break; }
            let before = self.pos;
            items.push(self.parse_template_item());
            if self.pos == before {
                if !self.at_eof() && !matches!(self.cur_ref(), TokenKind::RBrace) { self.pos += 1; }
                continue;
            }
            if matches!(self.cur_ref(), TokenKind::RBrace) { break; }
            if self.at_eof() { break; }
            if self.is_nl() { self.skip_nl(); continue; }
            self.error_cur("E-WPX109", "missing statement separator", Some("put each statement on its own line"));
            self.sync_line();
        }
        if self.at_eof() {
            self.error_cur("E-WPX116", "unbalanced delimiter / unexpected EOF", None);
        } else {
            self.expect_kind(&TokenKind::RBrace, "`}`");
        }
        (items, Span::merge(start, self.prev_span()))
    }

    fn parse_template_item(&mut self) -> TemplateItem {
        let start = self.cur_span();
        if self.peek_ident("table") && self.peek_ident_at(1, "of") {
            self.pos += 2;
            let query = self.parse_expr();
            let alias = if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::As)) {
                self.pos += 1;
                Some(self.expect_ident())
            } else { None };
            return TemplateItem::TableOf { query, alias, span: Span::merge(start, self.prev_span()) };
        }
        if self.peek_ident("columns") && matches!(self.peek_kind(1), TokenKind::LBrace) {
            self.pos += 1;
            let (items, tend) = self.parse_template_body();
            return TemplateItem::Columns { items, span: Span::merge(start, tend) };
        }
        if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Unsafe)) {
            self.pos += 1;
            self.expect_ident_word("php");
            self.expect_kind(&TokenKind::LBrace, "`{`");
            let raw = match self.cur_ref().clone() {
                TokenKind::RawPhp(s) => { self.pos += 1; s }
                _ => { self.error_cur("E-WPX100", "expected raw PHP body", None); String::new() }
            };
            self.expect_kind(&TokenKind::RBrace, "`}`");
            return TemplateItem::UnsafePhp { raw, span: Span::merge(start, self.prev_span()) };
        }
        if matches!(self.cur_ref(), TokenKind::Keyword(Keyword::Return)) {
            self.pos += 1;
            let value = if self.is_nl() || matches!(self.cur_ref(), TokenKind::RBrace) || self.at_eof() { None } else { Some(self.parse_expr()) };
            return TemplateItem::Return { value, span: Span::merge(start, self.prev_span()) };
        }
        if let TokenKind::Ident(elname) = self.cur_ref().clone() {
            let n1 = self.peek_kind(1);
            if matches!(n1, TokenKind::LParen | TokenKind::LBrace) {
                self.pos += 1;
                let name = Ident::new(elname, start);
                let args = if matches!(self.cur_ref(), TokenKind::LParen) {
                    self.parse_element_parens()
                } else { ElementArgs::None };
                let body = if matches!(self.cur_ref(), TokenKind::LBrace) {
                    let (items, _) = self.parse_template_body();
                    Some(items)
                } else { None };
                return TemplateItem::Element { name, args, body, span: Span::merge(start, self.prev_span()) };
            }
        }
        TemplateItem::Output(self.parse_expr())
    }

    fn scan_attr_list_ahead(&self) -> bool {
        let mut i = self.pos;
        while matches!(self.tokens.get(i).map(|t| &t.kind), Some(TokenKind::Newline)) { i += 1; }
        let is_part_at = |idx: usize| -> bool {
            match self.tokens.get(idx).map(|t| &t.kind) {
                Some(TokenKind::Ident(_)) => true,
                Some(TokenKind::Keyword(kw)) => *kw != Keyword::Underscore,
                _ => false,
            }
        };
        if !is_part_at(i) { return false; }
        i += 1;
        loop {
            let is_minus = matches!(self.tokens.get(i).map(|t| &t.kind), Some(TokenKind::Minus));
            if is_minus && is_part_at(i + 1) {
                i += 2;
                continue;
            }
            break;
        }
        matches!(self.tokens.get(i).map(|t| &t.kind), Some(TokenKind::Colon))
    }

    fn parse_element_parens(&mut self) -> ElementArgs {
        self.pos += 1;
        self.skip_nl();
        if self.eat_kind(&TokenKind::RParen) { return ElementArgs::None; }
        if self.scan_attr_list_ahead() {
            let mut attrs = Vec::new();
            loop {
                self.skip_nl();
                let astart = self.cur_span();
                let aname = self.parse_attr_name();
                self.expect_kind(&TokenKind::Colon, "`:`");
                let value = self.parse_expr();
                attrs.push(TemplateAttr { name: aname, value, span: Span::merge(astart, self.prev_span()) });
                self.skip_nl();
                if self.eat_kind(&TokenKind::Comma) {
                    self.skip_nl();
                    if matches!(self.cur_ref(), TokenKind::RParen) { break; }
                    continue;
                }
                break;
            }
            self.skip_nl();
            self.expect_kind(&TokenKind::RParen, "`)`");
            ElementArgs::Attrs(attrs)
        } else {
            let e = self.parse_expr();
            self.skip_nl();
            self.expect_kind(&TokenKind::RParen, "`)`");
            ElementArgs::Expr(e)
        }
    }
}

fn is_place(e: &Expr) -> bool {
    match e {
        Expr::Ident(_) | Expr::Self_ { .. } => true,
        Expr::Member { target, .. } => is_place(target),
        Expr::Index { target, .. } => is_place(target),
        _ => false,
    }
}

fn keyword_str(k: &Keyword) -> &'static str {
    match k {
        Keyword::Let => "let",
        Keyword::Const => "const",
        Keyword::If => "if",
        Keyword::Else => "else",
        Keyword::For => "for",
        Keyword::In => "in",
        Keyword::While => "while",
        Keyword::Break => "break",
        Keyword::Continue => "continue",
        Keyword::Return => "return",
        Keyword::Match => "match",
        Keyword::Template => "template",
        Keyword::Unsafe => "unsafe",
        Keyword::Transaction => "transaction",
        Keyword::True => "true",
        Keyword::False => "false",
        Keyword::Null => "null",
        Keyword::Self_ => "self",
        Keyword::Underscore => "_",
        Keyword::Import => "import",
        Keyword::As => "as",
        Keyword::Pub => "pub",
        Keyword::Fn => "fn",
        Keyword::Class => "class",
        Keyword::Plugin => "plugin",
        Keyword::Model => "model",
        Keyword::Endpoint => "endpoint",
    }
}
