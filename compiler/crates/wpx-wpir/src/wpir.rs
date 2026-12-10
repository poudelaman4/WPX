use wpx_ast::{AutoKind, BinOp, Constraint, Span, StorageKind, UnaryOp};
use wpx_check::Ty;
use wpx_resolve::RegistrationKind;

#[derive(Clone, Debug)]
pub struct WpirProgram {
    pub modules: Vec<WpirModule>,
    pub registrations: Vec<WpGroup>,
}

#[derive(Clone, Debug)]
pub struct WpirModule {
    pub package_id: String,
    pub path: String,
    pub file_id: u32,
    pub decls: Vec<WDecl>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WpAction {
    RestApiInit,
    Init,
    AdminMenu,
    Load,
}

impl WpAction {
    pub fn name(&self) -> &'static str {
        match self {
            WpAction::RestApiInit => "rest_api_init",
            WpAction::Init => "init",
            WpAction::AdminMenu => "admin_menu",
            WpAction::Load => "load",
        }
    }
}

#[derive(Clone, Debug)]
pub struct WpGroup {
    pub action: WpAction,
    pub priority: u32,
    pub items: Vec<RegRef>,
}

#[derive(Clone, Debug)]
pub struct RegRef {
    pub package_id: String,
    pub path: String,
    pub decl_index: usize,
    pub kind: RegistrationKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum WDecl {
    Fn(WFn),
    Class(WClass),
    Model(WModel),
    PostType(WPostType),
    Taxonomy(WTaxonomy),
    Endpoint(WEndpoint),
    Hook(WHook),
    Filter(WFilter),
    AdminPage(WAdminPage),
    Block(WBlock),
    Component(WComponent),
    Binding(WBinding),
}

#[derive(Clone, Debug)]
pub struct WFn {
    pub name: String,
    pub public: bool,
    pub params: Vec<WParam>,
    pub ret: Ty,
    pub body: Vec<WStmt>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WClass {
    pub name: String,
    pub public: bool,
    pub fields: Vec<WField>,
    pub methods: Vec<WFn>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WField {
    pub name: String,
    pub ty: Ty,
    pub is_const: bool,
    pub default: Option<WExpr>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WModel {
    pub name: String,
    pub public: bool,
    pub storage: StorageKind,
    pub table: Option<String>,
    pub post_type: Option<String>,
    pub fields: Vec<WModelField>,
    pub methods: Vec<WFn>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WModelField {
    pub name: String,
    pub ty: Ty,
    pub primary: bool,
    pub default: Option<LitVal>,
    pub auto: Option<AutoKind>,
    pub validate: Option<Constraint>,
    pub index: bool,
    pub unique: bool,
}

#[derive(Clone, Debug)]
pub struct WPostType {
    pub name: String,
    pub public: bool,
    pub label: Option<String>,
    pub public_flag: Option<bool>,
    pub show_ui: Option<bool>,
    pub supports: Vec<WExpr>,
    pub show_in_rest: Option<bool>,
    pub rest_base: Option<String>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WTaxonomy {
    pub slug: String,
    pub public: bool,
    pub post_types: Vec<String>,
    pub label: Option<String>,
    pub public_flag: Option<bool>,
    pub hierarchical: Option<bool>,
    pub show_ui: Option<bool>,
    pub show_in_rest: Option<bool>,
    pub rest_base: Option<String>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum WPermission {
    Public,
    Capability(String),
}

#[derive(Clone, Debug)]
pub struct WCsrf {
    pub kind: String,
    pub action: Option<String>,
}

#[derive(Clone, Debug)]
pub struct WParam {
    pub name: String,
    pub ty: Ty,
    pub default: Option<LitVal>,
}

#[derive(Clone, Debug)]
pub struct WSanitize {
    pub field: String,
    pub stages: Vec<String>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WValidateEntry {
    pub field: String,
    pub constraint: Constraint,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WEndpoint {
    pub method: String,
    pub path: String,
    pub path_params: Vec<String>,
    pub permission: Option<WPermission>,
    pub csrf: Option<WCsrf>,
    pub params: Vec<WParam>,
    pub paginate: Option<(i64, i64)>,
    pub sanitize: Vec<WSanitize>,
    pub validate: Vec<WValidateEntry>,
    pub body: Vec<WStmt>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WHook {
    pub name: String,
    pub public: bool,
    pub params: Vec<(String, Ty)>,
    pub priority: Option<i64>,
    pub body: Vec<WStmt>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WFilter {
    pub name: String,
    pub public: bool,
    pub params: Vec<(String, Ty)>,
    pub ret: Ty,
    pub priority: Option<i64>,
    pub body: Vec<WStmt>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WAdminPage {
    pub slug: String,
    pub public: bool,
    pub title: Option<String>,
    pub permission: Option<WPermission>,
    pub menu_label: Option<String>,
    pub menu_position: Option<i64>,
    pub menu_icon: Option<String>,
    pub content: Option<WTemplate>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WAttr {
    pub name: String,
    pub ty: Ty,
    pub default: Option<LitVal>,
}

#[derive(Clone, Debug)]
pub struct WRender {
    pub param: String,
    pub body: Vec<WStmt>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WEdit {
    pub param: String,
    pub set_param: Option<String>,
    pub body: Vec<WStmt>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WComponent {
    pub name: String,
    pub params: Vec<WParam>,
    pub body: Vec<WStmt>,
    pub span: Span,
}

/// Generated PHP/JS function name for a component.
/// One generated line mapped to a WPX declaration span (9.5 source maps).
#[derive(Clone, Debug)]
pub struct LineMapEntry {
    /// 1-based line number in the generated file.
    pub gen_line: u32,
    pub file_id: u32,
    pub start: u32,
    pub end: u32,
    pub decl: String,
}

pub fn component_fn_name(name: &str) -> String {
    format!("__wpx_component_{}", name)
}

#[derive(Clone, Debug)]
pub struct WBlock {
    pub name: String,
    pub public: bool,
    pub title: Option<String>,
    pub category: Option<String>,
    pub permission: Option<WPermission>,
    pub attributes: Vec<WAttr>,
    pub render: Option<WRender>,
    pub edit: Option<WEdit>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WBinding {
    pub name: String,
    pub public: bool,
    pub is_const: bool,
    pub ty: Ty,
    pub value: WExpr,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WStmt {
    pub kind: WStmtKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum WStmtKind {
    Let { name: String, ty: Ty, value: WExpr },
    Const { name: String, ty: Ty, value: WExpr },
    Assign { place: WPlace, value: WExpr },
    Return(Option<WExpr>),
    If { cond: WExpr, then: Vec<WStmt>, else_ifs: Vec<(WExpr, Vec<WStmt>)>, else_: Option<Vec<WStmt>> },
    While { cond: WExpr, body: Vec<WStmt> },
    ForIn { var: String, iterable: WExpr, body: Vec<WStmt> },
    Break,
    Continue,
    Transaction { body: Vec<WStmt>, result_context: bool },
    UnsafePhp { raw: String },
    ExprStmt(WExpr),
}

#[derive(Clone, Debug)]
pub enum WPlace {
    Local(String),
    SelfField(String),
    Field { receiver: Box<WExpr>, field: String },
    Index { base: Box<WExpr>, index: Box<WExpr> },
}

#[derive(Clone, Debug)]
pub struct WExpr {
    pub kind: WExprKind,
    pub ty: Ty,
    pub span: Span,
    pub scale: Option<ScaleFact>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScaleFact {
    Known(u32),
    Carried,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LitVal {
    Int(i64),
    Str(String),
    Bool(bool),
    Null,
}

#[derive(Clone, Debug)]
pub enum WExprKind {
    Lit(LitVal),
    Ident(String),
    Self_,
    Unary { op: UnaryOp, expr: Box<WExpr> },
    Binary { op: BinOp, lhs: Box<WExpr>, rhs: Box<WExpr> },
    Coalesce { lhs: Box<WExpr>, rhs: Box<WExpr> },
    Call { callee: Callee, args: Vec<WExpr> },
    MethodCall { receiver: Box<WExpr>, method: String, args: Vec<WExpr> },
    FieldGet { receiver: Box<WExpr>, field: String },
    FieldRef { model: String, field: String },
    Index { base: Box<WExpr>, index: Box<WExpr> },
    ListLit(Vec<WExpr>),
    RecordLit(Vec<(String, WExpr)>),
    Match { subject: Box<WExpr>, arms: Vec<(WPattern, WExpr)> },
    EarlyExit { value: Box<WExpr> },
    Convert { kind: ConvertKind, arg: Box<WExpr>, fallible: bool },
    RoundDecimal { arg: Box<WExpr>, places: Box<WExpr> },
    Success { value: Option<Box<WExpr>> },
    Failure { code: Box<WExpr>, message: Box<WExpr> },
    Validated,
    Input { arg: Box<WExpr> },
    Persistence(PersistenceOp),
    QueryPlan(WQueryPlan),
    Template(WTemplate),
    Block(Vec<WStmt>),
}

#[derive(Clone, Debug)]
pub enum Callee {
    UserFn(String),
    Constructor(String),
    Native { symbol: String, adapter: Option<String> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvertKind {
    Int,
    Decimal,
    Str,
    DateTime,
    Email,
}

#[derive(Clone, Debug)]
pub enum WPattern {
    Literal(LitVal),
    Wildcard,
    Success(Option<String>),
    Failure(Option<String>),
}

#[derive(Clone, Debug)]
pub enum PersistenceOp {
    Find { model: String, id: Box<WExpr> },
    FindOrFail { model: String, id: Box<WExpr> },
    Create { model: String, record: Box<WExpr>, fill: Vec<FillRule> },
    Save { receiver: Box<WExpr>, fields: Vec<String> },
    Lock { model: String, id: Box<WExpr> },
    RefreshType { model: String, id: Box<WExpr> },
    RefreshInstance { receiver: Box<WExpr> },
}

#[derive(Clone, Debug)]
pub enum FillRule {
    Default { field: String, value: LitVal },
    AutoNow { field: String },
    AutoUuid { field: String },
    FillNull { field: String },
}

#[derive(Clone, Debug)]
pub struct WQueryPlan {
    pub model: String,
    pub predicates: Vec<WPredicate>,
    pub select: Option<Vec<String>>,
    pub orders: Vec<(String, String)>,
    pub page: Option<(Box<WExpr>, Box<WExpr>)>,
    pub limit: Option<Box<WExpr>>,
    pub row_ty: Ty,
}

#[derive(Clone, Debug)]
pub enum WPredicate {
    Compare { field: String, op: BinOp, value: Box<WExpr> },
    IsNull { field: String, negated: bool },
    And(Vec<WPredicate>),
    Or(Vec<WPredicate>),
    Expr(Box<WExpr>),
}

#[derive(Clone, Debug)]
pub struct WTemplate {
    pub items: Vec<WTemplateItem>,
}

#[derive(Clone, Debug)]
pub enum WTemplateItem {
    Output { expr: WExpr, context: OutCtx },
    Element { tag: String, attrs: Vec<(String, WExpr, OutCtx)>, children: Vec<WTemplateItem> },
    Table { source: WExpr, row_var: Option<String>, body: Vec<WTemplateItem> },
    Unsafe { raw: String },
    Return { value: Option<WExpr> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutCtx {
    Text,
    Attr,
    UrlAttr,
    Raw,
    LinkUrl,
}

pub fn ty_str(t: &Ty) -> String {
    match t {
        Ty::Int => "int".to_string(),
        Ty::Bool => "bool".to_string(),
        Ty::Str => "string".to_string(),
        Ty::Email => "email".to_string(),
        Ty::DateTime => "datetime".to_string(),
        Ty::Decimal { scale } => match scale {
            Some(s) => format!("decimal(scale={})", s),
            None => "decimal(carried)".to_string(),
        },
        Ty::Void => "void".to_string(),
        Ty::Null => "null".to_string(),
        Ty::Unknown => "unknown".to_string(),
        Ty::Nullable(inner) => format!("{}?", ty_str(inner)),
        Ty::List(inner) => format!("list<{}>", ty_str(inner)),
        Ty::Map(k, v) => format!("map<{},{}>", ty_str(k), ty_str(v)),
        Ty::Result(inner) => format!("Result<{}>", ty_str(inner)),
        Ty::Query { row, model } => format!("Query<{},{}>", ty_str(row), model),
        Ty::Record(fields) => {
            let parts: Vec<String> = fields.iter().map(|(k, v)| format!("{}:{}", k, ty_str(v))).collect();
            format!("{{{}}}", parts.join(","))
        }
        Ty::Instance(name) => name.clone(),
        Ty::FieldRef { model, field, .. } => format!("fieldref({}.{})", model, field),
        Ty::Predicate(inner) => format!("Predicate<{}>", ty_str(inner)),
        Ty::Direction => "direction".to_string(),
    }
}

fn span_str(s: Span) -> String {
    format!("f{}:{}-{}", s.file_id, s.start, s.end)
}

fn lit_str(l: &LitVal) -> String {
    match l {
        LitVal::Int(v) => format!("int({})", v),
        LitVal::Str(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
        LitVal::Bool(b) => format!("bool({})", b),
        LitVal::Null => "null".to_string(),
    }
}

fn binop_str(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Lt => "<",
        BinOp::Le => "<=",
        BinOp::Gt => ">",
        BinOp::Ge => ">=",
        BinOp::Eq => "==",
        BinOp::Ne => "!=",
        BinOp::And => "&&",
        BinOp::Or => "||",
    }
}

fn reg_kind_str(k: RegistrationKind) -> &'static str {
    match k {
        RegistrationKind::Endpoint => "endpoint",
        RegistrationKind::Hook => "hook",
        RegistrationKind::Filter => "filter",
        RegistrationKind::PostType => "postType",
        RegistrationKind::Taxonomy => "taxonomy",
        RegistrationKind::AdminPage => "admin_page",
        RegistrationKind::Block => "block",
    }
}

pub fn dump(program: &WpirProgram) -> String {
    let mut out = String::from("wpir-dump/v1\n");
    for m in &program.modules {
        out.push_str(&format!("(module package={} file={} file_id={}\n", m.package_id, m.path, m.file_id));
        for d in &m.decls {
            dump_decl(d, &mut out, "  ");
        }
        out.push_str(")\n");
    }
    out.push_str("(registrations\n");
    for g in &program.registrations {
        out.push_str(&format!("  (group action={} priority={}\n", g.action.name(), g.priority));
        for it in &g.items {
            out.push_str(&format!("    ({} package={} file={} decl={} span={})\n", reg_kind_str(it.kind), it.package_id, it.path, it.decl_index, span_str(it.span)));
        }
        out.push_str("  )\n");
    }
    out.push_str(")\n");
    out
}

fn dump_decl(d: &WDecl, out: &mut String, ind: &str) {
    match d {
        WDecl::Fn(f) => {
            out.push_str(&format!("{}(fn name={} pub={} ret={} span={} params=[", ind, f.name, f.public, ty_str(&f.ret), span_str(f.span)));
            for p in &f.params {
                out.push_str(&format!("{}:{},", p.name, ty_str(&p.ty)));
            }
            out.push_str("]\n");
            for s in &f.body { dump_stmt(s, out, &format!("{}  ", ind)); }
            out.push_str(&format!("{})\n", ind));
        }
        WDecl::Class(c) => {
            out.push_str(&format!("{}(class name={} pub={} span={}\n", ind, c.name, c.public, span_str(c.span)));
            for f in &c.fields {
                out.push_str(&format!("{}  (field name={} ty={} const={} has_default={} span={}", ind, f.name, ty_str(&f.ty), f.is_const, f.default.is_some(), span_str(f.span)));
                if let Some(def) = &f.default {
                    out.push(' ');
                    dump_expr(def, out);
                }
                out.push_str(")\n");
            }
            for m in &c.methods { dump_decl(&WDecl::Fn(m.clone()), out, &format!("{}  ", ind)); }
            out.push_str(&format!("{})\n", ind));
        }
        WDecl::Model(m) => {
            out.push_str(&format!("{}(model name={} pub={} storage={:?} table={} post_type={} span={}\n", ind, m.name, m.public, m.storage, m.table.clone().unwrap_or_default(), m.post_type.clone().unwrap_or_default(), span_str(m.span)));
            for f in &m.fields {
                out.push_str(&format!("{}  (modelfield name={} ty={} primary={} default={} auto={:?} validate={})\n", ind, f.name, ty_str(&f.ty), f.primary, f.default.as_ref().map(lit_str).unwrap_or_else(|| "-".to_string()), f.auto, f.validate.as_ref().map(|_| "yes").unwrap_or("no")));
            }
            for mm in &m.methods { dump_decl(&WDecl::Fn(mm.clone()), out, &format!("{}  ", ind)); }
            out.push_str(&format!("{})\n", ind));
        }
        WDecl::PostType(p) => {
            out.push_str(&format!("{}(postType name={} pub={} label={} public={:?} show_ui={:?} show_in_rest={:?} rest_base={} span={} supports=[", ind, p.name, p.public, p.label.clone().unwrap_or_default(), p.public_flag, p.show_ui, p.show_in_rest, p.rest_base.clone().unwrap_or_default(), span_str(p.span)));
            for s in &p.supports { dump_expr(s, out); out.push(','); }
            out.push_str("])\n");
        }
        WDecl::Taxonomy(t) => {
            out.push_str(&format!("{}(taxonomy slug={} pub={} for=[{}] label={} public={:?} hierarchical={:?} show_ui={:?} show_in_rest={:?} rest_base={} span={})\n",
                ind, t.slug, t.public, t.post_types.join(","), t.label.clone().unwrap_or_default(), t.public_flag, t.hierarchical, t.show_ui, t.show_in_rest, t.rest_base.clone().unwrap_or_default(), span_str(t.span)));
        }
        WDecl::Endpoint(e) => {
            out.push_str(&format!("{}(endpoint method={} path={} span={} path_params=[{}] permission={} csrf={} paginate={:?}\n", ind, e.method, e.path, span_str(e.span), e.path_params.join(","), permission_str(&e.permission), csrf_str(&e.csrf), e.paginate));
            for p in &e.params {
                out.push_str(&format!("{}  (param name={} ty={} default={})\n", ind, p.name, ty_str(&p.ty), p.default.as_ref().map(lit_str).unwrap_or_else(|| "-".to_string())));
            }
            for s in &e.sanitize {
                out.push_str(&format!("{}  (sanitize field={} stages=[{}] span={})\n", ind, s.field, s.stages.join("."), span_str(s.span)));
            }
            for v in &e.validate {
                out.push_str(&format!("{}  (validate field={} constraint={} span={})\n", ind, v.field, constraint_str(&v.constraint), span_str(v.span)));
            }
            out.push_str(&format!("{}  (boundary EndpointOut)\n", ind));
            for s in &e.body { dump_stmt(s, out, &format!("{}  ", ind)); }
            out.push_str(&format!("{})\n", ind));
        }
        WDecl::Hook(h) => {
            out.push_str(&format!("{}(hook name={} pub={} span={} params=[", ind, h.name, h.public, span_str(h.span)));
            for (n, t) in &h.params { out.push_str(&format!("{}:{},", n, ty_str(t))); }
            out.push_str("]\n");
            for s in &h.body { dump_stmt(s, out, &format!("{}  ", ind)); }
            out.push_str(&format!("{})\n", ind));
        }
        WDecl::Filter(f) => {
            out.push_str(&format!("{}(filter name={} pub={} ret={} span={} params=[", ind, f.name, f.public, ty_str(&f.ret), span_str(f.span)));
            for (n, t) in &f.params { out.push_str(&format!("{}:{},", n, ty_str(t))); }
            out.push_str("]\n");
            for s in &f.body { dump_stmt(s, out, &format!("{}  ", ind)); }
            out.push_str(&format!("{})\n", ind));
        }
        WDecl::AdminPage(a) => {
            out.push_str(&format!("{}(admin_page slug={} pub={} title={} permission={} span={}\n", ind, a.slug, a.public, a.title.clone().unwrap_or_default(), permission_str(&a.permission), span_str(a.span)));
            out.push_str(&format!("{}  (menu label={} position={:?} icon={})\n", ind, a.menu_label.clone().unwrap_or_default(), a.menu_position, a.menu_icon.clone().unwrap_or_default()));
            if let Some(t) = &a.content {
                out.push_str(&format!("{}  ", ind));
                dump_template(t, out);
                out.push('\n');
            }
            out.push_str(&format!("{})\n", ind));
        }
        WDecl::Block(b) => {
            out.push_str(&format!("{}(block name={} pub={} title={} category={} permission={} span={}\n", ind, b.name, b.public, b.title.clone().unwrap_or_default(), b.category.clone().unwrap_or_default(), permission_str(&b.permission), span_str(b.span)));
            for a in &b.attributes {
                out.push_str(&format!("{}  (attribute name={} ty={} default={})\n", ind, a.name, ty_str(&a.ty), a.default.as_ref().map(lit_str).unwrap_or_else(|| "-".to_string())));
            }
            if let Some(r) = &b.render {
                out.push_str(&format!("{}  (render param={} span={}\n", ind, r.param, span_str(r.span)));
                for s in &r.body { dump_stmt(s, out, &format!("{}    ", ind)); }
                out.push_str(&format!("{}  )\n", ind));
            }
            out.push_str(&format!("{})\n", ind));
        }
        WDecl::Component(c) => {
            out.push_str(&format!("{}(component name={} span={} params=[", ind, c.name, span_str(c.span)));
            for p in &c.params {
                out.push_str(&format!("{}:{},", p.name, ty_str(&p.ty)));
            }
            out.push_str("]\n");
            for s in &c.body { dump_stmt(s, out, &format!("{}  ", ind)); }
            out.push_str(&format!("{})\n", ind));
        }
        WDecl::Binding(b) => {
            out.push_str(&format!("{}(binding name={} pub={} const={} ty={} span={} ", ind, b.name, b.public, b.is_const, ty_str(&b.ty), span_str(b.span)));
            dump_expr(&b.value, out);
            out.push_str(")\n");
        }
    }
}

fn permission_str(p: &Option<WPermission>) -> String {
    match p {
        None => "none".to_string(),
        Some(WPermission::Public) => "public".to_string(),
        Some(WPermission::Capability(c)) => format!("capability({})", c),
    }
}

fn csrf_str(c: &Option<WCsrf>) -> String {
    match c {
        None => "none".to_string(),
        Some(x) => format!("{}({})", x.kind, x.action.clone().unwrap_or_default()),
    }
}

fn constraint_str(c: &Constraint) -> String {
    let mut parts: Vec<String> = Vec::new();
    for a in &c.atoms {
        if a.args.is_empty() {
            parts.push(a.name.clone());
        } else {
            parts.push(format!("{}({})", a.name, a.args.len()));
        }
    }
    parts.join(" ")
}

fn dump_stmt(s: &WStmt, out: &mut String, ind: &str) {
    out.push_str(ind);
    match &s.kind {
        WStmtKind::Let { name, ty, value } => {
            out.push_str(&format!("(let name={} ty={} span={} ", name, ty_str(ty), span_str(s.span)));
            dump_expr(value, out);
            out.push_str(")\n");
        }
        WStmtKind::Const { name, ty, value } => {
            out.push_str(&format!("(const name={} ty={} span={} ", name, ty_str(ty), span_str(s.span)));
            dump_expr(value, out);
            out.push_str(")\n");
        }
        WStmtKind::Assign { place, value } => {
            out.push_str(&format!("(assign span={} place=(", span_str(s.span)));
            dump_place(place, out);
            out.push_str(") value=");
            dump_expr(value, out);
            out.push_str(")\n");
        }
        WStmtKind::Return(v) => {
            out.push_str(&format!("(return span={}", span_str(s.span)));
            if let Some(e) = v {
                out.push(' ');
                dump_expr(e, out);
            }
            out.push_str(")\n");
        }
        WStmtKind::If { cond, then, else_ifs, else_ } => {
            out.push_str(&format!("(if span={} cond=", span_str(s.span)));
            dump_expr(cond, out);
            out.push_str("\n");
            for x in then { dump_stmt(x, out, &format!("{}  ", ind)); }
            for (c, b) in else_ifs {
                out.push_str(&format!("{}(elseif cond=", ind));
                dump_expr(c, out);
                out.push_str("\n");
                for x in b { dump_stmt(x, out, &format!("{}  ", ind)); }
                out.push_str(&format!("{})\n", ind));
            }
            if let Some(b) = else_ {
                out.push_str(&format!("{}(else\n", ind));
                for x in b { dump_stmt(x, out, &format!("{}  ", ind)); }
                out.push_str(&format!("{})\n", ind));
            }
            out.push_str(&format!("{})\n", ind));
        }
        WStmtKind::While { cond, body } => {
            out.push_str(&format!("(while span={} cond=", span_str(s.span)));
            dump_expr(cond, out);
            out.push('\n');
            for x in body { dump_stmt(x, out, &format!("{}  ", ind)); }
            out.push_str(&format!("{})\n", ind));
        }
        WStmtKind::ForIn { var, iterable, body } => {
            out.push_str(&format!("(for-in var={} span={} iterable=", var, span_str(s.span)));
            dump_expr(iterable, out);
            out.push('\n');
            for x in body { dump_stmt(x, out, &format!("{}  ", ind)); }
            out.push_str(&format!("{})\n", ind));
        }
        WStmtKind::Break => out.push_str(&format!("(break span={})\n", span_str(s.span))),
        WStmtKind::Continue => out.push_str(&format!("(continue span={})\n", span_str(s.span))),
        WStmtKind::Transaction { body, result_context } => {
            out.push_str(&format!("(transaction span={} result_context={}\n", span_str(s.span), result_context));
            for x in body { dump_stmt(x, out, &format!("{}  ", ind)); }
            out.push_str(&format!("{})\n", ind));
        }
        WStmtKind::UnsafePhp { raw } => {
            out.push_str(&format!("(unsafe-php span={} raw_len={})\n", span_str(s.span), raw.len()));
        }
        WStmtKind::ExprStmt(e) => {
            out.push_str("(expr-stmt ");
            dump_expr(e, out);
            out.push_str(")\n");
        }
    }
}

fn dump_place(p: &WPlace, out: &mut String) {
    match p {
        WPlace::Local(n) => out.push_str(&format!("local {}", n)),
        WPlace::SelfField(n) => out.push_str(&format!("self.{}", n)),
        WPlace::Field { receiver, field } => {
            out.push_str("field ");
            dump_expr(receiver, out);
            out.push_str(&format!(" .{}", field));
        }
        WPlace::Index { base, index } => {
            out.push_str("index ");
            dump_expr(base, out);
            out.push(' ');
            dump_expr(index, out);
        }
    }
}

fn dump_expr(e: &WExpr, out: &mut String) {
    out.push_str(&format!("({} ty={} span={}", expr_tag(&e.kind), ty_str(&e.ty), span_str(e.span)));
    if let Some(s) = &e.scale {
        out.push_str(&format!(" scale={}", match s { ScaleFact::Known(n) => format!("known({})", n), ScaleFact::Carried => "carried".to_string() }));
    }
    match &e.kind {
        WExprKind::Lit(v) => out.push_str(&format!(" value={}", lit_str(v))),
        WExprKind::Ident(n) => out.push_str(&format!(" name={}", n)),
        WExprKind::Self_ => {}
        WExprKind::Unary { expr, .. } => { out.push(' '); dump_expr(expr, out); }
        WExprKind::Binary { op, lhs, rhs } => {
            out.push_str(&format!(" op={} ", binop_str(*op)));
            dump_expr(lhs, out);
            out.push(' ');
            dump_expr(rhs, out);
        }
        WExprKind::Coalesce { lhs, rhs } => { out.push(' '); dump_expr(lhs, out); out.push_str(" ?? "); dump_expr(rhs, out); }
        WExprKind::Call { callee, args } => {
            out.push_str(&format!(" callee={}", callee_str(callee)));
            for a in args { out.push(' '); dump_expr(a, out); }
        }
        WExprKind::MethodCall { receiver, method, args } => {
            out.push_str(&format!(" method={} receiver=", method));
            dump_expr(receiver, out);
            for a in args { out.push(' '); dump_expr(a, out); }
        }
        WExprKind::FieldGet { receiver, field } => {
            out.push_str(&format!(" field={} receiver=", field));
            dump_expr(receiver, out);
        }
        WExprKind::FieldRef { model, field } => out.push_str(&format!(" ref={}.{}", model, field)),
        WExprKind::Index { base, index } => { out.push(' '); dump_expr(base, out); out.push(' '); dump_expr(index, out); }
        WExprKind::ListLit(items) => { for it in items { out.push(' '); dump_expr(it, out); } }
        WExprKind::RecordLit(entries) => {
            for (k, v) in entries { out.push_str(&format!(" {}=", k)); dump_expr(v, out); }
        }
        WExprKind::Match { subject, arms } => {
            out.push_str(" subject=");
            dump_expr(subject, out);
            for (pat, val) in arms {
                out.push_str(&format!(" (arm pattern={} ", pattern_str(pat)));
                dump_expr(val, out);
                out.push(')');
            }
        }
        WExprKind::EarlyExit { value } => { out.push(' '); dump_expr(value, out); }
        WExprKind::RoundDecimal { arg, places } => {
            out.push_str(" round(");
            dump_expr(arg, out);
            out.push(',');
            dump_expr(places, out);
            out.push(')');
        }
        WExprKind::Convert { kind, arg, fallible } => {
            out.push_str(&format!(" kind={:?} fallible={} arg=", kind, fallible));
            dump_expr(arg, out);
        }
        WExprKind::Success { value } => {
            if let Some(v) = value { out.push(' '); dump_expr(v, out); }
        }
        WExprKind::Failure { code, message } => { out.push(' '); dump_expr(code, out); out.push(' '); dump_expr(message, out); }
        WExprKind::Validated => {}
        WExprKind::Input { arg } => { out.push(' '); dump_expr(arg, out); }
        WExprKind::Persistence(op) => dump_persistence(op, out),
        WExprKind::QueryPlan(plan) => dump_query_plan(plan, out),
        WExprKind::Template(t) => dump_template(t, out),
        WExprKind::Block(stmts) => {
            out.push('\n');
            for s in stmts { dump_stmt(s, out, "    "); }
        }
    }
    out.push(')');
}

fn expr_tag(k: &WExprKind) -> &'static str {
    match k {
        WExprKind::Lit(_) => "lit",
        WExprKind::Ident(_) => "ident",
        WExprKind::Self_ => "self",
        WExprKind::Unary { .. } => "not",
        WExprKind::Binary { .. } => "binop",
        WExprKind::Coalesce { .. } => "coalesce",
        WExprKind::Call { .. } => "call",
        WExprKind::MethodCall { .. } => "method-call",
        WExprKind::FieldGet { .. } => "field-get",
        WExprKind::FieldRef { .. } => "field-ref",
        WExprKind::Index { .. } => "index",
        WExprKind::ListLit(_) => "list",
        WExprKind::RecordLit(_) => "record",
        WExprKind::Match { .. } => "match",
        WExprKind::EarlyExit { .. } => "early-exit",
        WExprKind::RoundDecimal { .. } => "round",
        WExprKind::Convert { .. } => "convert",
        WExprKind::Success { .. } => "success",
        WExprKind::Failure { .. } => "failure",
        WExprKind::Validated => "validated",
        WExprKind::Input { .. } => "input",
        WExprKind::Persistence(_) => "persistence",
        WExprKind::QueryPlan(_) => "query-plan",
        WExprKind::Template(_) => "template",
        WExprKind::Block(_) => "block",
    }
}

fn callee_str(c: &Callee) -> String {
    match c {
        Callee::UserFn(n) => format!("fn:{}", n),
        Callee::Constructor(n) => format!("new:{}", n),
        Callee::Native { symbol, adapter } => format!("native:{}:{}", symbol, adapter.clone().unwrap_or_else(|| "unverified".to_string())),
    }
}

fn pattern_str(p: &WPattern) -> String {
    match p {
        WPattern::Literal(v) => format!("lit:{}", lit_str(v)),
        WPattern::Wildcard => "wildcard".to_string(),
        WPattern::Success(Some(n)) => format!("success({})", n),
        WPattern::Success(None) => "success(_)".to_string(),
        WPattern::Failure(Some(n)) => format!("failure({})", n),
        WPattern::Failure(None) => "failure(_)".to_string(),
    }
}

fn dump_persistence(op: &PersistenceOp, out: &mut String) {
    match op {
        PersistenceOp::Find { model, id } => { out.push_str(&format!(" op=find model={} id=", model)); dump_expr(id, out); }
        PersistenceOp::FindOrFail { model, id } => { out.push_str(&format!(" op=find_or_fail model={} id=", model)); dump_expr(id, out); }
        PersistenceOp::Create { model, record, fill } => {
            out.push_str(&format!(" op=create model={} record=", model));
            dump_expr(record, out);
            out.push_str(" fill=[");
            for f in fill {
                match f {
                    FillRule::Default { field, value } => out.push_str(&format!("default({}={}),", field, lit_str(value))),
                    FillRule::AutoNow { field } => out.push_str(&format!("auto-now({}),", field)),
                    FillRule::AutoUuid { field } => out.push_str(&format!("auto-uuid({}),", field)),
                    FillRule::FillNull { field } => out.push_str(&format!("null({}),", field)),
                }
            }
            out.push(']');
        }
        PersistenceOp::Save { receiver, fields } => {
            out.push_str(&format!(" op=save fields=[{}] receiver=", fields.join(",")));
            dump_expr(receiver, out);
        }
        PersistenceOp::Lock { model, id } => { out.push_str(&format!(" op=lock model={} id=", model)); dump_expr(id, out); }
        PersistenceOp::RefreshType { model, id } => { out.push_str(&format!(" op=refresh-type model={} id=", model)); dump_expr(id, out); }
        PersistenceOp::RefreshInstance { receiver } => { out.push_str(" op=refresh-instance receiver="); dump_expr(receiver, out); }
    }
}

fn dump_query_plan(plan: &WQueryPlan, out: &mut String) {
    out.push_str(&format!(" model={} row_ty={}", plan.model, ty_str(&plan.row_ty)));
    for p in &plan.predicates {
        out.push_str(" (pred ");
        dump_predicate(p, out);
        out.push(')');
    }
    if let Some(sel) = &plan.select {
        out.push_str(&format!(" select=[{}]", sel.join(",")));
    }
    for (f, d) in &plan.orders {
        out.push_str(&format!(" order({},{})", f, d));
    }
    if let Some((p, n)) = &plan.page {
        out.push_str(" page(");
        dump_expr(p, out);
        out.push(',');
        dump_expr(n, out);
        out.push(')');
    }
    if let Some(l) = &plan.limit {
        out.push_str(" limit(");
        dump_expr(l, out);
        out.push(')');
    }
}

fn dump_predicate(p: &WPredicate, out: &mut String) {
    match p {
        WPredicate::Compare { field, op, value } => {
            out.push_str(&format!("compare {} {} ", field, binop_str(*op)));
            dump_expr(value, out);
        }
        WPredicate::IsNull { field, negated } => out.push_str(&format!("isnull({},{})", field, negated)),
        WPredicate::And(xs) => {
            out.push_str("and(");
            for (i, x) in xs.iter().enumerate() { if i > 0 { out.push(' '); } dump_predicate(x, out); }
            out.push(')');
        }
        WPredicate::Or(xs) => {
            out.push_str("or(");
            for (i, x) in xs.iter().enumerate() { if i > 0 { out.push(' '); } dump_predicate(x, out); }
            out.push(')');
        }
        WPredicate::Expr(e) => dump_expr(e, out),
    }
}

fn dump_template(t: &WTemplate, out: &mut String) {
    out.push_str("(template");
    for item in &t.items {
        out.push(' ');
        dump_template_item(item, out);
    }
    out.push(')');
}

fn dump_template_item(item: &WTemplateItem, out: &mut String) {
    match item {
        WTemplateItem::Output { expr, context } => {
            out.push_str(&format!("(output ctx={:?} ", context));
            dump_expr(expr, out);
            out.push(')');
        }
        WTemplateItem::Element { tag, attrs, children } => {
            out.push_str(&format!("(element tag={}", tag));
            for (n, v, ctx) in attrs {
                out.push_str(&format!(" attr({}={:?} ", n, ctx));
                dump_expr(v, out);
                out.push(')');
            }
            for c in children {
                out.push(' ');
                dump_template_item(c, out);
            }
            out.push(')');
        }
        WTemplateItem::Table { source, row_var, body } => {
            out.push_str(&format!("(table row_var={} source=", row_var.clone().unwrap_or_default()));
            dump_expr(source, out);
            for c in body {
                out.push(' ');
                dump_template_item(c, out);
            }
            out.push(')');
        }
        WTemplateItem::Unsafe { raw } => out.push_str(&format!("(template-unsafe raw_len={})", raw.len())),
        WTemplateItem::Return { value } => {
            out.push_str("(template-return");
            if let Some(v) = value { out.push(' '); dump_expr(v, out); }
            out.push(')');
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capability {
    Transactions,
    Templates,
    Persistence,
    NativePhp,
}

pub trait CodegenTarget {
    fn name(&self) -> &str;
    fn supports(&self, cap: Capability) -> bool;
}

pub struct PhpTarget;

impl CodegenTarget for PhpTarget {
    fn name(&self) -> &str {
        "php"
    }
    fn supports(&self, _cap: Capability) -> bool {
        true
    }
}

pub fn validate_for_target<T: CodegenTarget>(target: &T, program: &WpirProgram) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    let need_native = !target.supports(Capability::NativePhp);
    let need_txn = !target.supports(Capability::Transactions);
    let need_tmpl = !target.supports(Capability::Templates);
    let need_pers = !target.supports(Capability::Persistence);
    let tname = target.name().to_string();
    for m in &program.modules {
        for d in &m.decls {
            validate_decl(d, need_native, need_txn, need_tmpl, need_pers, &tname, &mut errs);
        }
    }
    errs
}

fn cap_err(errs: &mut Vec<String>, tname: &str, what: &str, span: Span) {
    errs.push(format!("{}: {} requires capability at {}", tname, what, span_str(span)));
}

fn validate_decl(d: &WDecl, nn: bool, nt: bool, ntmpl: bool, npers: bool, tname: &str, errs: &mut Vec<String>) {
    match d {
        WDecl::Fn(f) => validate_stmts(&f.body, nn, nt, ntmpl, npers, tname, errs),
        WDecl::Class(c) => {
            for f in &c.fields {
                if let Some(e) = &f.default { validate_expr(e, nn, nt, ntmpl, npers, tname, errs); }
            }
            for m in &c.methods { validate_stmts(&m.body, nn, nt, ntmpl, npers, tname, errs); }
        }
        WDecl::Model(m) => {
            for mm in &m.methods { validate_stmts(&mm.body, nn, nt, ntmpl, npers, tname, errs); }
        }
        WDecl::PostType(p) => {
            for e in &p.supports { validate_expr(e, nn, nt, ntmpl, npers, tname, errs); }
        }
        WDecl::Taxonomy(_) => {}
        WDecl::Endpoint(e) => validate_stmts(&e.body, nn, nt, ntmpl, npers, tname, errs),
        WDecl::Hook(h) => validate_stmts(&h.body, nn, nt, ntmpl, npers, tname, errs),
        WDecl::Filter(f) => validate_stmts(&f.body, nn, nt, ntmpl, npers, tname, errs),
        WDecl::AdminPage(a) => {
            if ntmpl {
                if let Some(t) = &a.content {
                    cap_err(errs, tname, "template (admin content)", a.span);
                    let _ = t;
                }
            }
            if let Some(t) = &a.content { validate_template(t, nn, nt, ntmpl, npers, tname, errs); }
        }
        WDecl::Component(c) => {
            validate_stmts(&c.body, nn, nt, ntmpl, npers, tname, errs);
        }
        WDecl::Block(b) => {
            if let Some(r) = &b.render { validate_stmts(&r.body, nn, nt, ntmpl, npers, tname, errs); }
        }
        WDecl::Binding(b) => validate_expr(&b.value, nn, nt, ntmpl, npers, tname, errs),
    }
}

fn validate_stmts(stmts: &[WStmt], nn: bool, nt: bool, ntmpl: bool, npers: bool, tname: &str, errs: &mut Vec<String>) {
    for s in stmts {
        match &s.kind {
            WStmtKind::Let { value, .. } | WStmtKind::Const { value, .. } => validate_expr(value, nn, nt, ntmpl, npers, tname, errs),
            WStmtKind::Assign { place, value } => {
                validate_place(place, nn, nt, ntmpl, npers, tname, errs);
                validate_expr(value, nn, nt, ntmpl, npers, tname, errs);
            }
            WStmtKind::Return(v) => {
                if let Some(e) = v { validate_expr(e, nn, nt, ntmpl, npers, tname, errs); }
            }
            WStmtKind::If { cond, then, else_ifs, else_ } => {
                validate_expr(cond, nn, nt, ntmpl, npers, tname, errs);
                validate_stmts(then, nn, nt, ntmpl, npers, tname, errs);
                for (c, b) in else_ifs {
                    validate_expr(c, nn, nt, ntmpl, npers, tname, errs);
                    validate_stmts(b, nn, nt, ntmpl, npers, tname, errs);
                }
                if let Some(b) = else_ { validate_stmts(b, nn, nt, ntmpl, npers, tname, errs); }
            }
            WStmtKind::While { cond, body } => {
                validate_expr(cond, nn, nt, ntmpl, npers, tname, errs);
                validate_stmts(body, nn, nt, ntmpl, npers, tname, errs);
            }
            WStmtKind::ForIn { iterable, body, .. } => {
                validate_expr(iterable, nn, nt, ntmpl, npers, tname, errs);
                validate_stmts(body, nn, nt, ntmpl, npers, tname, errs);
            }
            WStmtKind::Transaction { body, .. } => {
                if nt {
                    cap_err(errs, tname, "transaction", s.span);
                }
                validate_stmts(body, nn, nt, ntmpl, npers, tname, errs);
            }
            WStmtKind::UnsafePhp { .. } => {
                if nn {
                    cap_err(errs, tname, "unsafe php", s.span);
                }
            }
            WStmtKind::ExprStmt(e) => validate_expr(e, nn, nt, ntmpl, npers, tname, errs),
            WStmtKind::Break | WStmtKind::Continue => {}
        }
    }
}

fn validate_place(p: &WPlace, nn: bool, nt: bool, ntmpl: bool, npers: bool, tname: &str, errs: &mut Vec<String>) {
    match p {
        WPlace::Local(_) | WPlace::SelfField(_) => {}
        WPlace::Field { receiver, .. } => validate_expr(receiver, nn, nt, ntmpl, npers, tname, errs),
        WPlace::Index { base, index } => {
            validate_expr(base, nn, nt, ntmpl, npers, tname, errs);
            validate_expr(index, nn, nt, ntmpl, npers, tname, errs);
        }
    }
}

fn validate_expr(e: &WExpr, nn: bool, nt: bool, ntmpl: bool, npers: bool, tname: &str, errs: &mut Vec<String>) {
    match &e.kind {
        WExprKind::Lit(_) | WExprKind::Ident(_) | WExprKind::Self_ | WExprKind::Validated | WExprKind::FieldRef { .. } => {}
        WExprKind::Unary { expr, .. } => validate_expr(expr, nn, nt, ntmpl, npers, tname, errs),
        WExprKind::Binary { lhs, rhs, .. } | WExprKind::Coalesce { lhs, rhs } => {
            validate_expr(lhs, nn, nt, ntmpl, npers, tname, errs);
            validate_expr(rhs, nn, nt, ntmpl, npers, tname, errs);
        }
        WExprKind::Call { callee, args } => {
            if nn {
                if let Callee::Native { .. } = callee {
                    cap_err(errs, tname, "native call", e.span);
                }
            }
            for a in args { validate_expr(a, nn, nt, ntmpl, npers, tname, errs); }
        }
        WExprKind::MethodCall { receiver, args, .. } => {
            validate_expr(receiver, nn, nt, ntmpl, npers, tname, errs);
            for a in args { validate_expr(a, nn, nt, ntmpl, npers, tname, errs); }
        }
        WExprKind::FieldGet { receiver, .. } => validate_expr(receiver, nn, nt, ntmpl, npers, tname, errs),
        WExprKind::Index { base, index } => {
            validate_expr(base, nn, nt, ntmpl, npers, tname, errs);
            validate_expr(index, nn, nt, ntmpl, npers, tname, errs);
        }
        WExprKind::ListLit(items) => {
            for it in items { validate_expr(it, nn, nt, ntmpl, npers, tname, errs); }
        }
        WExprKind::RecordLit(entries) => {
            for (_, v) in entries { validate_expr(v, nn, nt, ntmpl, npers, tname, errs); }
        }
        WExprKind::Match { subject, arms } => {
            validate_expr(subject, nn, nt, ntmpl, npers, tname, errs);
            for (_, v) in arms { validate_expr(v, nn, nt, ntmpl, npers, tname, errs); }
        }
        WExprKind::EarlyExit { value } => validate_expr(value, nn, nt, ntmpl, npers, tname, errs),
        WExprKind::RoundDecimal { arg, places } => {
            validate_expr(arg, nn, nt, ntmpl, npers, tname, errs);
            validate_expr(places, nn, nt, ntmpl, npers, tname, errs);
        }
        WExprKind::Convert { arg, .. } => validate_expr(arg, nn, nt, ntmpl, npers, tname, errs),
        WExprKind::Success { value } => {
            if let Some(v) = value { validate_expr(v, nn, nt, ntmpl, npers, tname, errs); }
        }
        WExprKind::Failure { code, message } => {
            validate_expr(code, nn, nt, ntmpl, npers, tname, errs);
            validate_expr(message, nn, nt, ntmpl, npers, tname, errs);
        }
        WExprKind::Input { arg } => validate_expr(arg, nn, nt, ntmpl, npers, tname, errs),
        WExprKind::Persistence(_) => {
            if npers {
                cap_err(errs, tname, "persistence operation", e.span);
            }
            if let WExprKind::Persistence(op) = &e.kind {
                validate_persistence(op, nn, nt, ntmpl, npers, tname, errs);
            }
        }
        WExprKind::QueryPlan(plan) => {
            if npers {
                cap_err(errs, tname, "query plan", e.span);
            }
            for p in &plan.predicates { validate_predicate(p, nn, nt, ntmpl, npers, tname, errs); }
            if let Some((a, b)) = &plan.page {
                validate_expr(a, nn, nt, ntmpl, npers, tname, errs);
                validate_expr(b, nn, nt, ntmpl, npers, tname, errs);
            }
            if let Some(l) = &plan.limit { validate_expr(l, nn, nt, ntmpl, npers, tname, errs); }
        }
        WExprKind::Template(t) => {
            if ntmpl {
                cap_err(errs, tname, "template", e.span);
            }
            validate_template(t, nn, nt, ntmpl, npers, tname, errs);
        }
        WExprKind::Block(stmts) => validate_stmts(stmts, nn, nt, ntmpl, npers, tname, errs),
    }
}

fn validate_persistence(op: &PersistenceOp, nn: bool, nt: bool, ntmpl: bool, npers: bool, tname: &str, errs: &mut Vec<String>) {
    match op {
        PersistenceOp::Find { id, .. } | PersistenceOp::FindOrFail { id, .. } | PersistenceOp::Lock { id, .. } | PersistenceOp::RefreshType { id, .. } => {
            validate_expr(id, nn, nt, ntmpl, npers, tname, errs);
        }
        PersistenceOp::Create { record, .. } => validate_expr(record, nn, nt, ntmpl, npers, tname, errs),
        PersistenceOp::Save { receiver, .. } | PersistenceOp::RefreshInstance { receiver } => {
            validate_expr(receiver, nn, nt, ntmpl, npers, tname, errs);
        }
    }
}

fn validate_predicate(p: &WPredicate, nn: bool, nt: bool, ntmpl: bool, npers: bool, tname: &str, errs: &mut Vec<String>) {
    match p {
        WPredicate::Compare { value, .. } => validate_expr(value, nn, nt, ntmpl, npers, tname, errs),
        WPredicate::IsNull { .. } => {}
        WPredicate::And(xs) | WPredicate::Or(xs) => {
            for x in xs { validate_predicate(x, nn, nt, ntmpl, npers, tname, errs); }
        }
        WPredicate::Expr(e) => validate_expr(e, nn, nt, ntmpl, npers, tname, errs),
    }
}

fn validate_template(t: &WTemplate, nn: bool, nt: bool, ntmpl: bool, npers: bool, tname: &str, errs: &mut Vec<String>) {
    for item in &t.items {
        match item {
            WTemplateItem::Output { expr, .. } => validate_expr(expr, nn, nt, ntmpl, npers, tname, errs),
            WTemplateItem::Element { attrs, children, .. } => {
                for (_, v, _) in attrs { validate_expr(v, nn, nt, ntmpl, npers, tname, errs); }
                let inner = WTemplate { items: children.clone() };
                validate_template(&inner, nn, nt, ntmpl, npers, tname, errs);
            }
            WTemplateItem::Table { source, body, .. } => {
                validate_expr(source, nn, nt, ntmpl, npers, tname, errs);
                let inner = WTemplate { items: body.clone() };
                validate_template(&inner, nn, nt, ntmpl, npers, tname, errs);
            }
            WTemplateItem::Unsafe { .. } => {
                if nn {
                    errs.push(format!("{}: unsafe php in template requires native-php capability", tname));
                }
            }
            WTemplateItem::Return { value } => {
                if let Some(v) = value { validate_expr(v, nn, nt, ntmpl, npers, tname, errs); }
            }
        }
    }
}
