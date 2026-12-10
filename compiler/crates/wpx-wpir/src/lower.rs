use std::collections::{HashMap, HashSet};

use wpx_ast::*;
use wpx_check::{ast_to_ty, Ty};
use wpx_resolve::resolve::decls_of;
use wpx_resolve::{RegistrationKind, ResolvedProject};

use crate::wpir::*;

#[derive(Clone)]
struct MFieldL {
    name: String,
    ty: Ty,
    primary: bool,
    has_auto: bool,
    auto: Option<AutoKind>,
    default: Option<LitVal>,
    nullable: bool,
}

#[derive(Clone)]
struct ModelL {
    storage: StorageKind,
    fields: Vec<MFieldL>,
}

pub fn lower_project(project: &ResolvedProject, types: &HashMap<Span, Ty>) -> WpirProgram {
    let mut lw = Lowerer {
        types,
        models: HashMap::new(),
        classes: HashSet::new(),
        fns: HashSet::new(),
        components: HashMap::new(),
        visible: HashSet::new(),
        result_context: false,
    };
    lw.build_tables(project);
    let mut modules: Vec<WpirModule> = Vec::new();
    for f in &project.files {
        let mut decls: Vec<WDecl> = Vec::new();
        for d in decls_of(&f.unit) {
            decls.push(lw.lower_top_decl(&d));
        }
        modules.push(WpirModule {
            package_id: f.package_id.clone(),
            path: f.path.clone(),
            file_id: unit_file_id(&f.unit),
            decls,
        });
    }
    let registrations = group_registrations(project);
    WpirProgram { modules, registrations }
}

fn unit_file_id(unit: &CompilationUnit) -> u32 {
    match unit {
        CompilationUnit::App(a) => a.span.file_id,
        CompilationUnit::Module(m) => m.span.file_id,
    }
}

fn group_registrations(project: &ResolvedProject) -> Vec<WpGroup> {
    let mut rest: Vec<RegRef> = Vec::new();
    let mut post_types: Vec<RegRef> = Vec::new();
    let mut taxonomies: Vec<RegRef> = Vec::new();
    let mut blocks: Vec<RegRef> = Vec::new();
    let mut admin: Vec<RegRef> = Vec::new();
    let mut load: Vec<RegRef> = Vec::new();
    for r in &project.registrations {
        let item = RegRef { package_id: r.package_id.clone(), path: r.path.clone(), decl_index: r.decl_index, kind: r.kind, span: r.span };
        match r.kind {
            RegistrationKind::Endpoint => rest.push(item),
            RegistrationKind::PostType => post_types.push(item),
            RegistrationKind::Taxonomy => taxonomies.push(item),
            RegistrationKind::Block => blocks.push(item),
            RegistrationKind::AdminPage => admin.push(item),
            RegistrationKind::Hook | RegistrationKind::Filter => load.push(item),
        }
    }
    let mut init: Vec<RegRef> = post_types;
    init.extend(taxonomies);
    init.extend(blocks);
    let mut groups: Vec<WpGroup> = Vec::new();
    if !rest.is_empty() {
        groups.push(WpGroup { action: WpAction::RestApiInit, priority: 0, items: rest });
    }
    if !init.is_empty() {
        groups.push(WpGroup { action: WpAction::Init, priority: 9, items: init });
    }
    if !admin.is_empty() {
        groups.push(WpGroup { action: WpAction::AdminMenu, priority: 9, items: admin });
    }
    if !load.is_empty() {
        groups.push(WpGroup { action: WpAction::Load, priority: 0, items: load });
    }
    groups
}

pub fn litval_of(l: &Literal) -> LitVal {
    match l {
        Literal::Int(v) => LitVal::Int(*v),
        Literal::Str(s) => LitVal::Str(s.clone()),
        Literal::Bool(b) => LitVal::Bool(*b),
        Literal::Null => LitVal::Null,
    }
}

struct Lowerer<'a> {
    types: &'a HashMap<Span, Ty>,
    models: HashMap<String, ModelL>,
    classes: HashSet<String>,
    fns: HashSet<String>,
    /// 8.4 components: name -> ordered prop names.
    components: HashMap<String, Vec<String>>,
    visible: HashSet<String>,
    result_context: bool,
}

impl<'a> Lowerer<'a> {
    fn ty_of(&self, e: &Expr) -> Ty {
        self.types.get(&e.span()).cloned().unwrap_or(Ty::Unknown)
    }
    fn conv(&self, t: &Type) -> Ty {
        ast_to_ty(t, &self.visible)
    }

    fn build_tables(&mut self, project: &ResolvedProject) {
        for f in &project.files {
            for d in decls_of(&f.unit) {
                match &d {
                    TopDecl::Class(c) => {
                        self.visible.insert(c.name.name.clone());
                        self.classes.insert(c.name.name.clone());
                    }
                    TopDecl::Model(m) => {
                        self.visible.insert(m.name.name.clone());
                    }
                    TopDecl::Fn(fd) => {
                        self.fns.insert(fd.name.name.clone());
                    }
                    TopDecl::Component(cd) => {
                        self.components.insert(
                            cd.name.name.clone(),
                            cd.params.iter().map(|p| p.name.name.clone()).collect(),
                        );
                    }
                    _ => {}
                }
            }
        }
        for f in &project.files {
            for d in decls_of(&f.unit) {
                if let TopDecl::Model(m) = &d {
                    let mut storage = StorageKind::Table;
                    let mut fields: Vec<MFieldL> = Vec::new();
                    for mm in &m.members {
                        match mm {
                            ModelMember::Storage { kind, .. } => storage = *kind,
                            ModelMember::Field(fd) => {
                                let ty = self.conv(&fd.ty);
                                fields.push(MFieldL {
                                    name: fd.name.name.clone(),
                                    ty: ty.clone(),
                                    primary: fd.options.primary,
                                    has_auto: fd.options.auto.is_some(),
                                    auto: fd.options.auto,
                                    default: fd.options.default.as_ref().map(litval_of),
                                    nullable: ty.is_nullable(),
                                });
                            }
                            _ => {}
                        }
                    }
                    self.models.insert(m.name.name.clone(), ModelL { storage, fields });
                }
            }
        }
    }

    fn lower_top_decl(&mut self, d: &TopDecl) -> WDecl {
        match d {
            TopDecl::ModuleBinding(b) => {
                let ty = match &b.ty {
                    Some(t) => self.conv(t),
                    None => self.types.get(&b.value.span()).cloned().unwrap_or(Ty::Unknown),
                };
                let saved = self.result_context;
                self.result_context = false;
                let value = self.lower_expr(&b.value);
                self.result_context = saved;
                WDecl::Binding(WBinding { name: b.name.name.clone(), public: b.public, is_const: b.is_const, ty, value, span: b.span })
            }
            TopDecl::Fn(f) => WDecl::Fn(self.lower_fn(f)),
            TopDecl::Component(c) => {
                let params: Vec<WParam> = c.params.iter().map(|p| WParam { name: p.name.name.clone(), ty: self.conv(&p.ty), default: None }).collect();
                let saved = self.result_context;
                self.result_context = false;
                let body = self.lower_body(&c.body, false);
                self.result_context = saved;
                WDecl::Component(WComponent { name: c.name.name.clone(), params, body, span: c.span })
            }
            TopDecl::Class(c) => {
                let mut fields: Vec<WField> = Vec::new();
                for m in &c.members {
                    if let ClassMember::Field { is_const, name, ty, default, span } = m {
                        let saved = self.result_context;
                        self.result_context = false;
                        let default_e = default.as_ref().map(|e| self.lower_expr(e));
                        self.result_context = saved;
                        fields.push(WField { name: name.name.clone(), ty: self.conv(ty), is_const: *is_const, default: default_e, span: *span });
                    }
                }
                let methods: Vec<WFn> = c.members.iter().filter_map(|m| match m {
                    ClassMember::Fn(fd) => Some(self.lower_fn(fd)),
                    _ => None,
                }).collect();
                WDecl::Class(WClass { name: c.name.name.clone(), public: c.public, fields, methods, span: c.span })
            }
            TopDecl::Model(m) => {
                let mut storage = StorageKind::Table;
                let mut table: Option<String> = None;
                let mut post_type: Option<String> = None;
                let mut fields: Vec<WModelField> = Vec::new();
                for mm in &m.members {
                    match mm {
                        ModelMember::Storage { kind, .. } => storage = *kind,
                        ModelMember::Table { name, .. } => table = Some(name.clone()),
                        ModelMember::PostType { name, .. } => post_type = Some(name.clone()),
                        ModelMember::Field(fd) => {
                            fields.push(WModelField {
                                name: fd.name.name.clone(),
                                ty: self.conv(&fd.ty),
                                primary: fd.options.primary,
                                default: fd.options.default.as_ref().map(litval_of),
                                auto: fd.options.auto,
                                validate: fd.options.validate.clone(),
                                index: fd.options.index,
                                unique: fd.options.unique,
                            });
                        }
                        ModelMember::Fn(_) => {}
                    }
                }
                let methods: Vec<WFn> = m.members.iter().filter_map(|mm| match mm {
                    ModelMember::Fn(fd) => Some(self.lower_fn(fd)),
                    _ => None,
                }).collect();
                WDecl::Model(WModel { name: m.name.name.clone(), public: m.public, storage, table, post_type, fields, methods, span: m.span })
            }
            TopDecl::PostType(p) => {
                let mut label = None;
                let mut public_flag = None;
                let mut show_ui = None;
                let mut supports: Vec<WExpr> = Vec::new();
                let mut show_in_rest = None;
                let mut rest_base = None;
                for e in &p.entries {
                    match e {
                        PostTypeEntry::Label { value, .. } => label = Some(value.clone()),
                        PostTypeEntry::Public { value, .. } => public_flag = Some(*value),
                        PostTypeEntry::ShowUi { value, .. } => show_ui = Some(*value),
                        PostTypeEntry::Supports { value, .. } => supports = value.iter().map(|x| self.lower_expr(x)).collect(),
                        PostTypeEntry::ShowInRest { value, .. } => show_in_rest = Some(*value),
                        PostTypeEntry::RestBase { value, .. } => rest_base = Some(value.clone()),
                    }
                }
                WDecl::PostType(WPostType { name: p.name.clone(), public: p.public, label, public_flag, show_ui, supports, show_in_rest, rest_base, span: p.span })
            }
            TopDecl::Taxonomy(t) => {
                let mut post_types = Vec::new();
                let mut label = None;
                let mut public_flag = None;
                let mut hierarchical = None;
                let mut show_ui = None;
                let mut show_in_rest = None;
                let mut rest_base = None;
                for e in &t.entries {
                    match e {
                        TaxonomyEntry::For { post_types: pts, .. } => post_types = pts.clone(),
                        TaxonomyEntry::Label { value, .. } => label = Some(value.clone()),
                        TaxonomyEntry::Public { value, .. } => public_flag = Some(*value),
                        TaxonomyEntry::Hierarchical { value, .. } => hierarchical = Some(*value),
                        TaxonomyEntry::ShowUi { value, .. } => show_ui = Some(*value),
                        TaxonomyEntry::ShowInRest { value, .. } => show_in_rest = Some(*value),
                        TaxonomyEntry::RestBase { value, .. } => rest_base = Some(value.clone()),
                    }
                }
                WDecl::Taxonomy(WTaxonomy { slug: t.slug.clone(), public: t.public, post_types, label, public_flag, hierarchical, show_ui, show_in_rest, rest_base, span: t.span })
            }
            TopDecl::Endpoint(e) => WDecl::Endpoint(self.lower_endpoint(e)),
            TopDecl::Hook(h) => {
                let params: Vec<(String, Ty)> = h.params.iter().map(|p| (p.name.name.clone(), self.conv(&p.ty))).collect();
                let body = self.lower_body(&h.body, false);
                WDecl::Hook(WHook { name: h.name.name.clone(), public: h.public, params, priority: h.priority, body, span: h.span })
            }
            TopDecl::Filter(f) => {
                let params: Vec<(String, Ty)> = f.params.iter().map(|p| (p.name.name.clone(), self.conv(&p.ty))).collect();
                let ret = self.conv(&f.return_type);
                let body = self.lower_body(&f.body, matches!(ret, Ty::Result(_)));
                WDecl::Filter(WFilter { name: f.name.name.clone(), public: f.public, params, ret, priority: f.priority, body, span: f.span })
            }
            TopDecl::AdminPage(a) => {
                let mut title = None;
                let mut permission = None;
                let mut menu_label = None;
                let mut menu_position = None;
                let mut menu_icon = None;
                let mut content: Option<WTemplate> = None;
                for item in &a.items {
                    match item {
                        AdminItem::Title { value, .. } => title = Some(value.clone()),
                        AdminItem::Permission { permission: p, .. } => permission = Some(lower_permission(p)),
                        AdminItem::Menu { entries, .. } => {
                            for en in entries {
                                match en {
                                    MenuEntry::Label { value, .. } => menu_label = Some(value.clone()),
                                    MenuEntry::Position { value, .. } => menu_position = Some(*value),
                                    MenuEntry::Icon { value, .. } => menu_icon = Some(value.clone()),
                                }
                            }
                        }
                        AdminItem::Content { items, .. } => {
                            content = Some(WTemplate { items: self.lower_template(items) });
                        }
                    }
                }
                WDecl::AdminPage(WAdminPage { slug: a.slug.clone(), public: a.public, title, permission, menu_label, menu_position, menu_icon, content, span: a.span })
            }
            TopDecl::Block(b) => {
                let mut title = None;
                let mut category = None;
                let mut permission = None;
                let mut attributes: Vec<WAttr> = Vec::new();
                let mut render: Option<WRender> = None;
                let mut edit: Option<WEdit> = None;
                for item in &b.items {
                    match item {
                        BlockItem::Title { value, .. } => title = Some(value.clone()),
                        BlockItem::Category { value, .. } => category = Some(value.clone()),
                        BlockItem::Permission { permission: p, .. } => permission = Some(lower_permission(p)),
                        BlockItem::Attributes { entries, .. } => {
                            for en in entries {
                                attributes.push(WAttr { name: en.name.clone(), ty: self.conv(&en.ty), default: en.default.as_ref().map(litval_of) });
                            }
                        }
                        BlockItem::Render { attributes_param, body, span } => {
                            let saved = self.result_context;
                            self.result_context = false;
                            let wbody: Vec<WStmt> = body.statements.iter().map(|s| self.lower_stmt(s)).collect();
                            self.result_context = saved;
                            render = Some(WRender { param: attributes_param.name.clone(), body: wbody, span: *span });
                        }
                        BlockItem::Edit { attributes_param, set_attributes_param, body, span } => {
                            let saved = self.result_context;
                            self.result_context = false;
                            let wbody: Vec<WStmt> = body.statements.iter().map(|s| self.lower_stmt(s)).collect();
                            self.result_context = saved;
                            edit = Some(WEdit {
                                param: attributes_param.name.clone(),
                                set_param: set_attributes_param.as_ref().map(|p| p.name.clone()),
                                body: wbody,
                                span: *span,
                            });
                        }
                    }
                }
                WDecl::Block(WBlock { name: b.name.clone(), public: b.public, title, category, permission, attributes, render, edit, span: b.span })
            }
        }
    }

    fn lower_fn(&mut self, f: &FnDecl) -> WFn {
        let params: Vec<WParam> = f.params.iter().map(|p| WParam { name: p.name.name.clone(), ty: self.conv(&p.ty), default: p.default.as_ref().map(litval_of) }).collect();
        let ret = match &f.return_type {
            Some(t) => self.conv(t),
            None => Ty::Void,
        };
        let body = self.lower_body(&f.body, matches!(ret, Ty::Result(_)));
        WFn { name: f.name.name.clone(), public: f.public, params, ret, body, span: f.span }
    }

    fn lower_body(&mut self, b: &Block, result_context: bool) -> Vec<WStmt> {
        let saved = self.result_context;
        self.result_context = result_context;
        let out: Vec<WStmt> = b.statements.iter().map(|s| self.lower_stmt(s)).collect();
        self.result_context = saved;
        out
    }

    fn lower_endpoint(&mut self, e: &EndpointDecl) -> WEndpoint {
        let mut permission: Option<WPermission> = None;
        let mut csrf_kind: Option<String> = None;
        let mut csrf_action: Option<String> = None;
        let mut params: Vec<WParam> = Vec::new();
        let mut paginate: Option<(i64, i64)> = None;
        let mut sanitize: Vec<WSanitize> = Vec::new();
        let mut validate: Vec<WValidateEntry> = Vec::new();
        for item in &e.items {
            match item {
                EndpointItem::Permission { permission: p, .. } => permission = Some(lower_permission(p)),
                EndpointItem::Csrf { kind, .. } => {
                    csrf_kind = Some(match kind {
                        CsrfKind::Core => "core".to_string(),
                        CsrfKind::Form => "form".to_string(),
                        CsrfKind::Ajax => "ajax".to_string(),
                        CsrfKind::Custom => "custom".to_string(),
                    });
                }
                EndpointItem::Action { name, .. } => csrf_action = Some(name.clone()),
                EndpointItem::Paginate { default, max, .. } => paginate = Some((*default, *max)),
                EndpointItem::Params { params: ps, .. } => {
                    for p in ps {
                        params.push(WParam { name: p.name.name.clone(), ty: self.conv(&p.ty), default: p.default.as_ref().map(litval_of) });
                    }
                }
                EndpointItem::Sanitize { entries, .. } => {
                    for en in entries {
                        sanitize.push(WSanitize { field: en.name.name.clone(), stages: en.pipeline.clone(), span: en.span });
                    }
                }
                EndpointItem::Validate { entries, .. } => {
                    for en in entries {
                        validate.push(WValidateEntry { field: en.name.name.clone(), constraint: en.constraint.clone(), span: en.span });
                    }
                }
                EndpointItem::Statement(_) => {}
            }
        }
        let csrf = csrf_kind.map(|kind| WCsrf { kind, action: csrf_action });
        let saved = self.result_context;
        self.result_context = true;
        let mut lowered_body: Vec<WStmt> = Vec::new();
        for item in &e.items {
            if let EndpointItem::Statement(s) = item {
                lowered_body.push(self.lower_stmt(s));
            }
        }
        self.result_context = saved;
        WEndpoint {
            method: method_str(e.method),
            path: e.path.clone(),
            path_params: extract_path_params(&e.path),
            permission,
            csrf,
            params,
            paginate,
            sanitize,
            validate,
            body: lowered_body,
            span: e.span,
        }
    }

    fn lower_stmts(&mut self, stmts: &[Statement]) -> Vec<WStmt> {
        stmts.iter().map(|s| self.lower_stmt(s)).collect()
    }

    fn lower_stmt(&mut self, s: &Statement) -> WStmt {
        let span = stmt_span(s);
        let kind = match s {
            Statement::Let { name, ty, value, .. } => {
                let vty = match ty {
                    Some(t) => self.conv(t),
                    None => self.types.get(&value.span()).cloned().unwrap_or(Ty::Unknown),
                };
                let v = self.lower_expr(value);
                let nm = match name {
                    BindingName::Name(i) => i.name.clone(),
                    BindingName::Discard { .. } => "_".to_string(),
                };
                WStmtKind::Let { name: nm, ty: vty, value: v }
            }
            Statement::Const { name, ty, value, .. } => {
                let vty = match ty {
                    Some(t) => self.conv(t),
                    None => self.types.get(&value.span()).cloned().unwrap_or(Ty::Unknown),
                };
                let v = self.lower_expr(value);
                WStmtKind::Const { name: name.name.clone(), ty: vty, value: v }
            }
            Statement::Assign { target, value, .. } => {
                let place = self.lower_place(target);
                let v = self.lower_expr(value);
                WStmtKind::Assign { place, value: v }
            }
            Statement::Return { value, .. } => WStmtKind::Return(value.as_ref().map(|v| self.lower_expr(v))),
            Statement::If { condition, then_block, else_ifs, else_block, .. } => {
                let cond = self.lower_expr(condition);
                let then = self.lower_stmts(&then_block.statements);
                let mut eis: Vec<(WExpr, Vec<WStmt>)> = Vec::new();
                for (c, b) in else_ifs {
                    eis.push((self.lower_expr(c), self.lower_stmts(&b.statements)));
                }
                let els = else_block.as_ref().map(|b| self.lower_stmts(&b.statements));
                WStmtKind::If { cond, then, else_ifs: eis, else_: els }
            }
            Statement::For { name, iterable, body, .. } => {
                let it = self.lower_expr(iterable);
                let b = self.lower_stmts(&body.statements);
                WStmtKind::ForIn { var: name.name.clone(), iterable: it, body: b }
            }
            Statement::While { condition, body, .. } => {
                let c = self.lower_expr(condition);
                let b = self.lower_stmts(&body.statements);
                WStmtKind::While { cond: c, body: b }
            }
            Statement::Break { .. } => WStmtKind::Break,
            Statement::Continue { .. } => WStmtKind::Continue,
            Statement::UnsafePhp { raw, .. } => WStmtKind::UnsafePhp { raw: raw.clone() },
            Statement::Transaction { body, .. } => {
                let b = self.lower_stmts(&body.statements);
                WStmtKind::Transaction { body: b, result_context: self.result_context }
            }
            Statement::Expr { expr, .. } => WStmtKind::ExprStmt(self.lower_expr(expr)),
        };
        WStmt { kind, span }
    }

    fn lower_place(&mut self, e: &Expr) -> WPlace {
        match e {
            Expr::Ident(i) => WPlace::Local(i.name.clone()),
            Expr::Self_ { .. } => WPlace::Local("self".to_string()),
            Expr::Member { target, name, .. } => {
                if matches!(&**target, Expr::Self_ { .. }) {
                    WPlace::SelfField(name.name.clone())
                } else {
                    let r = self.lower_expr(target);
                    WPlace::Field { receiver: Box::new(r), field: name.name.clone() }
                }
            }
            Expr::Index { target, index, .. } => {
                let b = self.lower_expr(target);
                let i = self.lower_expr(index);
                WPlace::Index { base: Box::new(b), index: Box::new(i) }
            }
            _ => {
                let r = self.lower_expr(e);
                WPlace::Field { receiver: Box::new(r), field: String::new() }
            }
        }
    }
}

fn lower_permission(p: &Permission) -> WPermission {
    match &p.kind {
        PermissionKind::Public => WPermission::Public,
        PermissionKind::Capability(c) => WPermission::Capability(c.clone()),
    }
}

fn method_str(m: HttpMethod) -> String {
    match m {
        HttpMethod::Get => "GET",
        HttpMethod::Head => "HEAD",
        HttpMethod::Post => "POST",
        HttpMethod::Put => "PUT",
        HttpMethod::Patch => "PATCH",
        HttpMethod::Delete => "DELETE",
    }
    .to_string()
}

fn stmt_span(s: &Statement) -> Span {
    match s {
        Statement::Let { span, .. } => *span,
        Statement::Const { span, .. } => *span,
        Statement::Assign { span, .. } => *span,
        Statement::Return { span, .. } => *span,
        Statement::If { span, .. } => *span,
        Statement::For { span, .. } => *span,
        Statement::While { span, .. } => *span,
        Statement::Break { span } => *span,
        Statement::Continue { span } => *span,
        Statement::UnsafePhp { span, .. } => *span,
        Statement::Transaction { span, .. } => *span,
        Statement::Expr { span, .. } => *span,
    }
}

fn extract_path_params(path: &str) -> Vec<String> {
    let chars: Vec<char> = path.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '{' {
            let mut j = i + 1;
            let mut name = String::new();
            while j < chars.len() && chars[j] != '}' {
                name.push(chars[j]);
                j += 1;
            }
            if j < chars.len() && !name.is_empty() {
                out.push(name);
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

impl<'a> Lowerer<'a> {
    fn lower_expr(&mut self, e: &Expr) -> WExpr {
        let ty = self.ty_of(e);
        let scale = self.compute_scale(e, &ty);
        let kind = self.lower_expr_kind(e);
        WExpr { kind, ty, span: e.span(), scale }
    }

    fn compute_scale(&mut self, e: &Expr, ty: &Ty) -> Option<ScaleFact> {
        let Expr::Binary { op, lhs, rhs, .. } = e else { return None };
        if !matches!(ty, Ty::Decimal { .. }) {
            return None;
        }
        let lt = self.types.get(&lhs.span()).cloned().unwrap_or(Ty::Unknown);
        let rt = self.types.get(&rhs.span()).cloned().unwrap_or(Ty::Unknown);
        let scale_of = |t: &Ty| -> Option<Option<u32>> {
            match t {
                Ty::Decimal { scale } => Some(*scale),
                Ty::Int => Some(Some(0)),
                _ => None,
            }
        };
        match (scale_of(&lt), scale_of(&rt)) {
            (Some(Some(a)), Some(Some(b))) => Some(ScaleFact::Known(match op {
                BinOp::Mul => a + b,
                _ => a.max(b),
            })),
            _ => Some(ScaleFact::Carried),
        }
    }

    fn dummy_null(&self, span: Span) -> WExpr {
        WExpr { kind: WExprKind::Lit(LitVal::Null), ty: Ty::Null, span, scale: None }
    }

    fn lower_expr_kind(&mut self, e: &Expr) -> WExprKind {
        match e {
            Expr::Lit { value, .. } => WExprKind::Lit(litval_of(value)),
            Expr::Ident(i) => WExprKind::Ident(i.name.clone()),
            Expr::Self_ { .. } => WExprKind::Self_,
            Expr::Unary { op, expr, .. } => {
                let inner = self.lower_expr(expr);
                WExprKind::Unary { op: *op, expr: Box::new(inner) }
            }
            Expr::Binary { op, lhs, rhs, .. } => {
                let l = self.lower_expr(lhs);
                let r = self.lower_expr(rhs);
                WExprKind::Binary { op: *op, lhs: Box::new(l), rhs: Box::new(r) }
            }
            Expr::Coalesce { lhs, rhs, .. } => {
                let l = self.lower_expr(lhs);
                let r = self.lower_expr(rhs);
                WExprKind::Coalesce { lhs: Box::new(l), rhs: Box::new(r) }
            }
            Expr::Member { target, name, .. } => {
                if let Expr::Ident(tid) = &**target {
                    if self.models.contains_key(&tid.name) {
                        return WExprKind::FieldRef { model: tid.name.clone(), field: name.name.clone() };
                    }
                }
                let r = self.lower_expr(target);
                WExprKind::FieldGet { receiver: Box::new(r), field: name.name.clone() }
            }
            Expr::Index { target, index, .. } => {
                let b = self.lower_expr(target);
                let i = self.lower_expr(index);
                WExprKind::Index { base: Box::new(b), index: Box::new(i) }
            }
            Expr::Call { .. } => self.lower_call(e),
            Expr::Try { expr, .. } => {
                let v = self.lower_expr(expr);
                WExprKind::EarlyExit { value: Box::new(v) }
            }
            Expr::List { items, .. } => WExprKind::ListLit(items.iter().map(|x| self.lower_expr(x)).collect()),
            Expr::Record { entries, .. } => WExprKind::RecordLit(entries.iter().map(|en| (record_key_string(&en.key), self.lower_expr(&en.value))).collect()),
            Expr::Empty { .. } => WExprKind::RecordLit(vec![]),
            Expr::Match { subject, arms, .. } => {
                let s = self.lower_expr(subject);
                let mut warms: Vec<(WPattern, WExpr)> = Vec::new();
                for a in arms {
                    let pat = lower_pattern(&a.pattern);
                    let v = self.lower_expr(&a.value);
                    warms.push((pat, v));
                }
                WExprKind::Match { subject: Box::new(s), arms: warms }
            }
            Expr::Template { items, .. } => WExprKind::Template(WTemplate { items: self.lower_template(items) }),
            Expr::Block(b) => WExprKind::Block(self.lower_stmts(&b.statements)),
        }
    }

    fn lower_call(&mut self, e: &Expr) -> WExprKind {
        let Expr::Call { target, args, span } = e else { return WExprKind::Lit(LitVal::Null) };
        let span = *span;
        match &**target {
            Expr::Ident(id) => self.lower_ident_call(id, args, span, e),
            Expr::Member { target: recv, name, .. } => self.lower_member_call(e, recv, name, args),
            _ => {
                let r = self.lower_expr(target);
                let lowered_args: Vec<WExpr> = args.iter().map(|a| self.lower_expr(a)).collect();
                WExprKind::MethodCall { receiver: Box::new(r), method: String::new(), args: lowered_args }
            }
        }
    }

    fn lower_ident_call(&mut self, id: &Ident, args: &[Expr], span: Span, whole: &Expr) -> WExprKind {
        let name = id.name.as_str();
        match name {
            "int" | "decimal" | "string" | "datetime" | "email" => {
                if args.len() == 1 {
                    if let Some(folded) = fold_literal_convert(name, &args[0]) {
                        return WExprKind::Lit(folded);
                    }
                    let a = self.lower_expr(&args[0]);
                    let call_ty = self.ty_of(whole);
                    let fallible = call_ty.is_nullable();
                    let kind = match name {
                        "int" => ConvertKind::Int,
                        "decimal" => ConvertKind::Decimal,
                        "string" => ConvertKind::Str,
                        "datetime" => ConvertKind::DateTime,
                        _ => ConvertKind::Email,
                    };
                    return WExprKind::Convert { kind, arg: Box::new(a), fallible };
                }
                WExprKind::Call { callee: Callee::Native { symbol: name.to_string(), adapter: None }, args: args.iter().map(|a| self.lower_expr(a)).collect() }
            }
            "success" => {
                let v = args.first().map(|a| Box::new(self.lower_expr(a)));
                WExprKind::Success { value: v }
            }
            "failure" => {
                let sp = args.first().map(|a| a.span()).unwrap_or(span);
                let code = match args.first() { Some(a) => self.lower_expr(a), None => self.dummy_null(sp) };
                let msg = match args.get(1) { Some(a) => self.lower_expr(a), None => self.dummy_null(sp) };
                WExprKind::Failure { code: Box::new(code), message: Box::new(msg) }
            }
            "validated" => WExprKind::Validated,
            "round" => {
                let arg = args.first().map(|a| Box::new(self.lower_expr(a))).unwrap_or_else(|| Box::new(self.dummy_null(span)));
                let places = args.get(1).map(|a| Box::new(self.lower_expr(a))).unwrap_or_else(|| Box::new(self.dummy_null(span)));
                WExprKind::RoundDecimal { arg, places }
            }
            "use_state" => {
                let a = args.first().map(|a| self.lower_expr(a)).unwrap_or_else(|| self.dummy_null(span));
                WExprKind::Call { callee: Callee::Native { symbol: "__wpx_useState".to_string(), adapter: None }, args: vec![a] }
            }
            "input" => {
                let sp = args.first().map(|a| a.span()).unwrap_or(span);
                let a = match args.first() { Some(x) => self.lower_expr(x), None => self.dummy_null(sp) };
                WExprKind::Input { arg: Box::new(a) }
            }
            _ => {
                let lowered: Vec<WExpr> = args.iter().map(|a| self.lower_expr(a)).collect();
                if self.components.contains_key(name) {
                    WExprKind::Call { callee: Callee::UserFn(component_fn_name(name)), args: lowered }
                } else if self.fns.contains(name) {
                    WExprKind::Call { callee: Callee::UserFn(name.to_string()), args: lowered }
                } else if self.classes.contains(name) {
                    WExprKind::Call { callee: Callee::Constructor(name.to_string()), args: lowered }
                } else {
                    WExprKind::Call { callee: Callee::Native { symbol: name.to_string(), adapter: None }, args: lowered }
                }
            }
        }
    }

    fn lower_member_call(&mut self, whole: &Expr, recv: &Expr, method: &Ident, args: &[Expr]) -> WExprKind {
        // 3.4 §8.2 escape.* wrappers on an undeclared `escape` receiver.
        if let Expr::Ident(rid) = recv {
            if rid.name == "escape" && !self.models.contains_key("escape") {
                let symbol = match method.name.as_str() {
                    "html" => Some("esc_html"),
                    "url" => Some("esc_url"),
                    "html_post" => Some("wp_kses_post"),
                    _ => None,
                };
                if let Some(symbol) = symbol {
                    let recv_ty = self.types.get(&recv.span()).cloned().unwrap_or(Ty::Unknown);
                    if recv_ty.is_unknown() {
                        return WExprKind::Call { callee: Callee::Native { symbol: symbol.to_string(), adapter: None }, args: args.iter().map(|a| self.lower_expr(a)).collect() };
                    }
                }
            }
        }
        if let Some(plan) = self.try_query_plan(whole) {
            return WExprKind::QueryPlan(plan);
        }
        if let Expr::Ident(rid) = recv {
            if let Some(info) = self.models.get(&rid.name).cloned() {
                return self.lower_model_call(&rid.name.clone(), &info, method, args, whole);
            }
        }
        let recv_ty = self.types.get(&recv.span()).cloned().unwrap_or(Ty::Unknown);
        if let Ty::Instance(type_name) = &recv_ty {
            if self.models.contains_key(type_name) {
                match method.name.as_str() {
                    "save" => {
                        let r = self.lower_expr(recv);
                        let fields: Vec<String> = self.models[type_name].fields.iter().filter(|f| !f.primary).map(|f| f.name.clone()).collect();
                        return WExprKind::Persistence(PersistenceOp::Save { receiver: Box::new(r), fields });
                    }
                    "refresh" => {
                        let r = self.lower_expr(recv);
                        return WExprKind::Persistence(PersistenceOp::RefreshInstance { receiver: Box::new(r) });
                    }
                    _ => {}
                }
            }
        }
        let r = self.lower_expr(recv);
        let lowered: Vec<WExpr> = args.iter().map(|a| self.lower_expr(a)).collect();
        WExprKind::MethodCall { receiver: Box::new(r), method: method.name.clone(), args: lowered }
    }

    fn lower_model_call(&mut self, model: &str, info: &ModelL, method: &Ident, args: &[Expr], _whole: &Expr) -> WExprKind {
        let arg0 = |lw: &mut Lowerer| -> Box<WExpr> {
            match args.first() {
                Some(a) => Box::new(lw.lower_expr(a)),
                None => Box::new(lw.dummy_null(method.span)),
            }
        };
        match method.name.as_str() {
            "find" => WExprKind::Persistence(PersistenceOp::Find { model: model.to_string(), id: arg0(self) }),
            "find_or_fail" => WExprKind::Persistence(PersistenceOp::FindOrFail { model: model.to_string(), id: arg0(self) }),
            "lock" => WExprKind::Persistence(PersistenceOp::Lock { model: model.to_string(), id: arg0(self) }),
            "refresh" => WExprKind::Persistence(PersistenceOp::RefreshType { model: model.to_string(), id: arg0(self) }),
            "create" => {
                let rec = match args.first() {
                    Some(a) => self.lower_expr(a),
                    None => self.dummy_null(method.span),
                };
                let fill = self.create_fill(model, info, args.first());
                WExprKind::Persistence(PersistenceOp::Create { model: model.to_string(), record: Box::new(rec), fill })
            }
            _ => {
                let r = self.lower_expr(&Expr::Ident(Ident::new(model.to_string(), method.span)));
                let lowered: Vec<WExpr> = args.iter().map(|a| self.lower_expr(a)).collect();
                WExprKind::MethodCall { receiver: Box::new(r), method: method.name.clone(), args: lowered }
            }
        }
    }

    fn create_fill(&self, _model: &str, info: &ModelL, record: Option<&Expr>) -> Vec<FillRule> {
        let provided: Option<Vec<String>> = match record {
            Some(Expr::Record { entries, .. }) => Some(entries.iter().map(|e| record_key_string(&e.key)).collect()),
            _ => None,
        };
        let mut out: Vec<FillRule> = Vec::new();
        for f in &info.fields {
            if f.primary {
                continue;
            }
            if let Some(keys) = &provided {
                if keys.contains(&f.name) {
                    continue;
                }
            }
            if f.has_auto {
                match f.auto {
                    Some(AutoKind::Now) => out.push(FillRule::AutoNow { field: f.name.clone() }),
                    Some(AutoKind::Uuid) => out.push(FillRule::AutoUuid { field: f.name.clone() }),
                    None => {}
                }
            } else if let Some(d) = &f.default {
                out.push(FillRule::Default { field: f.name.clone(), value: d.clone() });
            } else if f.nullable {
                out.push(FillRule::FillNull { field: f.name.clone() });
            }
        }
        out
    }

    fn try_query_plan(&mut self, e: &Expr) -> Option<WQueryPlan> {
        let mut chain: Vec<(&Ident, &[Expr])> = Vec::new();
        let mut cur: &Expr = e;
        loop {
            match cur {
                Expr::Call { target, args, .. } => match &**target {
                    Expr::Member { target: recv, name, .. } => {
                        chain.push((name, args.as_slice()));
                        cur = recv;
                    }
                    _ => break,
                },
                _ => break,
            }
        }
        if chain.is_empty() {
            return None;
        }
        let Expr::Ident(rid) = cur else { return None };
        let model = rid.name.clone();
        if !self.models.contains_key(&model) {
            return None;
        }
        let method_names: Vec<&str> = chain.iter().map(|(n, _)| n.name.as_str()).collect();
        let is_query = method_names.iter().any(|m| matches!(*m, "where" | "select" | "order" | "page" | "limit"))
            || (method_names.len() == 1 && method_names[0] == "all");
        if !is_query {
            return None;
        }
        let row_ty = match self.types.get(&e.span()) {
            Some(Ty::Query { row, .. }) => (**row).clone(),
            _ => Ty::Instance(model.clone()),
        };
        let mut plan = WQueryPlan {
            model: model.clone(),
            predicates: Vec::new(),
            select: None,
            orders: Vec::new(),
            page: None,
            limit: None,
            row_ty,
        };
        for (method, margs) in chain.iter().rev() {
            match method.name.as_str() {
                "all" => {}
                "where" => {
                    if let Some(a) = margs.first() {
                        plan.predicates.push(self.lower_predicate(a, &model));
                    }
                }
                "select" => {
                    let mut fields: Vec<String> = Vec::new();
                    for a in *margs {
                        if let Expr::Member { name, .. } = a {
                            fields.push(name.name.clone());
                        }
                    }
                    plan.select = Some(fields);
                }
                "order" => {
                    if margs.len() >= 2 {
                        let field = match &margs[0] {
                            Expr::Member { name, .. } => name.name.clone(),
                            _ => String::new(),
                        };
                        let dir = match &margs[1] {
                            Expr::Member { name, .. } => name.name.clone(),
                            _ => "asc".to_string(),
                        };
                        plan.orders.push((field, dir));
                    }
                }
                "page" => {
                    if margs.len() >= 2 {
                        let p = self.lower_expr(&margs[0]);
                        let n = self.lower_expr(&margs[1]);
                        plan.page = Some((Box::new(p), Box::new(n)));
                    }
                }
                "limit" => {
                    if let Some(a) = margs.first() {
                        plan.limit = Some(Box::new(self.lower_expr(a)));
                    }
                }
                _ => {}
            }
        }
        Some(plan)
    }

    fn lower_predicate(&mut self, e: &Expr, model: &str) -> WPredicate {
        match e {
            Expr::Binary { op, lhs, rhs, .. } if matches!(op, BinOp::And) => {
                WPredicate::And(vec![self.lower_predicate(lhs, model), self.lower_predicate(rhs, model)])
            }
            Expr::Binary { op, lhs, rhs, .. } if matches!(op, BinOp::Or) => {
                WPredicate::Or(vec![self.lower_predicate(lhs, model), self.lower_predicate(rhs, model)])
            }
            Expr::Binary { op, lhs, rhs, .. } => {
                if let Expr::Member { target, name, .. } = &**lhs {
                    if let Expr::Ident(tid) = &**target {
                        if tid.name == model {
                            let field = name.name.clone();
                            if matches!(&**rhs, Expr::Lit { value: Literal::Null, .. }) && matches!(op, BinOp::Eq) {
                                return WPredicate::IsNull { field, negated: false };
                            }
                            if matches!(&**rhs, Expr::Lit { value: Literal::Null, .. }) && matches!(op, BinOp::Ne) {
                                return WPredicate::IsNull { field, negated: true };
                            }
                            let v = self.lower_expr(rhs);
                            return WPredicate::Compare { field, op: *op, value: Box::new(v) };
                        }
                    }
                }
                WPredicate::Expr(Box::new(self.lower_expr(e)))
            }
            _ => WPredicate::Expr(Box::new(self.lower_expr(e))),
        }
    }

    fn lower_template(&mut self, items: &[TemplateItem]) -> Vec<WTemplateItem> {
        let mut out: Vec<WTemplateItem> = Vec::new();
        let mut pending: Option<(WExpr, Option<String>)> = None;
        for item in items {
            match item {
                TemplateItem::TableOf { query, alias, .. } => {
                    let src = self.lower_expr(query);
                    pending = Some((src, alias.as_ref().map(|a| a.name.clone())));
                }
                TemplateItem::Columns { items: citems, .. } => {
                    match pending.take() {
                        Some((src, row_var)) => {
                            out.push(WTemplateItem::Table { source: src, row_var, body: self.lower_template(citems) });
                        }
                        None => out.extend(self.lower_template(citems)),
                    }
                }
                TemplateItem::Element { name, args, body, .. } => {
                    if let Some(prop_names) = self.components.get(&name.name).cloned() {
                        // 8.4 component invocation: call the generated component fn.
                        let mut by_name: HashMap<String, WExpr> = HashMap::new();
                        match args {
                            ElementArgs::Attrs(list) => {
                                for a in list {
                                    by_name.insert(a.name.clone(), self.lower_expr(&a.value));
                                }
                            }
                            ElementArgs::Expr(ex) => {
                                if prop_names.len() == 1 {
                                    by_name.insert(prop_names[0].clone(), self.lower_expr(ex));
                                }
                            }
                            ElementArgs::None => {}
                        }
                        let call_args: Vec<WExpr> = prop_names
                            .iter()
                            .map(|pn| by_name.remove(pn).unwrap_or_else(|| WExpr {
                                kind: WExprKind::Lit(LitVal::Null),
                                ty: Ty::Unknown,
                                span: name.span,
                                scale: None,
                            }))
                            .collect();
                        out.push(WTemplateItem::Output {
                            expr: WExpr {
                                kind: WExprKind::Call {
                                    callee: Callee::UserFn(component_fn_name(&name.name)),
                                    args: call_args,
                                },
                                ty: Ty::Str,
                                span: name.span,
                                scale: None,
                            },
                            context: OutCtx::Raw,
                        });
                        continue;
                    }
                    if name.name == "raw" {
                        if let ElementArgs::Expr(ex) = args {
                            out.push(WTemplateItem::Output { expr: self.lower_expr(ex), context: OutCtx::Raw });
                            continue;
                        }
                    }
                    if name.name == "link" {
                        if let ElementArgs::Expr(ex) = args {
                            out.push(WTemplateItem::Output { expr: self.lower_expr(ex), context: OutCtx::LinkUrl });
                            continue;
                        }
                    }
                    let attrs: Vec<(String, WExpr, OutCtx)> = match args {
                        ElementArgs::Attrs(list) => list.iter().map(|a| (a.name.clone(), self.lower_expr(&a.value), attr_ctx(&a.name))).collect(),
                        ElementArgs::Expr(ex) => vec![(String::new(), self.lower_expr(ex), OutCtx::Attr)],
                        ElementArgs::None => vec![],
                    };
                    let children: Vec<WTemplateItem> = body.as_ref().map(|b| self.lower_template(b)).unwrap_or_default();
                    out.push(WTemplateItem::Element { tag: name.name.clone(), attrs, children });
                }
                TemplateItem::Output(e) => {
                    out.push(WTemplateItem::Output { expr: self.lower_expr(e), context: OutCtx::Text });
                }
                TemplateItem::UnsafePhp { raw, .. } => {
                    out.push(WTemplateItem::Unsafe { raw: raw.clone() });
                }
                TemplateItem::Return { value, .. } => {
                    out.push(WTemplateItem::Return { value: value.as_ref().map(|v| self.lower_expr(v)) });
                }
            }
        }
        if let Some((src, row_var)) = pending {
            out.push(WTemplateItem::Table { source: src, row_var, body: vec![] });
        }
        out
    }
}

fn lower_pattern(p: &Pattern) -> WPattern {
    match p {
        Pattern::Literal(l) => WPattern::Literal(litval_of(l)),
        Pattern::Wildcard { .. } => WPattern::Wildcard,
        Pattern::Success { payload, .. } => WPattern::Success(match payload {
            ConstructorPayload::Bind(i) => Some(i.name.clone()),
            ConstructorPayload::Discard { .. } => None,
        }),
        Pattern::Failure { payload, .. } => WPattern::Failure(match payload {
            ConstructorPayload::Bind(i) => Some(i.name.clone()),
            ConstructorPayload::Discard { .. } => None,
        }),
    }
}

fn record_key_string(k: &RecordKey) -> String {
    match k {
        RecordKey::Ident(s) | RecordKey::Keyword(s) | RecordKey::Str(s) => s.clone(),
    }
}

fn attr_ctx(name: &str) -> OutCtx {
    match name {
        "href" | "src" | "action" | "cite" | "poster" | "formaction" => OutCtx::UrlAttr,
        _ => OutCtx::Attr,
    }
}

fn fold_literal_convert(kind_name: &str, arg: &Expr) -> Option<LitVal> {
    let Expr::Lit { value, .. } = arg else { return None };
    match (kind_name, value) {
        ("int", Literal::Str(s)) => {
            let t = s.strip_prefix('+').or_else(|| s.strip_prefix('-')).unwrap_or(s.as_str());
            if !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()) {
                s.parse::<i64>().ok().map(LitVal::Int)
            } else {
                None
            }
        }
        ("decimal", Literal::Str(s)) => {
            let t = s.strip_prefix('+').or_else(|| s.strip_prefix('-')).unwrap_or(s.as_str());
            let valid = {
                let mut parts = t.splitn(2, '.');
                let int_ok = parts.next().map(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())).unwrap_or(false);
                let frac_ok = match parts.next() {
                    None => true,
                    Some(f) => !f.is_empty() && f.chars().all(|c| c.is_ascii_digit()),
                };
                int_ok && frac_ok
            };
            if valid { Some(LitVal::Str(s.clone())) } else { None }
        }
        ("datetime", Literal::Str(s)) => Some(LitVal::Str(s.clone())),
        ("email", Literal::Str(s)) => Some(LitVal::Str(s.clone())),
        ("string", Literal::Int(v)) => Some(LitVal::Str(v.to_string())),
        ("string", Literal::Str(s)) => Some(LitVal::Str(s.clone())),
        _ => None,
    }
}
