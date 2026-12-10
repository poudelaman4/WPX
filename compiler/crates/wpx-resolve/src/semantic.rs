use std::collections::{HashMap, HashSet};

use wpx_ast::*;
use wpx_diagnostics::{Diagnostic, Phase, Severity};

#[derive(Clone, Debug, Default)]
pub struct PackageTable {
    pub symbols: HashMap<String, SymbolInfo>,
}

#[derive(Clone, Debug)]
pub struct SymbolInfo {
    pub kind: SymKind,
    pub public: bool,
    pub span: Span,
    pub model_fields: Vec<ModelFieldInfo>,
}

#[derive(Clone, Debug)]
pub struct ModelFieldInfo {
    pub name: String,
    pub required: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymKind {
    Fn { returns_result: bool },
    Class,
    Model,
    ConstBinding,
    LetBinding,
}

impl SymbolInfo {
    pub fn from_decl(d: &TopDecl) -> Self {
        match d {
            TopDecl::ModuleBinding(b) => SymbolInfo {
                kind: if b.is_const { SymKind::ConstBinding } else { SymKind::LetBinding },
                public: b.public,
                span: b.span,
                model_fields: vec![],
            },
            TopDecl::Fn(f) => SymbolInfo {
                kind: SymKind::Fn { returns_result: type_is_result(f.return_type.as_ref()) },
                public: f.public,
                span: f.span,
                model_fields: vec![],
            },
            TopDecl::Class(c) => SymbolInfo { kind: SymKind::Class, public: c.public, span: c.span, model_fields: vec![] },
            TopDecl::Model(m) => {
                let fields = m.members.iter().filter_map(|mm| match mm {
                    ModelMember::Field(f) => Some(ModelFieldInfo {
                        name: f.name.name.clone(),
                        required: !f.options.primary
                            && f.options.auto.is_none()
                            && f.options.default.is_none()
                            && f.ty.nullable_count == 0,
                    }),
                    _ => None,
                }).collect();
                SymbolInfo { kind: SymKind::Model, public: m.public, span: m.span, model_fields: fields }
            }
            TopDecl::PostType(p) => SymbolInfo { kind: SymKind::Class, public: p.public, span: p.span, model_fields: vec![] },
            TopDecl::Taxonomy(t) => SymbolInfo { kind: SymKind::Class, public: t.public, span: t.span, model_fields: vec![] },
            TopDecl::Endpoint(e) => SymbolInfo { kind: SymKind::Class, public: e.public, span: e.span, model_fields: vec![] },
            TopDecl::Hook(h) => SymbolInfo { kind: SymKind::Class, public: h.public, span: h.span, model_fields: vec![] },
            TopDecl::Filter(f) => SymbolInfo { kind: SymKind::Fn { returns_result: type_is_result(Some(&f.return_type)) }, public: f.public, span: f.span, model_fields: vec![] },
            TopDecl::AdminPage(a) => SymbolInfo { kind: SymKind::Class, public: a.public, span: a.span, model_fields: vec![] },
            TopDecl::Block(b) => SymbolInfo { kind: SymKind::Class, public: b.public, span: b.span, model_fields: vec![] },
            TopDecl::Component(c) => SymbolInfo { kind: SymKind::Fn { returns_result: false }, public: c.public, span: c.span, model_fields: vec![] },
        }
    }
}

pub fn type_is_result(ty: Option<&Type>) -> bool {
    match ty {
        Some(t) => matches!(&t.base, TypeBase::Named { name, .. } if name == "Result"),
        None => false,
    }
}

fn type_is_void(ty: &Type) -> bool {
    ty.nullable_count == 0 && matches!(&ty.base, TypeBase::Named { name, .. } if name == "void")
}

#[derive(Clone, Copy, PartialEq)]
enum FnCtx {
    Function { returns_result: bool },
    Method { returns_result: bool },
    Endpoint { has_validate: bool },
    Hook,
    Filter,
    Render,
    Edit,
    None,
}

#[derive(Clone, Copy)]
struct Binding {
    mutable: bool,
}

struct Checker<'a> {
    table: &'a PackageTable,
    import_labels: &'a HashMap<String, bool>,
    strict_capabilities: bool,
    post_type_slugs: &'a HashSet<String>,
    diags: Vec<Diagnostic>,
    scopes: Vec<HashMap<String, Binding>>,
    ctx: FnCtx,
    in_transaction: bool,
    loop_depth: usize,
    in_template: bool,
    self_bound: bool,
    cur_return_present: bool,
}

pub fn check_file(
    unit: &CompilationUnit,
    table: &PackageTable,
    import_labels: &HashMap<String, bool>,
    is_app_entry: bool,
    post_type_slugs: &HashSet<String>,
    strict_capabilities: bool,
) -> Vec<Diagnostic> {
    let mut c = Checker {
        table,
        import_labels,
        post_type_slugs,
        strict_capabilities,
        diags: Vec::new(),
        scopes: vec![HashMap::new()],
        ctx: FnCtx::None,
        in_transaction: false,
        loop_depth: 0,
        in_template: false,
        self_bound: false,
        cur_return_present: false,
    };
    match unit {
        CompilationUnit::App(a) => {
            if is_app_entry {
                c.check_header(&a.plugin.header);
            }
            for d in &a.plugin.decls {
                c.walk_top_decl(d);
            }
        }
        CompilationUnit::Module(m) => {
            for d in &m.decls {
                c.walk_top_decl(d);
            }
        }
    }
    c.diags
}

impl<'a> Checker<'a> {
    fn err(&mut self, code: &str, msg: &str, span: Span, hint: Option<&str>) {
        self.diags.push(Diagnostic { severity: Severity::Error, code: code.to_string(), message: msg.to_string(), spans: vec![span], hint: hint.map(|h| h.to_string()), phase: Phase::Check });
    }
    fn warn(&mut self, code: &str, msg: &str, span: Span, hint: Option<&str>) {
        self.diags.push(Diagnostic { severity: Severity::Warning, code: code.to_string(), message: msg.to_string(), spans: vec![span], hint: hint.map(|h| h.to_string()), phase: Phase::Check });
    }

    fn lookup(&self, name: &str) -> Option<Binding> {
        for scope in self.scopes.iter().rev() {
            if let Some(b) = scope.get(name) {
                return Some(*b);
            }
        }
        if self.import_labels.contains_key(name) {
            return Some(Binding { mutable: false });
        }
        if let Some(sym) = self.table.symbols.get(name) {
            let mutable = sym.kind == SymKind::LetBinding;
            return Some(Binding { mutable });
        }
        None
    }

    fn declare(&mut self, name: &str, mutable: bool, span: Span) {
        if let Some(scope) = self.scopes.last_mut() {
            if scope.contains_key(name) {
                self.err("E-WPX221", "same-scope redeclaration", span, None);
                return;
            }
            scope.insert(name.to_string(), Binding { mutable });
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }
    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn check_header(&mut self, h: &HeaderDecl) {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        let mut has_php = false;
        let mut has_wp = false;
        for e in &h.entries {
            let (kind, span) = header_entry_kind_span(e);
            *counts.entry(kind).or_insert(0) += 1;
            if *counts.get(kind).unwrap() > 1 {
                self.err("E-WPX226", "duplicate header entry", span, None);
            }
            match e {
                HeaderEntry::Requires { requirements, span } => {
                    for r in requirements {
                        if r.target == "php" { has_php = true; }
                        if r.target == "wordpress" { has_wp = true; }
                    }
                    if !has_php || !has_wp {
                        self.err("E-WPX226", "requires must declare php and wordpress", *span, None);
                    }
                }
                HeaderEntry::Slug { value, span } => {
                    if !valid_slug(value) {
                        self.err("E-WPX226", "invalid slug shape", *span, None);
                    }
                }
                _ => {}
            }
        }
        for req in ["name", "slug", "version", "requires", "api"] {
            if counts.get(&req).copied().unwrap_or(0) == 0 {
                self.err("E-WPX226", &format!("missing required header entry `{}`", req), h.span, None);
            }
        }
    }

    fn walk_top_decl(&mut self, d: &TopDecl) {
        match d {
            TopDecl::ModuleBinding(b) => {
                if !is_const_expr(&b.value) {
                    self.err("E-WPX237", "non-constant module-level initializer", b.span, Some("module bindings take constant expressions"));
                }
            }
            TopDecl::Fn(f) => {
                let returns_result = type_is_result(f.return_type.as_ref());
                let requires_return = f.return_type.as_ref().map(|t| !type_is_void(t)).unwrap_or(false);
                self.walk_params_body(&f.params, &f.body, FnCtx::Function { returns_result }, false, requires_return, f.return_type.is_some(), f.span);
            }
            TopDecl::Component(c) => {
                // Components return templates: Render restrictions, return required.
                self.walk_params_body(&c.params, &c.body, FnCtx::Render, false, true, true, c.span);
            }
            TopDecl::Class(c) => {
                self.push_scope();
                let saved = self.self_bound;
                self.self_bound = true;
                for m in &c.members {
                    match m {
                        ClassMember::Field { default, .. } => {
                            if let Some(e) = default { self.walk_expr(e); }
                        }
                        ClassMember::Fn(f) => {
                            let rr = type_is_result(f.return_type.as_ref());
                            let req = f.return_type.as_ref().map(|t| !type_is_void(t)).unwrap_or(false);
                            self.walk_params_body(&f.params, &f.body, FnCtx::Method { returns_result: rr }, true, req, f.return_type.is_some(), f.span);
                        }
                    }
                }
                self.self_bound = saved;
                self.pop_scope();
            }
            TopDecl::Model(m) => {
                self.check_model(m);
                self.push_scope();
                let saved = self.self_bound;
                self.self_bound = true;
                for mm in &m.members {
                    if let ModelMember::Fn(f) = mm {
                        let rr = type_is_result(f.return_type.as_ref());
                        let req = f.return_type.as_ref().map(|t| !type_is_void(t)).unwrap_or(false);
                        self.walk_params_body(&f.params, &f.body, FnCtx::Method { returns_result: rr }, true, req, f.return_type.is_some(), f.span);
                    }
                }
                self.self_bound = saved;
                self.pop_scope();
            }
            TopDecl::PostType(_) => {}
            TopDecl::Taxonomy(t) => self.check_taxonomy(t),
            TopDecl::Endpoint(e) => self.walk_endpoint(e),
            TopDecl::Hook(h) => {
                self.walk_params_body(&h.params, &h.body, FnCtx::Hook, false, false, false, h.span);
            }
            TopDecl::Filter(f) => {
                let rr = type_is_result(Some(&f.return_type));
                self.walk_params_body(&f.params, &f.body, FnCtx::Filter, false, true, true, f.span);
                let _ = rr;
            }
            TopDecl::AdminPage(a) => {
                let mut adm_perm: Option<&Permission> = None;
                let mut adm_perm_span = a.span;
                let mut seen_title = false;
                let mut seen_perm = false;
                let mut seen_menu = false;
                let mut seen_content = false;
                for item in &a.items {
                    match item {
                        AdminItem::Title { span, .. } => {
                            if seen_title { self.err("E-WPX266", "duplicate admin title entry", *span, None); }
                            seen_title = true;
                        }
                        AdminItem::Menu { span, .. } => {
                            if seen_menu { self.err("E-WPX266", "duplicate admin menu entry", *span, None); }
                            seen_menu = true;
                        }
                        AdminItem::Content { span, .. } => {
                            if seen_content { self.err("E-WPX266", "duplicate admin content entry", *span, None); }
                            seen_content = true;
                        }
                        AdminItem::Permission { permission, span } => {
                            if seen_perm { self.err("E-WPX266", "duplicate admin permission entry", *span, None); }
                            seen_perm = true;
                            adm_perm = Some(permission);
                            adm_perm_span = *span;
                        }
                    }
                }
                match adm_perm {
                    None => self.err("E-WPX201", "admin page has no permission", a.span, Some("declare permission: capability(\"...\")")),
                    Some(p) => match &p.kind {
                        PermissionKind::Public => self.err("E-WPX266", "admin page cannot be public", adm_perm_span, None),
                        PermissionKind::Capability(cap) => self.check_capability(cap, p.span),
                    },
                }
                for item in &a.items {
                    if let AdminItem::Content { items, .. } = item {
                        self.push_scope();
                        let saved_t = self.in_template;
                        let saved_ctx = self.ctx;
                        self.in_template = true;
                        self.ctx = FnCtx::Render;
                        self.walk_template_body(items);
                        self.in_template = saved_t;
                        self.ctx = saved_ctx;
                        self.pop_scope();
                    }
                }
            }
            TopDecl::Block(b) => {
                let has_perm = b.items.iter().any(|i| matches!(i, BlockItem::Permission { .. }));
                if !has_perm {
                    self.err("E-WPX201", "block has no permission", b.span, Some("declare permission: public or permission: capability(\"...\")"));
                }
                for i in &b.items {
                    if let BlockItem::Permission { permission, .. } = i {
                        if let PermissionKind::Capability(cap) = &permission.kind {
                            self.check_capability(cap, permission.span);
                        }
                    }
                }
                for item in &b.items {
                    let render_like = match item {
                        BlockItem::Render { attributes_param, body, span } => Some((attributes_param, body, span, false, &None)),
                        BlockItem::Edit { attributes_param, set_attributes_param, body, span } => Some((attributes_param, body, span, true, set_attributes_param)),
                        _ => None,
                    };
                    if let Some((attributes_param, body, span, is_edit, set_attributes_param)) = render_like {
                        self.push_scope();
                        self.declare(&attributes_param.name.clone(), true, attributes_param.span);
                        if let Some(sp) = set_attributes_param {
                            self.declare(&sp.name.clone(), true, sp.span);
                        }
                        let saved_ctx = self.ctx;
                        self.ctx = if is_edit { FnCtx::Edit } else { FnCtx::Render };
                        for s in &body.statements { self.walk_stmt(s); }
                        if !block_guarantees_return(&body.statements) {
                            let what = if is_edit { "edit" } else { "render" };
                            self.err("E-WPX225", &format!("{what} path can fall through"), *span, None);
                        }
                        self.ctx = saved_ctx;
                        self.pop_scope();
                    }
                }
            }
        }
    }

    fn walk_params_body(&mut self, params: &[Param], body: &Block, ctx: FnCtx, self_is_bound: bool, requires_return: bool, return_present: bool, span: Span) {
        self.push_scope();
        for p in params {
            self.declare(&p.name.name.clone(), true, p.name.span);
        }
        let saved_ctx = self.ctx;
        let saved_self = self.self_bound;
        let saved_loan = self.loop_depth;
        let saved_txn = self.in_transaction;
        let saved_rp = self.cur_return_present;
        self.ctx = ctx;
        self.self_bound = self_is_bound;
        self.loop_depth = 0;
        self.in_transaction = false;
        self.cur_return_present = return_present;
        for s in &body.statements {
            self.walk_stmt(s);
        }
        if requires_return && !block_guarantees_return(&body.statements) {
            self.err("E-WPX225", "missing return on a path", span, None);
        }
        self.ctx = saved_ctx;
        self.self_bound = saved_self;
        self.loop_depth = saved_loan;
        self.in_transaction = saved_txn;
        self.cur_return_present = saved_rp;
        self.pop_scope();
    }

    fn check_taxonomy(&mut self, t: &TaxonomyDecl) {
        let slug_ok = !t.slug.is_empty()
            && t.slug.len() <= 32
            && t.slug.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
            && t.slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
        if !slug_ok {
            self.err("E-WPX269", "taxonomy slug must be a lowercase WordPress key (a-z, 0-9, _, -, max 32)", t.span, None);
        }

        let mut seen: HashMap<&str, Span> = HashMap::new();
        let mut for_seen = false;
        for e in &t.entries {
            let (kind, span) = match e {
                TaxonomyEntry::For { span, .. } => ("for", *span),
                TaxonomyEntry::Label { span, .. } => ("label", *span),
                TaxonomyEntry::Public { span, .. } => ("public", *span),
                TaxonomyEntry::Hierarchical { span, .. } => ("hierarchical", *span),
                TaxonomyEntry::ShowUi { span, .. } => ("show_ui", *span),
                TaxonomyEntry::ShowInRest { span, .. } => ("show_in_rest", *span),
                TaxonomyEntry::RestBase { span, .. } => ("rest_base", *span),
            };
            if seen.insert(kind, span).is_some() {
                self.err("E-WPX269", &format!("duplicate taxonomy entry `{kind}`"), span, None);
            }
            if let TaxonomyEntry::For { post_types, span } = e {
                for_seen = true;
                if post_types.is_empty() {
                    self.err("E-WPX269", "taxonomy `for` must list at least one post type", *span, None);
                }
                let mut targets: HashSet<&str> = HashSet::new();
                for pt in post_types {
                    let ok = !pt.is_empty()
                        && pt.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
                    if !ok {
                        self.err("E-WPX269", &format!("invalid post type `{pt}` in taxonomy `for`"), *span, None);
                    }
                    if !targets.insert(pt.as_str()) {
                        self.err("E-WPX269", &format!("duplicate post type `{pt}` in taxonomy `for`"), *span, None);
                    }
                }
            }
        }
        if !for_seen {
            self.err("E-WPX269", "taxonomy must declare `for: [\"post-type\"]`", t.span, None);
        }
    }

    fn check_model(&mut self, m: &ModelDecl) {
        let mut storages: Vec<StorageKind> = Vec::new();
        let mut tables: Vec<(&String, Span)> = Vec::new();
        let mut post_types: Vec<(&String, Span)> = Vec::new();
        let mut fields: Vec<&ModelField> = Vec::new();
        for mm in &m.members {
            match mm {
                ModelMember::Storage { kind, .. } => storages.push(*kind),
                ModelMember::Table { name, span } => tables.push((name, *span)),
                ModelMember::PostType { name, span } => post_types.push((name, *span)),
                ModelMember::Field(f) => fields.push(f),
                ModelMember::Fn(_) => {}
            }
        }
        if storages.len() != 1 {
            self.err("E-WPX227", "model must declare exactly one storage", m.span, None);
            return;
        }
        let kind = storages[0];
        let mut seen_fields: HashMap<String, Span> = HashMap::new();
        for f in &fields {
            if let Some(first) = seen_fields.get(&f.name.name) {
                let _ = first;
                self.err("E-WPX227", "duplicate model field", f.span, None);
            } else {
                seen_fields.insert(f.name.name.clone(), f.span);
            }
            if f.options.default.is_some() && f.options.auto.is_some() {
                self.err("E-WPX227", "default and auto are mutually exclusive", f.span, None);
            }
            if let Some(auto) = f.options.auto {
                let ok = match auto {
                    AutoKind::Now => matches!(&f.ty.base, TypeBase::Named { name, .. } if name == "datetime"),
                    AutoKind::Uuid => matches!(&f.ty.base, TypeBase::Named { name, .. } if name == "string"),
                };
                if !ok {
                    self.err("E-WPX227", "auto type mismatch", f.span, None);
                }
            }
            if let Some(v) = &f.options.validate {
                self.check_constraint(v);
            }
            let stringy = matches!(&f.ty.base, TypeBase::Named { name, .. } if name == "string" || name == "email");
            if f.options.index || f.options.unique {
                if kind == StorageKind::PostMeta {
                    self.err("E-WPX270", "index and unique are not allowed on post_meta models", f.span, None);
                }
                if f.options.primary {
                    self.err("E-WPX270", "primary fields are already indexed; drop `index`/`unique`", f.span, None);
                }
                if f.options.unique && stringy {
                    self.err("E-WPX270", "unique is not allowed on string or email fields", f.span, Some("use a fixed-size field or validate uniqueness in code"));
                }
            }
        }
        match kind {
            StorageKind::Table => {
                if tables.len() != 1 || tables.iter().any(|(n, _)| n.is_empty()) {
                    self.err("E-WPX227", "table model requires exactly one table name", m.span, None);
                }
                if !post_types.is_empty() {
                    self.err("E-WPX218", "post_type is forbidden on a table model", post_types[0].1, None);
                }
                let primaries: Vec<&&ModelField> = fields.iter().filter(|f| f.options.primary).collect();
                if primaries.len() != 1 {
                    self.err("E-WPX227", "table model requires exactly one primary field", m.span, None);
                } else {
                    let p = primaries[0];
                    let is_int = p.ty.nullable_count == 0 && matches!(&p.ty.base, TypeBase::Named { name, .. } if name == "int");
                    if !is_int {
                        self.err("E-WPX227", "primary field must be int", p.span, None);
                    }
                    if p.options.default.is_some() || p.options.auto.is_some() || p.options.validate.is_some() {
                        self.err("E-WPX227", "primary field may not declare default/auto/validate", p.span, None);
                    }
                }
            }
            StorageKind::PostMeta => {
                if post_types.len() != 1 {
                    self.err("E-WPX217", "post_meta model requires exactly one post_type", m.span, None);
                } else if !self.post_type_slugs.contains(post_types[0].0.as_str()) {
                    self.err("E-WPX217", "post_type names an undeclared postType", post_types[0].1, None);
                }
                if !tables.is_empty() {
                    self.err("E-WPX227", "table is forbidden on a post_meta model", tables[0].1, None);
                }
                for f in &fields {
                    if f.options.primary {
                        self.err("E-WPX227", "primary is forbidden on a post_meta model", f.span, None);
                    }
                }
            }
        }
    }

    fn check_constraint(&mut self, c: &Constraint) {
        for atom in &c.atoms {
            match atom.name.as_str() {
                "required" | "email" => {
                    if !atom.args.is_empty() {
                        self.err("E-WPX239", "constraint takes no arguments", atom.span, None);
                    }
                }
                "string" | "length" => {
                    let ok = atom.args.len() == 2
                        && matches!(&atom.args[0], Expr::Lit { value: Literal::Int(a), .. } if *a >= 0)
                        && matches!(&atom.args[1], Expr::Lit { value: Literal::Int(b), .. } if *b >= 0)
                        && match (&atom.args[0], &atom.args[1]) {
                            (Expr::Lit { value: Literal::Int(a), .. }, Expr::Lit { value: Literal::Int(b), .. }) => a <= b,
                            _ => false,
                        };
                    if !ok {
                        self.err("E-WPX239", "string/length constraint needs literal 0 <= min <= max", atom.span, None);
                    }
                }
                _ => {
                    self.err("E-WPX239", "unknown constraint", atom.span, None);
                }
            }
        }
    }

    fn check_capability(&mut self, cap: &str, span: Span) {
        if !KNOWN_CAPABILITIES.contains(&cap) {
            let msg = format!("unknown capability \"{}\"; plugins may grant it at runtime", cap);
            if self.strict_capabilities {
                self.err("E-WPX210", &msg, span, Some("declare it via a plugin capability, or disable strict_capabilities"));
            } else {
                self.warn("E-WPX210", &msg, span, None);
            }
        }
    }

    fn walk_endpoint(&mut self, e: &EndpointDecl) {
        let mut has_perm = false;
        let mut has_csrf = false;
        let mut paginate: Option<(i64, i64, Span)> = None;
        let mut params_items: Vec<&Vec<Param>> = Vec::new();
        let mut sanitize_entries: Vec<&SanitizeEntry> = Vec::new();
        let mut validate_entries: Vec<&ValidateEntry> = Vec::new();
        let mut has_validate = false;
        let mut perm_count = 0usize;
        let mut csrf_count = 0usize;
        let mut paginate_count = 0usize;
        let mut params_count = 0usize;
        let mut csrf_decl: Option<(CsrfKind, Span)> = None;
        let mut action_span: Option<Span> = None;
        for item in &e.items {
            match item {
                EndpointItem::Permission { permission, span } => {
                    perm_count += 1;
                    if perm_count > 1 {
                        self.err("E-WPX266", "duplicate permission entry", *span, None);
                    }
                    has_perm = true;
                    if let PermissionKind::Capability(cap) = &permission.kind {
                        self.check_capability(cap, permission.span);
                    }
                }
                EndpointItem::Csrf { kind, span } => {
                    csrf_count += 1;
                    if csrf_count > 1 {
                        self.err("E-WPX266", "duplicate csrf entry", *span, None);
                    }
                    has_csrf = true;
                    csrf_decl = Some((*kind, *span));
                }
                EndpointItem::Action { span, .. } => {
                    action_span = Some(*span);
                }
                EndpointItem::Paginate { default, max, span } => {
                    paginate_count += 1;
                    if paginate_count > 1 {
                        self.err("E-WPX266", "duplicate paginate entry", *span, None);
                    }
                    paginate = Some((*default, *max, *span));
                    if *default < 1 || *max < 1 || default > max {
                        self.err("E-WPX228", "invalid paginate bounds", *span, None);
                    }
                }
                EndpointItem::Params { params, span } => {
                    params_count += 1;
                    if params_count > 1 {
                        self.err("E-WPX266", "duplicate params entry", *span, None);
                    }
                    params_items.push(params);
                }
                EndpointItem::Sanitize { entries, .. } => sanitize_entries.extend(entries.iter()),
                EndpointItem::Validate { entries, .. } => {
                    has_validate = true;
                    validate_entries.extend(entries.iter());
                }
                _ => {}
            }
        }
        if !has_perm {
            self.err("E-WPX201", "endpoint has no permission", e.span, Some("declare permission: public or permission: capability(\"...\")"));
        }
        let mutating = matches!(e.method, HttpMethod::Post | HttpMethod::Put | HttpMethod::Patch | HttpMethod::Delete);
        if mutating && !has_csrf {
            self.err("E-WPX215", "mutating endpoint missing csrf", e.span, None);
        }
        if let Some((kind, cspan)) = csrf_decl {
            match kind {
                CsrfKind::Core => {
                    if let Some(aspan) = action_span {
                        self.err("E-WPX266", "csrf: core forbids an action entry", aspan, None);
                    }
                }
                CsrfKind::Ajax | CsrfKind::Custom => {
                    if action_span.is_none() {
                        self.err("E-WPX266", "csrf ajax/custom requires an action entry", cspan, None);
                    }
                }
                CsrfKind::Form => {}
            }
        }

        let (path_params, path_diags) = extract_path_params(&e.path, e.span);
        self.diags.extend(path_diags);
        let mut seen_path: HashSet<&str> = HashSet::new();
        for (nm, _) in &path_params {
            if !seen_path.insert(nm.as_str()) {
                self.err("E-WPX223", "duplicate path placeholder", e.span, None);
            }
        }

        let mut param_names: Vec<(String, Span)> = Vec::new();
        for params in &params_items {
            for p in params.iter() {
                param_names.push((p.name.name.clone(), p.span));
                if matches!(p.name.name.as_str(), "input" | "validated") {
                    self.err("E-WPX222", "params name is reserved", p.span, None);
                }
                if paginate.is_some() && matches!(p.name.name.as_str(), "page" | "per_page") {
                    self.err("E-WPX222", "params redeclares a paginate-owned local", p.span, None);
                }
                if !is_bindable_type(&p.ty) {
                    self.err("E-WPX222", "unbindable params type", p.span, None);
                }
                if seen_path.contains(p.name.name.as_str()) {
                    self.err("E-WPX223", "params name collides with a path parameter", p.span, None);
                }
            }
        }
        {
            let mut seen: HashSet<&str> = HashSet::new();
            for (nm, sp) in &param_names {
                if !seen.insert(nm.as_str()) {
                    self.err("E-WPX222", "duplicate params name", *sp, None);
                }
            }
        }
        if paginate.is_some() {
            for (nm, _) in &path_params {
                if matches!(nm.as_str(), "page" | "per_page") {
                    self.err("E-WPX223", "path parameter collides with a paginate local", e.span, None);
                }
            }
        }

        {
            let mut seen: HashSet<&str> = HashSet::new();
            for en in &sanitize_entries {
                if !seen.insert(en.name.name.as_str()) {
                    self.err("E-WPX239", "duplicate sanitize key", en.span, None);
                }
                for stage in &en.pipeline {
                    if !matches!(stage.as_str(), "trim" | "strip_tags" | "lower" | "upper" | "text") {
                        self.err("E-WPX263", &format!("unknown sanitizer stage `{}`", stage), en.span, None);
                    }
                }
            }
            let mut seen_v: HashSet<&str> = HashSet::new();
            for en in &validate_entries {
                if !seen_v.insert(en.name.name.as_str()) {
                    self.err("E-WPX239", "duplicate validate key", en.span, None);
                }
                self.check_constraint(&en.constraint);
            }
            for en in &sanitize_entries {
                if !seen_v.contains(en.name.name.as_str()) {
                    self.err("E-WPX239", "sanitize key is not in validate", en.span, None);
                }
            }
        }

        let has_paginate = paginate.is_some();
        for item in &e.items {
            if let EndpointItem::Statement(Statement::Return { value: Some(v), .. }) = item {
                if !has_paginate && chain_contains(v, "all") && !chain_contains(v, "page") && !chain_contains(v, "limit") {
                    self.err("E-WPX214", "unbounded list returned from endpoint", v.span(), None);
                }
            }
        }

        self.push_scope();
        if let Some(scope) = self.scopes.last_mut() {
            for (nm, _) in &path_params {
                scope.insert(nm.clone(), Binding { mutable: false });
            }
            for (nm, _) in &param_names {
                scope.insert(nm.clone(), Binding { mutable: false });
            }
            if has_paginate {
                scope.insert("page".to_string(), Binding { mutable: false });
                scope.insert("per_page".to_string(), Binding { mutable: false });
            }
        }
        let saved_ctx = self.ctx;
        let saved_loop = self.loop_depth;
        let saved_txn = self.in_transaction;
        let saved_self = self.self_bound;
        self.ctx = FnCtx::Endpoint { has_validate };
        self.loop_depth = 0;
        self.in_transaction = false;
        self.self_bound = false;
        for item in &e.items {
            if let EndpointItem::Statement(s) = item {
                self.walk_stmt(s);
            }
        }
        self.ctx = saved_ctx;
        self.loop_depth = saved_loop;
        self.in_transaction = saved_txn;
        self.self_bound = saved_self;
        self.pop_scope();
    }

    fn walk_block(&mut self, b: &Block) {
        self.push_scope();
        for s in &b.statements {
            self.walk_stmt(s);
        }
        self.pop_scope();
    }

    fn walk_stmt(&mut self, s: &Statement) {
        match s {
            Statement::Let { name, value, .. } => {
                self.walk_expr(value);
                if let BindingName::Name(n) = name {
                    self.declare(&n.name.clone(), true, n.span);
                }
            }
            Statement::Const { name, value, .. } => {
                self.walk_expr(value);
                self.declare(&name.name.clone(), false, name.span);
            }
            Statement::Assign { target, value, span } => {
                self.walk_place(target, *span);
                self.walk_expr(value);
            }
            Statement::Return { value, .. } => {
                if let Some(v) = value {
                    self.walk_expr(v);
                }
            }
            Statement::If { condition, then_block, else_ifs, else_block, .. } => {
                self.walk_expr(condition);
                self.walk_block(then_block);
                for (c, b) in else_ifs {
                    self.walk_expr(c);
                    self.walk_block(b);
                }
                if let Some(b) = else_block {
                    self.walk_block(b);
                }
            }
            Statement::For { name, iterable, body, .. } => {
                self.walk_expr(iterable);
                self.push_scope();
                if let Some(scope) = self.scopes.last_mut() {
                    scope.insert(name.name.clone(), Binding { mutable: true });
                }
                self.loop_depth += 1;
                for st in &body.statements {
                    self.walk_stmt(st);
                }
                self.loop_depth -= 1;
                self.pop_scope();
            }
            Statement::While { condition, body, .. } => {
                self.walk_expr(condition);
                self.push_scope();
                self.loop_depth += 1;
                for st in &body.statements {
                    self.walk_stmt(st);
                }
                self.loop_depth -= 1;
                self.pop_scope();
            }
            Statement::Break { span } | Statement::Continue { span } => {
                if self.loop_depth == 0 {
                    self.err("E-WPX224", "break/continue outside a loop", *span, None);
                }
            }
            Statement::UnsafePhp { raw, span } => {
                if (self.in_transaction || self.in_template) && raw_contains_return(raw) {
                    self.err("E-WPX256", "raw PHP return in owned flow", *span, None);
                }
                if self.cur_return_present && raw_contains_return(raw) {
                    self.warn("E-WPX253", "raw PHP return crosses the declared return type (unchecked)", *span, None);
                }
                if raw_has_unqualified_class_ref(raw) {
                    self.warn("E-WPX255", "unqualified class name in unsafe php", *span, None);
                }
            }
            Statement::Transaction { body, span } => {
                if self.in_transaction {
                    self.err("E-WPX219", "nested transaction", *span, None);
                }
                let saved_loop = self.loop_depth;
                let saved_txn = self.in_transaction;
                self.in_transaction = true;
                self.loop_depth = 0;
                self.walk_block(body);
                self.loop_depth = saved_loop;
                self.in_transaction = saved_txn;
            }
            Statement::Expr { expr, .. } => {
                if is_bare_result_call(expr, self.table) {
                    self.err("E-WPX213", "unused Result", expr.span(), Some("use ?, match, or let _ = ..."));
                }
                self.walk_expr(expr);
            }
        }
    }

    fn walk_place(&mut self, e: &Expr, _stmt_span: Span) {
        match e {
            Expr::Ident(i) => match self.lookup(&i.name) {
                None => self.err("E-WPX221", "name not in scope", i.span, None),
                Some(b) if !b.mutable => self.err("E-WPX221", "assignment to immutable binding", i.span, None),
                _ => {}
            },
            Expr::Self_ { span } => {
                self.err("E-WPX221", "bare self is not assignable", *span, None);
            }
            Expr::Member { target, .. } => self.walk_place_root(target),
            Expr::Index { target, index, .. } => {
                self.walk_place_root(target);
                self.walk_expr(index);
            }
            _ => self.walk_expr(e),
        }
    }

    fn walk_place_root(&mut self, e: &Expr) {
        match e {
            Expr::Ident(i) => {
                if self.lookup(&i.name).is_none() && !self.table.symbols.contains_key(&i.name) {
                    self.err("E-WPX221", "name not in scope", i.span, None);
                }
            }
            Expr::Self_ { .. } => {}
            Expr::Member { target, .. } => self.walk_place_root(target),
            Expr::Index { target, index, .. } => {
                self.walk_place_root(target);
                self.walk_expr(index);
            }
            _ => self.walk_expr(e),
        }
    }

    fn walk_expr(&mut self, e: &Expr) {
        match e {
            Expr::Lit { .. } | Expr::Empty { .. } => {}
            Expr::Ident(i) => {
                if self.lookup(&i.name).is_none() {
                    self.err("E-WPX221", "name not in scope", i.span, None);
                }
            }
            Expr::Self_ { span } => {
                if !self.self_bound {
                    self.err("E-WPX221", "self is not bound here", *span, None);
                }
            }
            Expr::Unary { expr, .. } => self.walk_expr(expr),
            Expr::Binary { lhs, rhs, .. } => {
                self.walk_expr(lhs);
                self.walk_expr(rhs);
            }
            Expr::Coalesce { lhs, rhs, .. } => {
                self.walk_expr(lhs);
                self.walk_expr(rhs);
            }
            Expr::Member { target, .. } => self.walk_member_base(target),
            Expr::Index { target, index, .. } => {
                self.walk_expr(target);
                self.walk_expr(index);
            }
            Expr::Call { .. } => self.walk_call_chain(e),
            Expr::Try { expr, span } => {
                let ctx_ok = if self.in_template {
                    false
                } else {
                    match self.ctx {
                        FnCtx::Endpoint { .. } => true,
                        FnCtx::Function { returns_result } => returns_result,
                        FnCtx::Method { returns_result } => returns_result,
                        _ => false,
                    }
                };
                let operand_bad = match &**expr {
                    Expr::Lit { .. } => true,
                    Expr::Call { target, .. } => matches!(&**target, Expr::Member { name, .. } if name.name == "find"),
                    _ => false,
                };
                if !ctx_ok || operand_bad {
                    self.err("E-WPX220", "? misuse", *span, None);
                }
                self.walk_expr(expr);
            }
            Expr::List { items, .. } => {
                for it in items { self.walk_expr(it); }
            }
            Expr::Record { entries, .. } => {
                for en in entries { self.walk_expr(&en.value); }
            }
            Expr::Match { subject, arms, .. } => {
                self.walk_expr(subject);
                for arm in arms {
                    self.push_scope();
                    match &arm.pattern {
                        Pattern::Success { payload, .. } | Pattern::Failure { payload, .. } => {
                            if let ConstructorPayload::Bind(id) = payload {
                                if let Some(scope) = self.scopes.last_mut() {
                                    scope.insert(id.name.clone(), Binding { mutable: true });
                                }
                            }
                        }
                        _ => {}
                    }
                    self.walk_expr(&arm.value);
                    self.pop_scope();
                }
            }
            Expr::Template { items, .. } => {
                let saved = self.in_template;
                self.in_template = true;
                self.walk_template_body(items);
                self.in_template = saved;
            }
            Expr::Block(b) => self.walk_block(b),
        }
    }

    fn walk_member_base(&mut self, target: &Expr) {
        match target {
            Expr::Ident(_) => {}
            Expr::Self_ { span } => {
                if !self.self_bound {
                    self.err("E-WPX221", "self is not bound here", *span, None);
                }
            }
            _ => self.walk_expr(target),
        }
    }

    fn walk_call_chain(&mut self, e: &Expr) {
        self.analyze_chain(e);
        self.check_create_fill(e);
        self.walk_chain_target(e);
    }

    fn walk_chain_target(&mut self, e: &Expr) {
        match e {
            Expr::Call { target, args, .. } => {
                self.walk_chain_target(target);
                for a in args {
                    self.walk_expr(a);
                }
            }
            Expr::Member { target, .. } => self.walk_chain_target(target),
            Expr::Try { expr, .. } => self.walk_expr(expr),
            Expr::Ident(i) => {
                match i.name.as_str() {
                    "validated" => {
                        let ok = matches!(self.ctx, FnCtx::Endpoint { has_validate: true });
                        if !ok {
                            self.err("E-WPX221", "validated() is not in scope here", i.span, None);
                        }
                    }
                    "input" => {
                        let ok = matches!(self.ctx, FnCtx::Endpoint { .. });
                        if !ok {
                            self.err("E-WPX221", "input() is not in scope here", i.span, None);
                        }
                    }
                    _ => {}
                }
            }
            Expr::Self_ { span } => {
                if !self.self_bound {
                    self.err("E-WPX221", "self is not bound here", *span, None);
                }
            }
            _ => self.walk_expr(e),
        }
    }

    fn analyze_chain(&mut self, head: &Expr) {
        let mut methods: Vec<(String, Span)> = Vec::new();
        collect_chain(head, &mut methods);
        let root = chain_root(head);
        let is_ident_root = matches!(root, Expr::Ident(_));
        for (name, span) in &methods {
            if name == "lock" && is_ident_root && !self.in_transaction {
                self.err("E-WPX238", "Type.lock outside a transaction", *span, None);
                break;
            }
        }
        let mut seen: HashMap<&str, usize> = HashMap::new();
        for (name, span) in &methods {
            if matches!(name.as_str(), "select" | "page" | "limit") {
                let c = seen.entry(name.as_str()).or_insert(0);
                *c += 1;
                if *c > 1 {
                    self.err("E-WPX238", "repeated query clause", *span, None);
                }
            }
        }
        let has_page = methods.iter().any(|(n, _)| n == "page");
        let has_limit = methods.iter().any(|(n, _)| n == "limit");
        if has_page && has_limit {
            self.err("E-WPX238", "page and limit on one chain", head.span(), None);
        }
    }

    fn check_create_fill(&mut self, e: &Expr) {
        let Expr::Call { target, args, span } = e else { return };
        let Expr::Member { target: recv, name, .. } = &**target else { return };
        if name.name != "create" {
            return;
        }
        let Expr::Ident(type_ident) = &**recv else { return };
        let Some(sym) = self.table.symbols.get(&type_ident.name) else { return };
        if sym.kind != SymKind::Model {
            return;
        }
        let Some(first) = args.first() else { return };
        let Expr::Record { entries, .. } = first else { return };
        let mut keys: HashSet<String> = HashSet::new();
        for en in entries {
            keys.insert(record_key_name(&en.key));
        }
        for f in &sym.model_fields {
            if f.required && !keys.contains(&f.name) {
                self.err("E-WPX216", &format!("create cannot fill field `{}`", f.name), *span, None);
            }
        }
    }

    fn walk_template_body(&mut self, items: &[TemplateItem]) {
        let mut pending: Option<(Option<Ident>, Span)> = None;
        for item in items {
            match item {
                TemplateItem::TableOf { query, alias, span } => {
                    if let Some((_, pspan)) = pending.take() {
                        self.err("E-WPX229", "table of without columns", pspan, None);
                    }
                    if chain_contains(query, "all") && !chain_contains(query, "page") && !chain_contains(query, "limit") {
                        self.err("E-WPX214", "unbounded list in table of", query.span(), None);
                    }
                    self.walk_expr(query);
                    pending = Some((alias.clone(), *span));
                }
                TemplateItem::Columns { items: citems, span } => {
                    match pending.take() {
                        None => {
                            self.err("E-WPX229", "columns without table of", *span, None);
                            self.walk_template_body(citems);
                        }
                        Some((alias, _)) => {
                            self.push_scope();
                            if let Some(a) = alias {
                                if let Some(scope) = self.scopes.last_mut() {
                                    scope.insert(a.name.clone(), Binding { mutable: true });
                                }
                            }
                            self.walk_template_body(citems);
                            self.pop_scope();
                        }
                    }
                }
                TemplateItem::Element { name, args, body, span } => {
                    if name.name == "raw" {
                        self.warn("E-WPX264", "raw() emits unescaped output", *span, None);
                    }
                    if matches!(name.name.as_str(), "script" | "style") && self.ctx != FnCtx::Edit {
                        let has_output = body.as_ref().map(|b| !b.is_empty()).unwrap_or(false);
                        if has_output {
                            self.err("E-WPX265", "expression output in script/style has no context", *span, None);
                        }
                    }
                    match args {
                        ElementArgs::Attrs(attrs) => {
                            for a in attrs {
                                if a.name.len() > 2 && a.name.to_ascii_lowercase().starts_with("on") && self.ctx != FnCtx::Edit {
                                    self.err("E-WPX265", "expression in event-handler attribute has no context", a.span, None);
                                }
                                self.walk_expr(&a.value);
                            }
                        }
                        ElementArgs::Expr(ex) => self.walk_expr(ex),
                        ElementArgs::None => {}
                    }
                    if let Some(b) = body {
                        self.walk_template_body(b);
                    }
                }
                TemplateItem::Output(e) => self.walk_expr(e),
                TemplateItem::UnsafePhp { raw, span } => {
                    self.warn("E-WPX257", "unsafe php in template output position", *span, None);
                    if raw_contains_return(raw) {
                        self.err("E-WPX256", "raw PHP return in template", *span, None);
                    }
                }
                TemplateItem::Return { value, span } => {
                    self.err("E-WPX256", "return inside a template", *span, None);
                    if let Some(v) = value {
                        self.walk_expr(v);
                    }
                }
            }
        }
        if let Some((_, pspan)) = pending {
            self.err("E-WPX229", "table of without columns", pspan, None);
        }
    }
}

fn header_entry_kind_span(e: &HeaderEntry) -> (&'static str, Span) {
    match e {
        HeaderEntry::Name { span, .. } => ("name", *span),
        HeaderEntry::Slug { span, .. } => ("slug", *span),
        HeaderEntry::Version { span, .. } => ("version", *span),
        HeaderEntry::Requires { span, .. } => ("requires", *span),
        HeaderEntry::ApiVersion { span, .. } => ("api", *span),
        HeaderEntry::DropOnUninstall { span, .. } => ("drop_on_uninstall", *span),
    }
}

fn valid_slug(s: &str) -> bool {
    !s.is_empty()
        && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
}

fn is_bindable_type(ty: &Type) -> bool {
    match &ty.base {
        TypeBase::Decimal { .. } => true,
        TypeBase::Named { name, args } => {
            args.is_empty() && matches!(name.as_str(), "string" | "int" | "datetime" | "email")
        }
    }
}

fn extract_path_params(path: &str, span: Span) -> (Vec<(String, Span)>, Vec<Diagnostic>) {
    let chars: Vec<char> = path.chars().collect();
    let mut out: Vec<(String, Span)> = Vec::new();
    let mut diags: Vec<Diagnostic> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '{' => {
                let mut j = i + 1;
                let mut name = String::new();
                let mut closed = false;
                while j < chars.len() {
                    if chars[j] == '}' { closed = true; break; }
                    if chars[j] == '/' { break; }
                    name.push(chars[j]);
                    j += 1;
                }
                let valid_name = !name.is_empty()
                    && name.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false)
                    && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
                if !closed || !valid_name {
                    diags.push(Diagnostic { severity: Severity::Error, code: "E-WPX223".to_string(), message: "malformed path placeholder".to_string(), spans: vec![span], hint: None, phase: Phase::Check });
                } else {
                    out.push((name, span));
                }
                i = if closed { j + 1 } else { j.max(i + 1) };
            }
            '}' => {
                diags.push(Diagnostic { severity: Severity::Error, code: "E-WPX223".to_string(), message: "malformed path placeholder".to_string(), spans: vec![span], hint: None, phase: Phase::Check });
                i += 1;
            }
            '/' => {
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }
    (out, diags)
}

fn block_guarantees_return(stmts: &[Statement]) -> bool {
    stmts.iter().any(stmt_guarantees_return)
}

fn stmt_guarantees_return(s: &Statement) -> bool {
    match s {
        Statement::Return { .. } => true,
        Statement::UnsafePhp { .. } => true,
        Statement::If { then_block, else_ifs, else_block, .. } => {
            if else_block.is_none() { return false; }
            block_guarantees_return(&then_block.statements)
                && else_ifs.iter().all(|(_, b)| block_guarantees_return(&b.statements))
                && else_block.as_ref().map(|b| block_guarantees_return(&b.statements)).unwrap_or(false)
        }
        Statement::Expr { expr, .. } => match expr {
            Expr::Block(b) => block_guarantees_return(&b.statements),
            Expr::Match { arms, .. } => {
                !arms.is_empty() && arms.iter().all(|a| match &a.value {
                    Expr::Block(b) => block_guarantees_return(&b.statements),
                    _ => false,
                })
            }
            _ => false,
        },
        _ => false,
    }
}

fn is_const_expr(e: &Expr) -> bool {
    match e {
        Expr::Lit { .. } => true,
        Expr::Unary { expr, .. } => is_const_expr(expr),
        Expr::Call { target, args, .. } => {
            matches!(&**target, Expr::Ident(i) if matches!(i.name.as_str(), "decimal" | "int" | "string" | "datetime" | "email"))
                && args.iter().all(is_const_expr)
        }
        _ => false,
    }
}

fn is_bare_result_call(e: &Expr, table: &PackageTable) -> bool {
    match e {
        Expr::Call { target, .. } => match &**target {
            Expr::Member { name, .. } => matches!(name.name.as_str(), "find_or_fail" | "create" | "save" | "lock" | "refresh"),
            Expr::Ident(i) => {
                if matches!(i.name.as_str(), "success" | "failure") {
                    return true;
                }
                matches!(table.symbols.get(&i.name), Some(sym) if matches!(sym.kind, SymKind::Fn { returns_result: true }))
            }
            _ => false,
        },
        _ => false,
    }
}

fn collect_chain(e: &Expr, out: &mut Vec<(String, Span)>) {
    match e {
        Expr::Call { target, .. } => match &**target {
            Expr::Member { target: inner, name, .. } => {
                collect_chain(inner, out);
                out.push((name.name.clone(), name.span));
            }
            other => collect_chain(other, out),
        },
        Expr::Member { target, .. } => collect_chain(target, out),
        Expr::Try { expr, .. } => collect_chain(expr, out),
        _ => {}
    }
}

fn chain_root(e: &Expr) -> Expr {
    match e {
        Expr::Call { target, .. } => chain_root(target),
        Expr::Member { target, .. } => chain_root(target),
        Expr::Try { expr, .. } => chain_root(expr),
        other => other.clone(),
    }
}

fn chain_contains(e: &Expr, method: &str) -> bool {
    let mut v: Vec<(String, Span)> = Vec::new();
    collect_chain(e, &mut v);
    v.iter().any(|(n, _)| n == method)
}

fn record_key_name(k: &RecordKey) -> String {
    match k {
        RecordKey::Ident(s) | RecordKey::Keyword(s) | RecordKey::Str(s) => s.clone(),
    }
}

pub fn raw_contains_return(raw: &str) -> bool {
    let chars: Vec<char> = raw.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' { i += 1; }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') { i += 1; }
            i = (i + 2).min(chars.len());
            continue;
        }
        if c == '\'' || c == '"' || c == '`' {
            let q = c;
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' { i += 2; continue; }
                if chars[i] == q { i += 1; break; }
                i += 1;
            }
            continue;
        }
        if c == '<' && i + 2 < chars.len() && chars[i + 1] == '<' && chars[i + 2] == '<' {
            i += 3;
            while i < chars.len() && (chars[i] == ' ' || chars[i] == '\t') { i += 1; }
            let mut label = String::new();
            if i < chars.len() && (chars[i] == '"' || chars[i] == '\'') {
                let q = chars[i];
                i += 1;
                while i < chars.len() && chars[i] != q { label.push(chars[i]); i += 1; }
                if i < chars.len() { i += 1; }
            } else {
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') { label.push(chars[i]); i += 1; }
            }
            while i < chars.len() && chars[i] != '\n' { i += 1; }
            if i < chars.len() { i += 1; }
            while i < chars.len() {
                let line_start = i;
                let mut j = i;
                while j < chars.len() && (chars[j] == ' ' || chars[j] == '\t') { j += 1; }
                let label_chars: Vec<char> = label.chars().collect();
                if !label.is_empty() && j + label_chars.len() <= chars.len() && chars[j..j + label_chars.len()] == label_chars[..] {
                    i = j + label_chars.len();
                    break;
                }
                while i < chars.len() && chars[i] != '\n' { i += 1; }
                if i < chars.len() { i += 1; }
                let _ = line_start;
            }
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') { i += 1; }
            let word: String = chars[start..i].iter().collect();
            if word == "return" {
                return true;
            }
            continue;
        }
        i += 1;
    }
    false
}

pub const KNOWN_CAPABILITIES: &[&str] = &[
    "activate_plugin", "activate_plugins", "create_users", "delete_others_pages", "delete_others_posts",
    "delete_pages", "delete_plugins", "delete_posts", "delete_private_pages", "delete_private_posts",
    "delete_published_pages", "delete_published_posts", "delete_themes", "delete_user", "delete_users",
    "edit_comment", "edit_css", "edit_dashboard", "edit_files", "edit_others_pages", "edit_others_posts",
    "edit_pages", "edit_plugins", "edit_posts", "edit_private_pages", "edit_private_posts",
    "edit_published_pages", "edit_published_posts", "edit_theme_options", "edit_themes", "edit_user",
    "edit_users", "import", "install_plugins", "install_themes", "list_users", "manage_links",
    "manage_options", "moderate_comments", "promote_user", "promote_users", "publish_pages",
    "publish_posts", "read", "read_private_pages", "read_private_posts", "remove_user", "remove_users",
    "switch_themes", "unfiltered_html", "update_core", "update_plugins", "update_themes", "upgrade_network",
    "upload_files", "edit_comment", "approve_comments", "delete_comments", "edit_approved_comments",
];

pub fn raw_has_unqualified_class_ref(raw: &str) -> bool {
    const BUILTINS: &[&str] = &[
        "DateTimeImmutable", "DateTime", "DateTimeZone", "Exception", "Error", "Throwable",
        "DivisionByZeroError", "TypeError", "RuntimeException", "stdClass", "WP_Error",
        "WP_REST_Request", "WP_Post", "WP_Term", "WP_User",
    ];
    let chars: Vec<char> = raw.chars().collect();
    let mut prev_word: Option<String> = None;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let capitalized = word.chars().next().map(|f| f.is_ascii_uppercase()).unwrap_or(false);
            let prev_char = if start > 0 { Some(chars[start - 1]) } else { None };
            let next_is_static = i + 1 < chars.len() && chars[i] == ':' && chars[i + 1] == ':';
            if capitalized && prev_char != Some('\\') && !BUILTINS.contains(&word.as_str()) {
                if prev_word.as_deref() == Some("new") {
                    return true;
                }
                if next_is_static && prev_char.map(|p| !(p.is_ascii_alphanumeric() || p == '_' || p == '$')).unwrap_or(true) {
                    return true;
                }
            }
            prev_word = Some(word);
            continue;
        }
        i += 1;
    }
    false
}
