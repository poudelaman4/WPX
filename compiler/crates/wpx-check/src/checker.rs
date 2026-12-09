use std::collections::{HashMap, HashSet};

use wpx_ast::*;
use wpx_diagnostics::{Diagnostic, Phase, Severity};
use wpx_resolve::resolve::decls_of;
use wpx_resolve::{resolve_project, PackageInput, ResolvedProject};

#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    Int,
    Bool,
    Str,
    Email,
    DateTime,
    Decimal { scale: Option<u32> },
    Void,
    Null,
    Unknown,
    Nullable(Box<Ty>),
    List(Box<Ty>),
    Map(Box<Ty>, Box<Ty>),
    Result(Box<Ty>),
    Query { row: Box<Ty>, model: String },
    Record(Vec<(String, Ty)>),
    Instance(String),
    FieldRef { model: String, field: String, ty: Box<Ty> },
    Predicate(Box<Ty>),
    Direction,
}

impl Ty {
    pub fn is_unknown(&self) -> bool {
        matches!(self, Ty::Unknown)
    }
    pub fn strip_nullable(&self) -> (Ty, bool) {
        match self {
            Ty::Nullable(inner) => ((**inner).clone(), true),
            other => (other.clone(), false),
        }
    }
    pub fn is_nullable(&self) -> bool {
        matches!(self, Ty::Nullable(_))
    }
}

pub fn ty_eq_mod_decimal(a: &Ty, b: &Ty) -> bool {
    match (a, b) {
        (Ty::Decimal { .. }, Ty::Decimal { .. }) => true,
        (Ty::List(x), Ty::List(y)) => ty_eq_mod_decimal(x, y),
        (Ty::Map(x1, y1), Ty::Map(x2, y2)) => ty_eq_mod_decimal(x1, x2) && ty_eq_mod_decimal(y1, y2),
        (Ty::Result(x), Ty::Result(y)) => ty_eq_mod_decimal(x, y),
        (Ty::Query { row: x, .. }, Ty::Query { row: y, .. }) => ty_eq_mod_decimal(x, y),
        (Ty::Nullable(x), Ty::Nullable(y)) => ty_eq_mod_decimal(x, y),
        (Ty::Record(x), Ty::Record(y)) => {
            x.len() == y.len()
                && x.iter().all(|(k, t)| y.iter().find(|(k2, _)| k2 == k).map(|(_, t2)| ty_eq_mod_decimal(t, t2)).unwrap_or(false))
        }
        (Ty::FieldRef { model: m1, field: f1, .. }, Ty::FieldRef { model: m2, field: f2, .. }) => m1 == m2 && f1 == f2,
        _ => a == b,
    }
}

pub fn is_assignable(a: &Ty, b: &Ty) -> bool {
    if a.is_unknown() || b.is_unknown() {
        return true;
    }
    if ty_eq_mod_decimal(a, b) && !matches!(a, Ty::Decimal { .. }) {
        return true;
    }
    match (a, b) {
        (Ty::Int, Ty::Decimal { .. }) => true,
        (Ty::Decimal { .. }, Ty::Decimal { .. }) => true,
        (Ty::Email, Ty::Str) => true,
        (_, Ty::Nullable(tb)) => match a {
            Ty::Null => true,
            Ty::Nullable(ta) => is_assignable(ta, tb),
            _ => is_assignable(a, tb),
        },
        (Ty::Nullable(_), _) => false,
        (Ty::Record(fa), Ty::Record(fb)) => {
            fa.len() == fb.len()
                && fa.iter().all(|(k, t)| fb.iter().find(|(k2, _)| k2 == k).map(|(_, t2)| is_assignable(t, t2)).unwrap_or(false))
        }
        (Ty::List(x), Ty::List(y)) => ty_eq_mod_decimal(x, y),
        (Ty::Map(x1, y1), Ty::Map(x2, y2)) => ty_eq_mod_decimal(x1, x2) && ty_eq_mod_decimal(y1, y2),
        (Ty::Result(x), Ty::Result(y)) => ty_eq_mod_decimal(x, y),
        (Ty::Query { row: x, .. }, Ty::Query { row: y, .. }) => ty_eq_mod_decimal(x, y),
        _ => false,
    }
}

fn assignable_or_query(a: &Ty, b: &Ty) -> bool {
    if is_assignable(a, b) {
        return true;
    }
    match (a, b) {
        (Ty::Query { row, .. }, Ty::List(elem)) => assignable_or_query(row, elem),
        _ => false,
    }
}

fn unify(a: &Ty, b: &Ty) -> Option<Ty> {
    if a.is_unknown() {
        return Some(b.clone());
    }
    if b.is_unknown() {
        return Some(a.clone());
    }
    if ty_eq_mod_decimal(a, b) {
        return Some(a.clone());
    }
    match (a, b) {
        (Ty::Null, Ty::Nullable(_)) => Some(b.clone()),
        (Ty::Nullable(_), Ty::Null) => Some(a.clone()),
        (Ty::Null, other) => {
            if matches!(other, Ty::Void) { None } else { Some(Ty::Nullable(Box::new(other.clone()))) }
        }
        (other, Ty::Null) => {
            if matches!(other, Ty::Void) { None } else { Some(Ty::Nullable(Box::new(other.clone()))) }
        }
        (Ty::Nullable(x), Ty::Nullable(y)) => unify(x, y).map(|t| Ty::Nullable(Box::new(t))),
        (Ty::Nullable(x), y) => unify(x, y).map(|t| Ty::Nullable(Box::new(t))),
        (x, Ty::Nullable(y)) => unify(x, y).map(|t| Ty::Nullable(Box::new(t))),
        (Ty::Int, Ty::Decimal { scale }) => Some(Ty::Decimal { scale: *scale }),
        (Ty::Decimal { scale }, Ty::Int) => Some(Ty::Decimal { scale: *scale }),
        (Ty::Email, Ty::Str) | (Ty::Str, Ty::Email) => Some(Ty::Str),
        (Ty::Record(fa), Ty::Record(fb)) => {
            if fa.len() != fb.len() {
                return None;
            }
            let mut out: Vec<(String, Ty)> = Vec::new();
            for (k, t) in fa {
                let t2 = fb.iter().find(|(k2, _)| k2 == k)?.1.clone();
                out.push((k.clone(), unify(t, &t2)?));
            }
            Some(Ty::Record(out))
        }
        (Ty::List(x), Ty::List(y)) => unify(x, y).map(|t| Ty::List(Box::new(t))),
        _ => None,
    }
}

fn equality_defined(a: &Ty, b: &Ty) -> bool {
    if a.is_unknown() || b.is_unknown() {
        return true;
    }
    let (a2, a_null) = a.strip_nullable();
    let (b2, b_null) = b.strip_nullable();
    let a_was_null = matches!(a, Ty::Null);
    let b_was_null = matches!(b, Ty::Null);
    if a_was_null || b_was_null {
        if a_was_null && b_was_null { return true; }
        if a_was_null { return b_null; }
        return a_null;
    }
    let (x, y) = (&a2, &b2);
    match (x, y) {
        (Ty::Int, Ty::Int) | (Ty::Str, Ty::Str) | (Ty::Bool, Ty::Bool)
        | (Ty::Email, Ty::Email) | (Ty::Email, Ty::Str) | (Ty::Str, Ty::Email)
        | (Ty::DateTime, Ty::DateTime) => true,
        (Ty::Decimal { .. }, Ty::Decimal { .. }) | (Ty::Decimal { .. }, Ty::Int) | (Ty::Int, Ty::Decimal { .. }) => true,
        (Ty::List(p), Ty::List(q)) => ty_eq_mod_decimal(p, q),
        (Ty::Map(p1, q1), Ty::Map(p2, q2)) => ty_eq_mod_decimal(p1, p2) && ty_eq_mod_decimal(q1, q2),
        (Ty::Record(fa), Ty::Record(fb)) => {
            fa.len() == fb.len()
                && fa.iter().all(|(k, t)| fb.iter().find(|(k2, _)| k2 == k).map(|(_, t2)| equality_defined(t, t2)).unwrap_or(false))
        }
        (Ty::Instance(p), Ty::Instance(q)) => p == q,
        _ => false,
    }
}

fn ordering_defined(a: &Ty, b: &Ty) -> bool {
    if a.is_unknown() || b.is_unknown() {
        return true;
    }
    match (a, b) {
        (Ty::Int, Ty::Int) => true,
        (Ty::Decimal { .. }, Ty::Decimal { .. }) | (Ty::Decimal { .. }, Ty::Int) | (Ty::Int, Ty::Decimal { .. }) => true,
        (Ty::DateTime, Ty::DateTime) => true,
        _ => false,
    }
}

fn decimal_scale_of(t: &Ty) -> Option<Option<u32>> {
    match t {
        Ty::Decimal { scale } => Some(*scale),
        Ty::Int => Some(Some(0)),
        _ => None,
    }
}

fn combine_scale(a: &Ty, b: &Ty, op: BinOp) -> Option<u32> {
    let sa = decimal_scale_of(a)?;
    let sb = decimal_scale_of(b)?;
    match (sa, sb) {
        (Some(x), Some(y)) => Some(match op {
            BinOp::Mul => x + y,
            _ => x.max(y),
        }),
        _ => None,
    }
}

fn literal_ty(l: &Literal) -> Ty {
    match l {
        Literal::Int(_) => Ty::Int,
        Literal::Str(_) => Ty::Str,
        Literal::Bool(_) => Ty::Bool,
        Literal::Null => Ty::Null,
    }
}

fn parse_int_literal(s: &str) -> bool {
    let t = s.strip_prefix('+').or_else(|| s.strip_prefix('-')).unwrap_or(s);
    !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
}

fn parse_decimal_literal(s: &str) -> Option<u32> {
    let t = s.strip_prefix('+').or_else(|| s.strip_prefix('-')).unwrap_or(s);
    let mut parts = t.splitn(2, '.');
    let int_part = parts.next()?;
    if int_part.is_empty() || !int_part.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    match parts.next() {
        None => Some(0),
        Some(frac) => {
            if frac.is_empty() || !frac.chars().all(|c| c.is_ascii_digit()) {
                None
            } else {
                Some(frac.len() as u32)
            }
        }
    }
}

fn decimal_literal_is_zero(s: &str) -> bool {
    let t = s.trim_start_matches(['+', '-']);
    !t.is_empty() && t.chars().filter(|c| *c != '.').all(|c| c == '0') && t.chars().all(|c| c.is_ascii_digit() || c == '.')
}

fn parse_datetime_literal(s: &str) -> bool {
    let t = s.trim();
    if t.len() < 10 {
        return false;
    }
    let b: Vec<char> = t.chars().collect();
    let digits = |i: usize, n: usize| b.len() >= i + n && b[i..i + n].iter().all(|c| c.is_ascii_digit());
    if !(digits(0, 4) && b.get(4) == Some(&'-') && digits(5, 2) && b.get(7) == Some(&'-') && digits(8, 2)) {
        return false;
    }
    if b.len() == 10 {
        return true;
    }
    if !(b.get(10) == Some(&'T') || b.get(10) == Some(&' ')) {
        return false;
    }
    let rest: String = b[11..].iter().collect();
    let rest_trim = rest.trim_end_matches('Z');
    let has_offset = rest_trim.contains('+') || rest_trim.rfind('-').map(|i| i > 0).unwrap_or(false);
    let time_part = if has_offset {
        let cut = rest_trim.rfind(|c| c == '+' || c == '-').unwrap();
        &rest_trim[..cut]
    } else {
        rest_trim
    };
    let tp: Vec<&str> = time_part.split(':').collect();
    if tp.len() < 2 || tp.len() > 3 {
        return false;
    }
    tp.iter().all(|p| !p.is_empty() && p.len() == 2 && p.chars().all(|c| c.is_ascii_digit()))
}

fn parse_email_literal(s: &str) -> bool {
    let t = s.trim();
    if t.chars().any(|c| c.is_whitespace()) {
        return false;
    }
    let parts: Vec<&str> = t.split('@').collect();
    if parts.len() != 2 {
        return false;
    }
    let (local, domain) = (parts[0], parts[1]);
    !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.') && domain.len() >= 3
}

#[derive(Clone, Debug)]
struct ParamSig {
    ty: Ty,
    has_default: bool,
    span: Span,
}

#[derive(Clone, Debug)]
struct FnSig {
    params: Vec<ParamSig>,
    ret: Ty,
}

#[derive(Clone, Debug)]
struct FieldInfo {
    name: String,
    ty: Ty,
    has_default: bool,
    is_const: bool,
}

#[derive(Clone, Debug)]
struct ClassInfo {
    fields: Vec<FieldInfo>,
    methods: HashMap<String, FnSig>,
}

#[derive(Clone, Debug)]
struct MFieldInfo {
    name: String,
    ty: Ty,
    primary: bool,
    has_auto: bool,
    has_default: bool,
}

#[derive(Clone, Debug)]
struct ModelInfo {
    storage: Option<StorageKind>,
    fields: Vec<MFieldInfo>,
    methods: HashMap<String, FnSig>,
}

#[derive(Default, Clone)]
struct Tables {
    fns: HashMap<String, FnSig>,
    classes: HashMap<String, ClassInfo>,
    models: HashMap<String, ModelInfo>,
    bindings: HashMap<String, Ty>,
}

#[derive(Clone, Copy, PartialEq)]
enum VoidPos {
    Return,
    ResultArg,
    Other,
}

#[derive(Clone, Copy, PartialEq)]
enum FnCtx {
    Function,
    Method,
    Endpoint,
    Hook,
    Filter,
    Render,
    None,
}

#[derive(Clone)]
struct Binding {
    ty: Ty,
    mutable: bool,
    narrowed: bool,
}

pub fn check_project(app_package_id: &str, packages: &[PackageInput]) -> Result<ResolvedProject, Vec<Diagnostic>> {
    let mut resolved = match resolve_project(app_package_id, packages) {
        Ok(r) => r,
        Err(ds) => return Err(ds),
    };
    let mut diags = check_resolved(&resolved);
    let has_error = diags.iter().any(|d| d.severity == Severity::Error);
    if has_error {
        resolved.diagnostics.append(&mut diags);
        return Err(resolved.diagnostics);
    }
    resolved.diagnostics.append(&mut diags);
    Ok(resolved)
}

pub fn check_resolved(project: &ResolvedProject) -> Vec<Diagnostic> {
    check_resolved_with_types(project).0
}

pub fn check_resolved_with_types(project: &ResolvedProject) -> (Vec<Diagnostic>, HashMap<Span, Ty>) {
    let mut c = Checker::new(project);
    c.build_tables(project);
    for f in &project.files {
        c.check_file_unit(&f.unit);
    }
    let types = c.expr_types.clone();
    (c.diags, types)
}

pub fn check_project_typed(app_package_id: &str, packages: &[PackageInput]) -> Result<(ResolvedProject, HashMap<Span, Ty>), Vec<Diagnostic>> {
    let mut resolved = match resolve_project(app_package_id, packages) {
        Ok(r) => r,
        Err(ds) => return Err(ds),
    };
    let (mut diags, types) = check_resolved_with_types(&resolved);
    let has_error = diags.iter().any(|d| d.severity == Severity::Error);
    resolved.diagnostics.append(&mut diags);
    if has_error {
        Err(resolved.diagnostics)
    } else {
        Ok((resolved, types))
    }
}

struct Checker {
    tables: Tables,
    visible_types: HashSet<String>,
    diags: Vec<Diagnostic>,
    expr_types: HashMap<Span, Ty>,
    scopes: Vec<HashMap<String, Binding>>,
    ctx: FnCtx,
    cur_return: Ty,
    cur_self: Option<String>,
    in_template: bool,
    validated_record: Option<Vec<(String, Ty)>>,
    in_endpoint_return: bool,
    stmt_match_pos: bool,
}

impl Checker {
    fn new(project: &ResolvedProject) -> Self {
        let mut visible_types: HashSet<String> = HashSet::new();
        for f in &project.files {
            for d in decls_of(&f.unit) {
                match &d {
                    TopDecl::Class(c) => {
                        visible_types.insert(c.name.name.clone());
                    }
                    TopDecl::Model(m) => {
                        visible_types.insert(m.name.name.clone());
                    }
                    _ => {}
                }
            }
        }
        Checker {
            tables: Tables::default(),
            visible_types,
            diags: Vec::new(),
            expr_types: HashMap::new(),
            scopes: vec![HashMap::new()],
            ctx: FnCtx::None,
            cur_return: Ty::Void,
            cur_self: None,
            in_template: false,
            validated_record: None,
            in_endpoint_return: false,
            stmt_match_pos: false,
        }
    }

    fn err(&mut self, code: &str, msg: String, span: Span, hint: Option<&str>) {
        self.diags.push(Diagnostic { severity: Severity::Error, code: code.to_string(), message: msg, spans: vec![span], hint: hint.map(|h| h.to_string()), phase: Phase::Check });
    }

    fn warn(&mut self, code: &str, msg: String, span: Span, hint: Option<&str>) {
        self.diags.push(Diagnostic { severity: Severity::Warning, code: code.to_string(), message: msg, spans: vec![span], hint: hint.map(|h| h.to_string()), phase: Phase::Check });
    }

    fn convert_type(&mut self, t: &Type, pos: VoidPos) -> Ty {
        let base = self.convert_base(&t.base, pos, t.span);
        if t.nullable_count > 0 && !matches!(base, Ty::Null | Ty::Unknown) {
            Ty::Nullable(Box::new(base))
        } else {
            base
        }
    }

    fn convert_base(&mut self, b: &TypeBase, pos: VoidPos, span: Span) -> Ty {
        match b {
            TypeBase::Decimal { precision, scale } => {
                if *precision < 1 || *scale > *precision {
                    self.err("E-WPX259", "invalid decimal(p, s)".to_string(), span, None);
                }
                Ty::Decimal { scale: Some(*scale) }
            }
            TypeBase::Named { name, args } => match name.as_str() {
                "float" | "any" | "Predicate" => {
                    self.err("E-WPX259", format!("invalid type `{}`", name), span, None);
                    Ty::Unknown
                }
                "int" | "string" | "bool" | "email" | "datetime" => {
                    if !args.is_empty() {
                        self.err("E-WPX259", format!("type `{}` takes no type arguments", name), span, None);
                    }
                    match name.as_str() {
                        "int" => Ty::Int,
                        "string" => Ty::Str,
                        "bool" => Ty::Bool,
                        "email" => Ty::Email,
                        _ => Ty::DateTime,
                    }
                }
                "void" => {
                    if !args.is_empty() {
                        self.err("E-WPX259", "void takes no type arguments".to_string(), span, None);
                    }
                    match pos {
                        VoidPos::Return | VoidPos::ResultArg => Ty::Void,
                        VoidPos::Other => {
                            self.err("E-WPX259", "void in invalid position".to_string(), span, None);
                            Ty::Void
                        }
                    }
                }
                "decimal" => {
                    if !args.is_empty() {
                        self.err("E-WPX259", "decimal type form mismatch".to_string(), span, None);
                        Ty::Unknown
                    } else {
                        Ty::Decimal { scale: None }
                    }
                }
                "list" => {
                    if args.len() != 1 {
                        self.err("E-WPX259", "list<T> needs exactly one type argument".to_string(), span, None);
                        Ty::Unknown
                    } else {
                        Ty::List(Box::new(self.convert_type(&args[0], VoidPos::Other)))
                    }
                }
                "map" => {
                    if args.len() != 2 {
                        self.err("E-WPX259", "map<K, V> needs exactly two type arguments".to_string(), span, None);
                        Ty::Unknown
                    } else {
                        Ty::Map(Box::new(self.convert_type(&args[0], VoidPos::Other)), Box::new(self.convert_type(&args[1], VoidPos::Other)))
                    }
                }
                "Result" => {
                    if args.len() != 1 {
                        self.err("E-WPX259", "Result<T> needs exactly one type argument".to_string(), span, None);
                        Ty::Unknown
                    } else {
                        Ty::Result(Box::new(self.convert_type(&args[0], VoidPos::ResultArg)))
                    }
                }
                "Query" => {
                    if args.len() != 1 {
                        self.err("E-WPX259", "Query<T> needs exactly one type argument".to_string(), span, None);
                        Ty::Unknown
                    } else {
                        let row = self.convert_type(&args[0], VoidPos::Other);
                        let model = match &row {
                            Ty::Instance(n) => n.clone(),
                            _ => String::new(),
                        };
                        Ty::Query { row: Box::new(row), model }
                    }
                }
                other => {
                    if !args.is_empty() {
                        self.err("E-WPX259", format!("type `{}` takes no type arguments", other), span, None);
                        Ty::Unknown
                    } else if self.visible_types.contains(other) {
                        Ty::Instance(other.to_string())
                    } else {
                        self.err("E-WPX259", format!("unknown type `{}`", other), span, None);
                        Ty::Unknown
                    }
                }
            },
        }
    }

    fn convert_fn_sig(&mut self, params: &[Param], ret: &Option<Type>) -> FnSig {
        let mut sig_params: Vec<ParamSig> = Vec::new();
        let mut seen_default = false;
        for p in params {
            let ty = self.convert_type(&p.ty, VoidPos::Other);
            let has_default = p.default.is_some();
            if has_default {
                seen_default = true;
            } else if seen_default {
                self.err("E-WPX260", "required parameter after optional".to_string(), p.span, None);
            }
            if let Some(lit) = &p.default {
                let lt = literal_ty(lit);
                if !is_assignable(&lt, &ty) {
                    self.err("E-WPX230", "parameter default type mismatch".to_string(), p.span, None);
                }
            }
            sig_params.push(ParamSig { ty, has_default, span: p.span });
        }
        let ret_ty = match ret {
            Some(t) => self.convert_type(t, VoidPos::Return),
            None => Ty::Void,
        };
        FnSig { params: sig_params, ret: ret_ty }
    }

    fn build_tables(&mut self, project: &ResolvedProject) {
        for f in &project.files {
            for d in decls_of(&f.unit) {
                match &d {
                    TopDecl::Fn(fd) => {
                        let sig = self.convert_fn_sig(&fd.params, &fd.return_type);
                        self.tables.fns.insert(fd.name.name.clone(), sig);
                    }
                    TopDecl::Class(c) => {
                        let mut fields: Vec<FieldInfo> = Vec::new();
                        let mut seen_default = false;
                        let mut methods: HashMap<String, FnSig> = HashMap::new();
                        for m in &c.members {
                            match m {
                                ClassMember::Field { is_const, name, ty, default, span } => {
                                    let fty = self.convert_type(ty, VoidPos::Other);
                                    let has_default = default.is_some();
                                    if has_default {
                                        seen_default = true;
                                    } else if seen_default {
                                        self.err("E-WPX260", "required field after optional".to_string(), *span, None);
                                    }
                                    fields.push(FieldInfo { name: name.name.clone(), ty: fty, has_default, is_const: *is_const });
                                }
                                ClassMember::Fn(fd) => {
                                    let sig = self.convert_fn_sig(&fd.params, &fd.return_type);
                                    methods.insert(fd.name.name.clone(), sig);
                                }
                            }
                        }
                        self.tables.classes.insert(c.name.name.clone(), ClassInfo { fields, methods });
                    }
                    TopDecl::Model(m) => {
                        let mut storage: Option<StorageKind> = None;
                        let mut fields: Vec<MFieldInfo> = Vec::new();
                        let mut methods: HashMap<String, FnSig> = HashMap::new();
                        for mm in &m.members {
                            match mm {
                                ModelMember::Storage { kind, .. } => {
                                    if storage.is_none() {
                                        storage = Some(*kind);
                                    }
                                }
                                ModelMember::Field(f) => {
                                    let fty = self.convert_type(&f.ty, VoidPos::Other);
                                    fields.push(MFieldInfo { name: f.name.name.clone(), ty: fty, primary: f.options.primary, has_auto: f.options.auto.is_some(), has_default: f.options.default.is_some() });
                                }
                                ModelMember::Fn(fd) => {
                                    let sig = self.convert_fn_sig(&fd.params, &fd.return_type);
                                    methods.insert(fd.name.name.clone(), sig);
                                }
                                _ => {}
                            }
                        }
                        self.tables.models.insert(m.name.name.clone(), ModelInfo { storage, fields, methods });
                    }
                    TopDecl::ModuleBinding(b) => {
                        if b.name.name == "_" {
                            continue;
                        }
                        let ty = match &b.ty {
                            Some(t) => self.convert_type(t, VoidPos::Other),
                            None => infer_const_ty(&b.value),
                        };
                        self.tables.bindings.insert(b.name.name.clone(), ty);
                    }
                    _ => {}
                }
            }
        }
    }
}

fn infer_const_ty(e: &Expr) -> Ty {
    match e {
        Expr::Lit { value, .. } => literal_ty(value),
        Expr::Call { target, args, .. } => {
            if let Expr::Ident(i) = &**target {
                match i.name.as_str() {
                    "decimal" => {
                        if let Some(Expr::Lit { value: Literal::Str(s), .. }) = args.first() {
                            if let Some(scale) = parse_decimal_literal(s) {
                                return Ty::Decimal { scale: Some(scale) };
                            }
                        }
                        Ty::Decimal { scale: None }
                    }
                    "int" => Ty::Int,
                    "string" => Ty::Str,
                    "datetime" => Ty::DateTime,
                    "email" => Ty::Email,
                    _ => Ty::Unknown,
                }
            } else {
                Ty::Unknown
            }
        }
        Expr::Unary { expr, .. } => infer_const_ty(expr),
        _ => Ty::Unknown,
    }
}

impl Checker {
    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }
    fn pop_scope(&mut self) {
        self.scopes.pop();
    }
    fn declare(&mut self, name: &str, ty: Ty, mutable: bool) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), Binding { ty, mutable, narrowed: false });
        }
    }
    fn lookup_binding(&self, name: &str) -> Option<Binding> {
        for scope in self.scopes.iter().rev() {
            if let Some(b) = scope.get(name) {
                return Some(b.clone());
            }
        }
        self.tables.bindings.get(name).map(|ty| Binding { ty: ty.clone(), mutable: false, narrowed: false })
    }
    fn lookup_ty(&self, name: &str) -> Option<Ty> {
        self.lookup_binding(name).map(|b| {
            if b.narrowed {
                match &b.ty {
                    Ty::Nullable(inner) => (**inner).clone(),
                    other => other.clone(),
                }
            } else {
                b.ty.clone()
            }
        })
    }
    fn is_local(&self, name: &str) -> bool {
        self.scopes.iter().rev().any(|s| s.contains_key(name))
    }
    fn snapshot_narrow(&self) -> Vec<(usize, String, bool)> {
        let mut out: Vec<(usize, String, bool)> = Vec::new();
        for (i, scope) in self.scopes.iter().enumerate() {
            for (name, b) in scope {
                out.push((i, name.clone(), b.narrowed));
            }
        }
        out
    }
    fn restore_narrow(&mut self, snap: &[(usize, String, bool)]) {
        for (i, name, narrowed) in snap {
            if let Some(scope) = self.scopes.get_mut(*i) {
                if let Some(b) = scope.get_mut(name) {
                    b.narrowed = *narrowed;
                }
            }
        }
    }
    fn narrow_var(&mut self, name: &str) {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(b) = scope.get_mut(name) {
                if b.ty.is_nullable() {
                    b.narrowed = true;
                }
                return;
            }
        }
    }
    fn invalidate_after_assign(&mut self, name: &str, value_ty: &Ty) {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(b) = scope.get_mut(name) {
                if b.ty.is_nullable() {
                    b.narrowed = !value_ty.is_nullable() && !matches!(value_ty, Ty::Null | Ty::Unknown);
                }
                return;
            }
        }
    }
    fn check_expected(&mut self, actual: &Ty, expected: &Ty, span: Span) {
        if assignable_or_query(actual, expected) {
            return;
        }
        if let Ty::Nullable(inner) = actual {
            if assignable_or_query(inner, expected) {
                self.err("E-WPX231", "nullable value used where non-null is required".to_string(), span, Some("narrow it or use ??"));
                return;
            }
        }
        if actual.is_unknown() || expected.is_unknown() {
            return;
        }
        self.err("E-WPX230", "type mismatch".to_string(), span, None);
    }
    fn ensure_value(&mut self, ty: &Ty, span: Span) {
        match ty {
            Ty::FieldRef { .. } | Ty::Predicate(_) | Ty::Direction => {
                self.err("E-WPX230", "internal type used outside its context".to_string(), span, None);
            }
            _ => {}
        }
    }
    fn check_arg(&mut self, arg: &Expr, expected: &Ty) -> Ty {
        let t = self.check_expr(arg, Some(expected));
        self.check_expected(&t, expected, arg.span());
        t
    }

    fn check_file_unit(&mut self, unit: &CompilationUnit) {
        self.scopes = vec![HashMap::new()];
        self.ctx = FnCtx::None;
        self.cur_return = Ty::Void;
        self.cur_self = None;
        self.in_template = false;
        self.validated_record = None;
        for d in decls_of(unit) {
            self.walk_top_decl(&d);
        }
    }

    fn walk_top_decl(&mut self, d: &TopDecl) {
        match d {
            TopDecl::ModuleBinding(b) => {
                if let Some(aty) = &b.ty {
                    let declared = self.tables.bindings.get(&b.name.name).cloned().unwrap_or(Ty::Unknown);
                    let _ = aty;
                    let t = self.check_expr(&b.value, Some(&declared));
                    self.check_expected(&t, &declared, b.value.span());
                }
            }
            TopDecl::Fn(f) => {
                let sig = self.tables.fns.get(&f.name.name).cloned();
                let (ptys, ret) = match &sig {
                    Some(s) => (f.params.iter().zip(s.params.iter()).map(|(p, ps)| (p.name.name.clone(), ps.ty.clone())).collect::<Vec<_>>(), s.ret.clone()),
                    None => {
                        let ptys: Vec<(String, Ty)> = f.params.iter().map(|p| (p.name.name.clone(), self.convert_type(&p.ty, VoidPos::Other))).collect();
                        let ret = match &f.return_type { Some(t) => self.convert_type(t, VoidPos::Return), None => Ty::Void };
                        (ptys, ret)
                    }
                };
                self.walk_params_body(ptys, &f.body, FnCtx::Function, ret, None);
            }
            TopDecl::Class(c) => {
                let info = self.tables.classes.get(&c.name.name).cloned();
                let saved_self = self.cur_self.take();
                for m in &c.members {
                    match m {
                        ClassMember::Field { default: Some(def), name, span, .. } => {
                            self.push_scope();
                            let fty = info.as_ref().and_then(|i| i.fields.iter().find(|f| f.name == name.name)).map(|f| f.ty.clone()).unwrap_or(Ty::Unknown);
                            let t = self.check_expr(def, Some(&fty));
                            self.check_expected(&t, &fty, *span);
                            self.pop_scope();
                        }
                        ClassMember::Field { .. } => {}
                        ClassMember::Fn(fd) => {
                            let sig = info.as_ref().and_then(|i| i.methods.get(&fd.name.name)).cloned();
                            let (ptys, ret) = sig_tys(self, &sig, fd);
                            self.walk_params_body(ptys, &fd.body, FnCtx::Method, ret, Some(c.name.name.clone()));
                        }
                    }
                }
                self.cur_self = saved_self;
            }
            TopDecl::Model(m) => {
                let info = self.tables.models.get(&m.name.name).cloned();
                for mm in &m.members {
                    if let ModelMember::Field(f) = mm {
                        if let Some(lit) = &f.options.default {
                            let fty = info.as_ref().and_then(|i| i.fields.iter().find(|x| x.name == f.name.name)).map(|x| x.ty.clone()).unwrap_or(Ty::Unknown);
                            let lt = literal_ty(lit);
                            if !is_assignable(&lt, &fty) {
                                let parses = match lit {
                                    Literal::Str(s) => match &fty {
                                        Ty::Int => parse_int_literal(s),
                                        Ty::Decimal { .. } => parse_decimal_literal(s).is_some(),
                                        Ty::DateTime => parse_datetime_literal(s),
                                        Ty::Email => parse_email_literal(s),
                                        _ => false,
                                    },
                                    _ => false,
                                };
                                if !parses {
                                    self.err("E-WPX261", "model default literal does not convert to the field type".to_string(), f.span, None);
                                }
                            }
                        }
                    }
                }
                let saved_self = self.cur_self.take();
                for mm in &m.members {
                    if let ModelMember::Fn(fd) = mm {
                        let sig = info.as_ref().and_then(|i| i.methods.get(&fd.name.name)).cloned();
                        let (ptys, ret) = sig_tys(self, &sig, fd);
                        self.walk_params_body(ptys, &fd.body, FnCtx::Method, ret, Some(m.name.name.clone()));
                    }
                }
                self.cur_self = saved_self;
            }
            TopDecl::PostType(_) => {}
            TopDecl::Endpoint(e) => self.walk_endpoint(e),
            TopDecl::Hook(h) => {
                let ptys: Vec<(String, Ty)> = h.params.iter().map(|p| (p.name.name.clone(), self.convert_type(&p.ty, VoidPos::Other))).collect();
                self.walk_params_body(ptys, &h.body, FnCtx::Hook, Ty::Void, None);
            }
            TopDecl::Filter(f) => {
                let ptys: Vec<(String, Ty)> = f.params.iter().map(|p| (p.name.name.clone(), self.convert_type(&p.ty, VoidPos::Other))).collect();
                let ret = self.convert_type(&f.return_type, VoidPos::Return);
                self.walk_params_body(ptys, &f.body, FnCtx::Filter, ret, None);
            }
            TopDecl::AdminPage(a) => {
                for item in &a.items {
                    if let AdminItem::Content { items, .. } = item {
                        let saved_t = self.in_template;
                        let saved_ctx = self.ctx;
                        self.in_template = true;
                        self.ctx = FnCtx::Render;
                        self.walk_template_body(items);
                        self.in_template = saved_t;
                        self.ctx = saved_ctx;
                    }
                }
            }
            TopDecl::Block(b) => {
                let mut attrs: Vec<(String, Ty)> = Vec::new();
                for item in &b.items {
                    if let BlockItem::Attributes { entries, .. } = item {
                        for en in entries {
                            let ty = self.convert_type(&en.ty, VoidPos::Other);
                            if let Some(lit) = &en.default {
                                let lt = literal_ty(lit);
                                if !is_assignable(&lt, &ty) {
                                    self.err("E-WPX230", "attribute default type mismatch".to_string(), en.span, None);
                                }
                            }
                            attrs.push((en.name.clone(), ty));
                        }
                    }
                }
                for item in &b.items {
                    if let BlockItem::Render { attributes_param, body, .. } = item {
                        self.push_scope();
                        self.declare(&attributes_param.name, Ty::Record(attrs.clone()), true);
                        let saved_ctx = self.ctx;
                        let saved_ret = std::mem::replace(&mut self.cur_return, Ty::Str);
                        self.ctx = FnCtx::Render;
                        for s in &body.statements {
                            let _ = self.walk_stmt(s);
                        }
                        self.ctx = saved_ctx;
                        self.cur_return = saved_ret;
                        self.pop_scope();
                    }
                }
            }
        }
    }

    fn walk_params_body(&mut self, ptys: Vec<(String, Ty)>, body: &Block, ctx: FnCtx, ret: Ty, self_ty: Option<String>) {
        self.push_scope();
        for (name, ty) in &ptys {
            self.declare(name, ty.clone(), true);
        }
        let saved_ctx = self.ctx;
        let saved_ret = std::mem::replace(&mut self.cur_return, ret);
        let saved_self = std::mem::replace(&mut self.cur_self, self_ty);
        self.ctx = ctx;
        for s in &body.statements {
            let _ = self.walk_stmt(s);
        }
        self.ctx = saved_ctx;
        self.cur_return = saved_ret;
        self.cur_self = saved_self;
        self.pop_scope();
    }

    fn walk_endpoint(&mut self, e: &EndpointDecl) {
        let mut validated: Option<Vec<(String, Ty)>> = None;
        for item in &e.items {
            if let EndpointItem::Validate { entries, .. } = item {
                let mut fields: Vec<(String, Ty)> = Vec::new();
                for en in entries {
                    let is_email = en.constraint.atoms.iter().any(|a| a.name == "email");
                    fields.push((en.name.name.clone(), if is_email { Ty::Email } else { Ty::Str }));
                }
                validated = Some(fields);
            }
        }
        self.push_scope();
        if let Some(scope) = self.scopes.last_mut() {
            for nm in extract_path_param_names(&e.path) {
                scope.insert(nm, Binding { ty: Ty::Str, mutable: false, narrowed: false });
            }
        }
        let mut has_paginate = false;
        for item in &e.items {
            match item {
                EndpointItem::Params { params, .. } => {
                    for p in params {
                        let ty = self.convert_type(&p.ty, VoidPos::Other);
                        if let Some(scope) = self.scopes.last_mut() {
                            scope.insert(p.name.name.clone(), Binding { ty, mutable: false, narrowed: false });
                        }
                    }
                }
                EndpointItem::Paginate { .. } => {
                    has_paginate = true;
                }
                _ => {}
            }
        }
        if has_paginate {
            if let Some(scope) = self.scopes.last_mut() {
                scope.insert("page".to_string(), Binding { ty: Ty::Int, mutable: false, narrowed: false });
                scope.insert("per_page".to_string(), Binding { ty: Ty::Int, mutable: false, narrowed: false });
            }
        }
        let saved_ctx = self.ctx;
        let saved_ret = std::mem::replace(&mut self.cur_return, Ty::Unknown);
        let saved_self = self.cur_self.take();
        let saved_val = self.validated_record.take();
        self.ctx = FnCtx::Endpoint;
        self.validated_record = validated;
        for item in &e.items {
            if let EndpointItem::Statement(s) = item {
                let _ = self.walk_stmt(s);
            }
        }
        self.ctx = saved_ctx;
        self.cur_return = saved_ret;
        self.cur_self = saved_self;
        self.validated_record = saved_val;
        self.pop_scope();
    }

    fn walk_block(&mut self, b: &Block) -> Ty {
        self.push_scope();
        let mut last: Option<Ty> = None;
        for s in &b.statements {
            let r = self.walk_stmt(s);
            last = match s {
                Statement::Expr { .. } => r,
                _ => None,
            };
        }
        self.pop_scope();
        last.unwrap_or(Ty::Void)
    }

    fn walk_stmt(&mut self, s: &Statement) -> Option<Ty> {
        match s {
            Statement::Let { name, ty, value, .. } => {
                let declared = ty.as_ref().map(|t| self.convert_type(t, VoidPos::Other));
                let vt = self.check_expr(value, declared.as_ref());
                self.ensure_value(&vt, value.span());
                if matches!(vt, Ty::Void) && declared.is_none() {
                    self.err("E-WPX230", "void value used as initializer".to_string(), value.span(), None);
                }
                let final_ty = match &declared {
                    Some(dt) => {
                        self.check_expected(&vt, dt, value.span());
                        dt.clone()
                    }
                    None => vt,
                };
                if let BindingName::Name(n) = name {
                    self.declare(&n.name.clone(), final_ty, true);
                }
                None
            }
            Statement::Const { name, ty, value, .. } => {
                let declared = ty.as_ref().map(|t| self.convert_type(t, VoidPos::Other));
                let vt = self.check_expr(value, declared.as_ref());
                self.ensure_value(&vt, value.span());
                let final_ty = match &declared {
                    Some(dt) => {
                        self.check_expected(&vt, dt, value.span());
                        dt.clone()
                    }
                    None => vt,
                };
                self.declare(&name.name.clone(), final_ty, false);
                None
            }
            Statement::Assign { target, value, .. } => {
                let place_ty = self.check_place(target);
                let vt = match &place_ty {
                    Some(pt) => {
                        let t = self.check_expr(value, Some(pt));
                        self.check_expected(&t, pt, value.span());
                        t
                    }
                    None => self.check_expr(value, None),
                };
                if let Expr::Ident(i) = target {
                    self.invalidate_after_assign(&i.name, &vt);
                }
                None
            }
            Statement::Return { value, span } => {
                match self.ctx {
                    FnCtx::Endpoint => {
                        if let Some(v) = value {
                            self.in_endpoint_return = true;
                            let t = self.check_expr(v, None);
                            self.in_endpoint_return = false;
                            self.ensure_value(&t, v.span());
                            if matches!(t, Ty::FieldRef { .. } | Ty::Predicate(_) | Ty::Direction) {
                                self.err("E-WPX230", "value is not boundary-serializable".to_string(), v.span(), None);
                            }
                        }
                    }
                    _ => {
                        let ret = self.cur_return.clone();
                        match value {
                            None => {
                                if !matches!(ret, Ty::Void | Ty::Unknown) {
                                    self.err("E-WPX230", "bare return in non-void context".to_string(), *span, None);
                                }
                            }
                            Some(v) => {
                                if matches!(ret, Ty::Void) {
                                    let t = self.check_expr(v, Some(&Ty::Void));
                                    if !matches!(t, Ty::Void | Ty::Unknown) {
                                        self.err("E-WPX230", "value returned in void context".to_string(), v.span(), None);
                                    }
                                } else if matches!(ret, Ty::Unknown) {
                                    let _ = self.check_expr(v, None);
                                } else {
                                    let t = self.check_expr(v, Some(&ret));
                                    self.check_expected(&t, &ret, v.span());
                                }
                            }
                        }
                    }
                }
                None
            }
            Statement::If { condition, then_block, else_ifs, else_block, .. } => {
                let ct = self.check_expr(condition, None);
                if !matches!(ct, Ty::Bool | Ty::Unknown) {
                    self.err("E-WPX234", "condition must be bool".to_string(), condition.span(), None);
                }
                let pattern = null_test_pattern(condition);
                let snap = self.snapshot_narrow();
                let then_exits = block_exits(&then_block.statements);
                let else_exits = else_block.as_ref().map(|b| block_exits(&b.statements)).unwrap_or(false);
                match &pattern {
                    Some((name, true)) => {
                        self.walk_block(then_block);
                        self.restore_narrow(&snap);
                        self.narrow_var(name);
                        for (c, b) in else_ifs {
                            let _ = self.check_expr(c, None);
                            self.walk_block(b);
                            self.restore_narrow(&snap);
                            self.narrow_var(name);
                        }
                        if let Some(b) = else_block {
                            self.walk_block(b);
                        }
                        self.restore_narrow(&snap);
                        if then_exits {
                            self.narrow_var(name);
                        }
                    }
                    Some((name, false)) => {
                        self.narrow_var(name);
                        self.walk_block(then_block);
                        self.restore_narrow(&snap);
                        for (c, b) in else_ifs {
                            let _ = self.check_expr(c, None);
                            self.walk_block(b);
                            self.restore_narrow(&snap);
                        }
                        if let Some(b) = else_block {
                            self.walk_block(b);
                        }
                        self.restore_narrow(&snap);
                        if else_block.is_some() && else_exits {
                            self.narrow_var(name);
                        }
                    }
                    None => {
                        self.walk_block(then_block);
                        self.restore_narrow(&snap);
                        for (c, b) in else_ifs {
                            let _ = self.check_expr(c, None);
                            self.walk_block(b);
                            self.restore_narrow(&snap);
                        }
                        if let Some(b) = else_block {
                            self.walk_block(b);
                        }
                        self.restore_narrow(&snap);
                    }
                }
                None
            }
            Statement::For { name, iterable, body, .. } => {
                let it = self.check_expr(iterable, None);
                let elem = match &it {
                    Ty::List(e) => (**e).clone(),
                    Ty::Query { row, .. } => (**row).clone(),
                    Ty::Unknown => Ty::Unknown,
                    Ty::Nullable(_) => {
                        self.err("E-WPX231", "nullable value used where a list is required".to_string(), iterable.span(), None);
                        Ty::Unknown
                    }
                    _ => {
                        self.err("E-WPX230", "for requires a list or query".to_string(), iterable.span(), None);
                        Ty::Unknown
                    }
                };
                self.push_scope();
                self.declare(&name.name.clone(), elem, true);
                for st in &body.statements {
                    let _ = self.walk_stmt(st);
                }
                self.pop_scope();
                None
            }
            Statement::While { condition, body, .. } => {
                let ct = self.check_expr(condition, None);
                if !matches!(ct, Ty::Bool | Ty::Unknown) {
                    self.err("E-WPX234", "condition must be bool".to_string(), condition.span(), None);
                }
                self.walk_block(body);
                None
            }
            Statement::Break { .. } | Statement::Continue { .. } => None,
            Statement::UnsafePhp { .. } => None,
            Statement::Transaction { body, .. } => {
                self.walk_block(body);
                None
            }
            Statement::Expr { expr, .. } => {
                let is_match = matches!(expr, Expr::Match { .. });
                if is_match {
                    self.stmt_match_pos = true;
                }
                let t = self.check_expr(expr, None);
                if is_match {
                    self.stmt_match_pos = false;
                }
                self.ensure_value(&t, expr.span());
                Some(t)
            }
        }
    }

    fn check_place(&mut self, e: &Expr) -> Option<Ty> {
        match e {
            Expr::Ident(i) => self.lookup_ty(&i.name),
            Expr::Self_ { .. } => self.cur_self.clone().map(Ty::Instance),
            Expr::Member { target, name, span } => {
                let recv_ty = self.receiver_ty_for_place(target);
                match recv_ty {
                    Some(Ty::Instance(type_name)) => {
                        let class_field = self.tables.classes.get(&type_name).and_then(|info| info.fields.iter().find(|f| f.name == name.name).cloned());
                        if let Some(f) = class_field {
                            if f.is_const {
                                self.err("E-WPX221", "assignment to const field".to_string(), *span, None);
                            }
                            return Some(f.ty.clone());
                        }
                        if self.tables.classes.contains_key(&type_name) {
                            self.err("E-WPX230", format!("unknown field `{}`", name.name), *span, None);
                            None
                        } else if let Some(info) = self.tables.models.get(&type_name) {
                            if let Some(f) = info.fields.iter().find(|f| f.name == name.name) {
                                return Some(f.ty.clone());
                            }
                            self.err("E-WPX230", format!("unknown field `{}`", name.name), *span, None);
                            None
                        } else {
                            None
                        }
                    }
                    Some(Ty::Record(fields)) => {
                        if let Some((_, t)) = fields.iter().find(|(k, _)| *k == name.name) {
                            Some(t.clone())
                        } else {
                            self.err("E-WPX230", format!("unknown field `{}`", name.name), *span, None);
                            None
                        }
                    }
                    Some(Ty::Nullable(_)) => {
                        self.err("E-WPX231", "nullable receiver".to_string(), *span, None);
                        None
                    }
                    Some(Ty::Unknown) => None,
                    Some(_) => {
                        self.err("E-WPX230", "field assignment on non-instance".to_string(), *span, None);
                        None
                    }
                    None => None,
                }
            }
            Expr::Index { target, index, span } => {
                let base = self.check_expr(target, None);
                let it = self.check_expr(index, None);
                match &base {
                    Ty::Map(k, v) => {
                        self.check_expected(&it, k, index.span());
                        Some((**v).clone())
                    }
                    Ty::List(_) => {
                        self.err("E-WPX230", "list index assignment is not a typed place".to_string(), *span, None);
                        None
                    }
                    Ty::Nullable(_) => {
                        self.err("E-WPX231", "nullable receiver".to_string(), *span, None);
                        None
                    }
                    Ty::Unknown => None,
                    _ => {
                        self.err("E-WPX230", "index assignment on non-map".to_string(), *span, None);
                        None
                    }
                }
            }
            _ => {
                let t = self.check_expr(e, None);
                if t.is_unknown() { None } else { Some(t) }
            }
        }
    }

    fn receiver_ty_for_place(&mut self, target: &Expr) -> Option<Ty> {
        match target {
            Expr::Ident(i) => self.lookup_ty(&i.name),
            Expr::Self_ { .. } => self.cur_self.clone().map(Ty::Instance),
            Expr::Member { .. } | Expr::Index { .. } => {
                let saved = self.stmt_match_pos;
                let t = self.check_expr(target, None);
                self.stmt_match_pos = saved;
                if t.is_unknown() { None } else { Some(t) }
            }
            _ => {
                let t = self.check_expr(target, None);
                if t.is_unknown() { None } else { Some(t) }
            }
        }
    }
}

fn sig_tys(c: &mut Checker, sig: &Option<FnSig>, fd: &FnDecl) -> (Vec<(String, Ty)>, Ty) {
    match sig {
        Some(s) => (
            fd.params.iter().zip(s.params.iter()).map(|(p, ps)| (p.name.name.clone(), ps.ty.clone())).collect(),
            s.ret.clone(),
        ),
        None => {
            let ptys: Vec<(String, Ty)> = fd.params.iter().map(|p| (p.name.name.clone(), c.convert_type(&p.ty, VoidPos::Other))).collect();
            let ret = match &fd.return_type { Some(t) => c.convert_type(t, VoidPos::Return), None => Ty::Void };
            (ptys, ret)
        }
    }
}

fn extract_path_param_names(path: &str) -> Vec<String> {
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
            if j < chars.len() && !name.is_empty() && name.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                out.push(name);
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

fn null_test_pattern(cond: &Expr) -> Option<(String, bool)> {
    let Expr::Binary { op, lhs, rhs, .. } = cond else { return None };
    let is_eq = matches!(op, BinOp::Eq);
    let is_ne = matches!(op, BinOp::Ne);
    if !is_eq && !is_ne {
        return None;
    }
    let ident_of = |e: &Expr| -> Option<String> {
        if let Expr::Ident(i) = e { Some(i.name.clone()) } else { None }
    };
    let is_null = |e: &Expr| matches!(e, Expr::Lit { value: Literal::Null, .. });
    if let Some(name) = ident_of(lhs) {
        if is_null(rhs) {
            return Some((name, is_eq));
        }
    }
    if is_null(lhs) {
        if let Some(name) = ident_of(rhs) {
            return Some((name, is_eq));
        }
    }
    None
}

fn block_exits(stmts: &[Statement]) -> bool {
    stmts.iter().any(stmt_exits)
}

fn stmt_exits(s: &Statement) -> bool {
    match s {
        Statement::Return { .. } | Statement::Break { .. } | Statement::Continue { .. } | Statement::UnsafePhp { .. } => true,
        Statement::If { then_block, else_ifs, else_block, .. } => {
            else_block.is_some()
                && block_exits(&then_block.statements)
                && else_ifs.iter().all(|(_, b)| block_exits(&b.statements))
                && else_block.as_ref().map(|b| block_exits(&b.statements)).unwrap_or(false)
        }
        Statement::Expr { expr, .. } => match expr {
            Expr::Block(b) => block_exits(&b.statements),
            _ => false,
        },
        _ => false,
    }
}

impl Checker {
    fn check_expr(&mut self, e: &Expr, expected: Option<&Ty>) -> Ty {
        let t = self.check_expr_inner(e, expected);
        self.expr_types.insert(e.span(), t.clone());
        t
    }

    fn check_expr_inner(&mut self, e: &Expr, expected: Option<&Ty>) -> Ty {
        match e {
            Expr::Lit { value, span } => match value {
                Literal::Int(_) => Ty::Int,
                Literal::Str(_) => Ty::Str,
                Literal::Bool(_) => Ty::Bool,
                Literal::Null => {
                    if expected.is_none() {
                        self.err("E-WPX230", "context-less null".to_string(), *span, Some("annotate the type"));
                    }
                    Ty::Null
                }
            },
            Expr::Ident(i) => match self.lookup_ty(&i.name) {
                Some(t) => t,
                None => {
                    if self.tables.fns.contains_key(&i.name) || self.tables.classes.contains_key(&i.name) || self.tables.models.contains_key(&i.name) {
                        self.err("E-WPX230", "type or function used as a value".to_string(), i.span, None);
                    }
                    Ty::Unknown
                }
            },
            Expr::Self_ { .. } => match &self.cur_self {
                Some(n) => Ty::Instance(n.clone()),
                None => Ty::Unknown,
            },
            Expr::Unary { expr, span, .. } => {
                let t = self.check_expr(expr, None);
                if matches!(t, Ty::Bool) {
                    Ty::Bool
                } else if t.is_unknown() {
                    Ty::Unknown
                } else {
                    self.err("E-WPX234", "operand of ! must be bool".to_string(), *span, None);
                    Ty::Bool
                }
            }
            Expr::Binary { op, lhs, rhs, span } => self.check_binary(*op, lhs, rhs, *span),
            Expr::Coalesce { lhs, rhs, span } => {
                let lt_is_null = matches!(&**lhs, Expr::Lit { value: Literal::Null, .. });
                let rt_is_null = matches!(&**rhs, Expr::Lit { value: Literal::Null, .. });
                let (lt, rt) = if lt_is_null && !rt_is_null {
                    let rt2 = self.check_expr(rhs, None);
                    let exp = Ty::Nullable(Box::new(rt2.strip_nullable().0));
                    let lt2 = self.check_expr(lhs, Some(&exp));
                    (lt2, rt2)
                } else if rt_is_null && !lt_is_null {
                    let lt2 = self.check_expr(lhs, None);
                    let exp = Ty::Nullable(Box::new(lt2.strip_nullable().0));
                    let rt2 = self.check_expr(rhs, Some(&exp));
                    (lt2, rt2)
                } else if lt_is_null && rt_is_null {
                    let lt2 = self.check_expr(lhs, Some(&Ty::Unknown));
                    let rt2 = self.check_expr(rhs, Some(&Ty::Unknown));
                    (lt2, rt2)
                } else {
                    (self.check_expr(lhs, None), self.check_expr(rhs, None))
                };
                if matches!(lt, Ty::Void) || matches!(rt, Ty::Void) {
                    self.err("E-WPX230", "void operand in ??".to_string(), *span, None);
                    return Ty::Unknown;
                }
                if lt.is_unknown() {
                    return rt;
                }
                if matches!(lt, Ty::Null) {
                    return rt;
                }
                let (inner, was_nullable) = lt.strip_nullable();
                if was_nullable {
                    if matches!(rt, Ty::Null) {
                        return Ty::Nullable(Box::new(inner));
                    }
                    if is_assignable(&rt, &inner) {
                        return inner;
                    }
                    if is_assignable(&rt, &Ty::Nullable(Box::new(inner.clone()))) {
                        return Ty::Nullable(Box::new(inner));
                    }
                    self.err("E-WPX230", "?? operand type mismatch".to_string(), *span, None);
                    Ty::Unknown
                } else {
                    if is_assignable(&rt, &lt) || is_assignable(&rt, &Ty::Nullable(Box::new(lt.clone()))) {
                        lt
                    } else {
                        self.err("E-WPX230", "?? operand type mismatch".to_string(), *span, None);
                        Ty::Unknown
                    }
                }
            }
            Expr::Member { target, name, span } => self.check_member_access(target, name, *span),
            Expr::Index { target, index, .. } => {
                let bt = self.check_expr(target, None);
                let it = self.check_expr(index, None);
                match &bt {
                    Ty::Map(k, v) => {
                        self.check_expected(&it, k, index.span());
                        Ty::Nullable(v.clone())
                    }
                    Ty::List(elem) => {
                        self.check_expected(&it, &Ty::Int, index.span());
                        Ty::Nullable(elem.clone())
                    }
                    Ty::Nullable(_) => {
                        self.err("E-WPX231", "nullable receiver".to_string(), target.span(), None);
                        Ty::Unknown
                    }
                    Ty::Unknown => Ty::Unknown,
                    _ => {
                        self.err("E-WPX230", "value is not indexable".to_string(), target.span(), None);
                        Ty::Unknown
                    }
                }
            }
            Expr::Call { .. } => self.check_call(e, expected),
            Expr::Try { expr, span } => {
                let t = self.check_expr(expr, None);
                match t {
                    Ty::Result(inner) => (*inner).clone(),
                    Ty::Unknown => Ty::Unknown,
                    _ => {
                        self.err("E-WPX220", "? applied to a non-Result value".to_string(), *span, None);
                        Ty::Unknown
                    }
                }
            }
            Expr::List { items, span } => {
                if items.is_empty() {
                    return match expected {
                        Some(Ty::List(_)) => expected.cloned().unwrap(),
                        Some(Ty::Unknown) => Ty::Unknown,
                        _ => {
                            self.err("E-WPX230", "empty list needs an expected list type".to_string(), *span, Some("annotate the type"));
                            Ty::Unknown
                        }
                    };
                }
                if let Some(Ty::List(elem)) = expected {
                    let elem = (**elem).clone();
                    for it in items {
                        let t = self.check_expr(it, Some(&elem));
                        self.check_expected(&t, &elem, it.span());
                    }
                    return Ty::List(Box::new(elem));
                }
                let is_deferred = |x: &Expr| -> bool {
                    match x {
                        Expr::Lit { value: Literal::Null, .. } => true,
                        Expr::Empty { .. } => true,
                        Expr::List { items: li, .. } => li.is_empty(),
                        Expr::Call { target, .. } => matches!(&**target, Expr::Ident(i) if i.name == "failure"),
                        _ => false,
                    }
                };
                let mut unified: Option<Ty> = None;
                for it in items.iter().filter(|x| !is_deferred(x)) {
                    let t = self.check_expr(it, unified.as_ref());
                    match &unified {
                        None => unified = Some(t),
                        Some(u) => match unify(u, &t) {
                            Some(nu) => unified = Some(nu),
                            None => self.err("E-WPX230", "list elements have no unified type".to_string(), it.span(), None),
                        },
                    }
                }
                for it in items.iter().filter(|x| is_deferred(x)) {
                    let t = self.check_expr(it, unified.as_ref());
                    match &unified {
                        None => unified = Some(t),
                        Some(u) => match unify(u, &t) {
                            Some(nu) => unified = Some(nu),
                            None => self.err("E-WPX230", "list elements have no unified type".to_string(), it.span(), None),
                        },
                    }
                }
                match unified {
                    Some(u) => Ty::List(Box::new(u)),
                    None => Ty::Unknown,
                }
            }
            Expr::Record { entries, span } => {
                let expected_map: HashMap<String, Ty> = match expected {
                    Some(Ty::Record(fields)) => fields.iter().cloned().collect(),
                    _ => HashMap::new(),
                };
                let mut seen: HashSet<String> = HashSet::new();
                let mut fields: Vec<(String, Ty)> = Vec::new();
                for en in entries {
                    let key = record_key_name(&en.key);
                    let dup = !seen.insert(key.clone());
                    if dup {
                        self.err("E-WPX262", "duplicate record key".to_string(), en.span, None);
                    }
                    let fexp = expected_map.get(&key).cloned();
                    let t = self.check_expr(&en.value, fexp.as_ref());
                    if !dup {
                        fields.push((key, t));
                    }
                }
                let _ = span;
                Ty::Record(fields)
            }
            Expr::Empty { span } => match expected {
                Some(Ty::Map(..)) | Some(Ty::Record(_)) => expected.cloned().unwrap(),
                Some(Ty::Unknown) => Ty::Unknown,
                _ => {
                    self.err("E-WPX230", "empty literal needs an expected type".to_string(), *span, Some("annotate the type"));
                    Ty::Unknown
                }
            },
            Expr::Match { subject, arms, span } => self.check_match_expr(subject, arms, expected, *span),
            Expr::Template { items, .. } => {
                let saved = self.in_template;
                self.in_template = true;
                self.walk_template_body(items);
                self.in_template = saved;
                Ty::Str
            }
            Expr::Block(b) => self.walk_block(b),
        }
    }

    fn check_binary(&mut self, op: BinOp, lhs: &Expr, rhs: &Expr, span: Span) -> Ty {
        if matches!(op, BinOp::And | BinOp::Or) {
            let lt = self.check_expr(lhs, None);
            if !matches!(lt, Ty::Bool | Ty::Unknown) {
                self.err("E-WPX234", "operand must be bool".to_string(), lhs.span(), None);
            }
            let snap = self.snapshot_narrow();
            let pat = null_test_pattern(lhs);
            let narrow_it = match (&pat, op) {
                (Some((_, false)), BinOp::And) => true,
                (Some((_, true)), BinOp::Or) => true,
                _ => false,
            };
            if narrow_it {
                if let Some((name, _)) = &pat {
                    self.narrow_var(name);
                }
            }
            let rt = self.check_expr(rhs, None);
            self.restore_narrow(&snap);
            if !matches!(rt, Ty::Bool | Ty::Unknown) {
                self.err("E-WPX234", "operand must be bool".to_string(), rhs.span(), None);
            }
            let _ = span;
            return Ty::Bool;
        }
        let lt_is_null = matches!(lhs, Expr::Lit { value: Literal::Null, .. });
        let rt_is_null = matches!(rhs, Expr::Lit { value: Literal::Null, .. });
        let (lt, rt) = if lt_is_null && !rt_is_null {
            let rt2 = self.check_expr(rhs, None);
            let exp = Ty::Nullable(Box::new(rt2.strip_nullable().0));
            let lt2 = self.check_expr(lhs, Some(&exp));
            (lt2, rt2)
        } else if rt_is_null && !lt_is_null {
            let lt2 = self.check_expr(lhs, None);
            let exp = Ty::Nullable(Box::new(lt2.strip_nullable().0));
            let rt2 = self.check_expr(rhs, Some(&exp));
            (lt2, rt2)
        } else if lt_is_null && rt_is_null {
            let lt2 = self.check_expr(lhs, Some(&Ty::Unknown));
            let rt2 = self.check_expr(rhs, Some(&Ty::Unknown));
            (lt2, rt2)
        } else {
            (self.check_expr(lhs, None), self.check_expr(rhs, None))
        };
        match op {
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => {
                if lt.is_nullable() || rt.is_nullable() {
                    self.err("E-WPX231", "nullable operand in arithmetic".to_string(), span, None);
                    return Ty::Unknown;
                }
                if lt.is_unknown() || rt.is_unknown() {
                    return Ty::Unknown;
                }
                let strish = |t: &Ty| matches!(t, Ty::Str | Ty::Email);
                if op == BinOp::Add && strish(&lt) && strish(&rt) {
                    return Ty::Str;
                }
                let numeric = |t: &Ty| matches!(t, Ty::Int | Ty::Decimal { .. });
                if numeric(&lt) && numeric(&rt) {
                    if op == BinOp::Div && const_zero_expr(rhs) {
                        self.err("E-WPX232", "constant division by zero".to_string(), rhs.span(), None);
                    }
                    if matches!(lt, Ty::Int) && matches!(rt, Ty::Int) {
                        return Ty::Int;
                    }
                    return Ty::Decimal { scale: combine_scale(&lt, &rt, op) };
                }
                self.err("E-WPX230", "arithmetic operand type mismatch".to_string(), span, None);
                Ty::Unknown
            }
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                if lt.is_nullable() || rt.is_nullable() {
                    self.err("E-WPX231", "nullable operand in comparison".to_string(), span, None);
                    return Ty::Unknown;
                }
                if ordering_defined(&lt, &rt) {
                    Ty::Bool
                } else {
                    self.err("E-WPX235", "incomparable comparison operands".to_string(), span, None);
                    Ty::Bool
                }
            }
            BinOp::Eq | BinOp::Ne => {
                if equality_defined(&lt, &rt) {
                    Ty::Bool
                } else {
                    self.err("E-WPX235", "incomparable equality operands".to_string(), span, None);
                    Ty::Bool
                }
            }
            BinOp::And | BinOp::Or => unreachable!(),
        }
    }

    fn check_member_access(&mut self, target: &Expr, name: &Ident, span: Span) -> Ty {
        if let Expr::Ident(tid) = target {
            if tid.name == "Order" && self.lookup_ty("Order").is_none() {
                if matches!(name.name.as_str(), "asc" | "desc") {
                    return Ty::Direction;
                }
                self.err("E-WPX230", "unknown sort direction".to_string(), span, None);
                return Ty::Unknown;
            }
            let is_local = self.is_local(&tid.name);
            if !is_local && self.lookup_ty(&tid.name).is_none() {
                if let Some(info) = self.tables.models.get(&tid.name) {
                    if let Some(f) = info.fields.iter().find(|f| f.name == name.name) {
                        return Ty::FieldRef { model: tid.name.clone(), field: name.name.clone(), ty: Box::new(f.ty.clone()) };
                    }
                    self.err("E-WPX230", format!("unknown field `{}`", name.name), span, None);
                    return Ty::Unknown;
                }
                if self.tables.classes.contains_key(&tid.name) {
                    self.err("E-WPX230", "field access on a type name".to_string(), span, None);
                    return Ty::Unknown;
                }
            }
        }
        let rt = match target {
            Expr::Ident(i) => match self.lookup_ty(&i.name) {
                Some(t) => t,
                None => {
                    if self.tables.fns.contains_key(&i.name) || self.tables.classes.contains_key(&i.name) || self.tables.models.contains_key(&i.name) {
                        self.err("E-WPX230", "type or function used as a value".to_string(), i.span, None);
                    }
                    Ty::Unknown
                }
            },
            Expr::Self_ { .. } => match &self.cur_self {
                Some(n) => Ty::Instance(n.clone()),
                None => Ty::Unknown,
            },
            _ => self.check_expr(target, None),
        };
        self.expr_types.insert(target.span(), rt.clone());
        match &rt {
            Ty::Nullable(_) => {
                self.err("E-WPX231", "nullable receiver".to_string(), span, None);
                Ty::Unknown
            }
            Ty::Instance(type_name) => {
                if let Some(info) = self.tables.classes.get(type_name) {
                    if let Some(f) = info.fields.iter().find(|f| f.name == name.name) {
                        return f.ty.clone();
                    }
                }
                if let Some(info) = self.tables.models.get(type_name) {
                    if let Some(f) = info.fields.iter().find(|f| f.name == name.name) {
                        return f.ty.clone();
                    }
                }
                if rt.is_unknown() {
                    return Ty::Unknown;
                }
                self.err("E-WPX230", format!("unknown field `{}`", name.name), span, None);
                Ty::Unknown
            }
            Ty::Record(fields) => {
                if let Some((_, t)) = fields.iter().find(|(k, _)| *k == name.name) {
                    t.clone()
                } else {
                    self.err("E-WPX230", format!("unknown field `{}`", name.name), span, None);
                    Ty::Unknown
                }
            }
            Ty::Unknown => Ty::Unknown,
            _ => {
                self.err("E-WPX230", format!("unknown field `{}`", name.name), span, None);
                Ty::Unknown
            }
        }
    }

    fn check_call(&mut self, e: &Expr, expected: Option<&Ty>) -> Ty {
        let Expr::Call { target, args, span } = e else { return Ty::Unknown };
        let span = *span;
        match &**target {
            Expr::Ident(id) => self.check_ident_call(id, args, span, expected),
            Expr::Member { target: recv, name, span: mspan } => self.check_member_call(recv, name, args, *mspan, span),
            _ => {
                let rt = self.check_expr(target, None);
                for a in args {
                    self.check_expr(a, None);
                }
                if !rt.is_unknown() {
                    self.err("E-WPX230", "calling a non-callable value".to_string(), span, None);
                }
                Ty::Unknown
            }
        }
    }

    fn arity_exact(&mut self, args: &[Expr], n: usize, span: Span) {
        if args.len() != n {
            self.err("E-WPX260", "wrong argument count".to_string(), span, None);
            for a in args.iter().skip(n) {
                self.check_expr(a, None);
            }
        }
    }

    fn check_ident_call(&mut self, id: &Ident, args: &[Expr], span: Span, expected: Option<&Ty>) -> Ty {
        let name = id.name.as_str();
        match name {
            "int" | "decimal" | "string" | "datetime" | "email" => return self.check_intrinsic(name, args, span),
            "bool" => {
                for a in args { self.check_expr(a, None); }
                self.err("E-WPX230", "bool(x) conversion does not exist".to_string(), span, None);
                return Ty::Unknown;
            }
            "success" => {
                if args.len() > 1 {
                    self.err("E-WPX260", "success takes at most one argument".to_string(), span, None);
                    for a in args.iter().skip(1) { self.check_expr(a, None); }
                }
                if args.is_empty() {
                    return Ty::Result(Box::new(Ty::Void));
                }
                let t = self.check_expr(&args[0], None);
                if matches!(t, Ty::Void) {
                    self.err("E-WPX230", "void value used as an argument".to_string(), args[0].span(), None);
                }
                return Ty::Result(Box::new(t));
            }
            "failure" => {
                if args.len() != 2 {
                    self.err("E-WPX260", "failure takes two arguments".to_string(), span, None);
                    for a in args { self.check_expr(a, None); }
                } else {
                    self.check_arg(&args[0], &Ty::Str);
                    self.check_arg(&args[1], &Ty::Str);
                }
                return match expected {
                    Some(Ty::Result(t)) => Ty::Result(t.clone()),
                    Some(_) => Ty::Result(Box::new(Ty::Unknown)),
                    None => {
                        if self.in_endpoint_return {
                            Ty::Result(Box::new(Ty::Unknown))
                        } else {
                            self.err("E-WPX230", "failure needs an expected Result<T>".to_string(), span, Some("annotate let r: Result<T> = ..."));
                            Ty::Result(Box::new(Ty::Unknown))
                        }
                    }
                };
            }
            "validated" => {
                self.arity_exact(args, 0, span);
                return match &self.validated_record {
                    Some(fields) => Ty::Record(fields.clone()),
                    None => Ty::Unknown,
                };
            }
            "input" => {
                if args.len() != 1 {
                    self.err("E-WPX260", "input takes one argument".to_string(), span, None);
                    for a in args { self.check_expr(a, None); }
                } else {
                    self.check_arg(&args[0], &Ty::Str);
                }
                return Ty::Nullable(Box::new(Ty::Str));
            }
            _ => {}
        }
        if let Some(sig) = self.tables.fns.get(name).cloned() {
            let required = sig.params.iter().filter(|p| !p.has_default).count();
            if args.len() < required || args.len() > sig.params.len() {
                self.err("E-WPX260", "wrong argument count".to_string(), span, None);
            }
            for (i, a) in args.iter().enumerate() {
                if let Some(p) = sig.params.get(i) {
                    self.check_arg(a, &p.ty.clone());
                } else {
                    self.check_expr(a, None);
                }
            }
            return sig.ret.clone();
        }
        if let Some(info) = self.tables.classes.get(name).cloned() {
            let required = info.fields.iter().filter(|f| !f.has_default).count();
            if args.len() < required || args.len() > info.fields.len() {
                self.err("E-WPX260", "wrong constructor argument count".to_string(), span, None);
            }
            for (i, a) in args.iter().enumerate() {
                if let Some(f) = info.fields.get(i) {
                    self.check_arg(a, &f.ty.clone());
                } else {
                    self.check_expr(a, None);
                }
            }
            return Ty::Instance(name.to_string());
        }
        if self.tables.models.contains_key(name) {
            for a in args { self.check_expr(a, None); }
            self.err("E-WPX230", "models are not constructed with ModelName(...)".to_string(), span, Some("use find/create"));
            return Ty::Unknown;
        }
        for a in args {
            self.check_expr(a, None);
        }
        self.warn("E-WPX211", format!("unverified native symbol `{}`", name), id.span, None);
        Ty::Unknown
    }

    fn check_intrinsic(&mut self, name: &str, args: &[Expr], span: Span) -> Ty {
        if args.len() != 1 {
            self.err("E-WPX260", "conversion takes one argument".to_string(), span, None);
            for a in args { self.check_expr(a, None); }
            return match name {
                "int" => Ty::Int,
                "decimal" => Ty::Decimal { scale: None },
                "string" => Ty::Str,
                "datetime" => Ty::DateTime,
                _ => Ty::Email,
            };
        }
        let arg = &args[0];
        let at = self.check_expr(arg, None);
        match name {
            "int" => match &at {
                Ty::Int => Ty::Int,
                Ty::Str | Ty::Email => {
                    if let Expr::Lit { value: Literal::Str(s), .. } = arg {
                        if parse_int_literal(s) { Ty::Int } else { self.err("E-WPX261", "invalid int literal".to_string(), span, None); Ty::Int }
                    } else {
                        Ty::Nullable(Box::new(Ty::Int))
                    }
                }
                Ty::Unknown => Ty::Unknown,
                _ => { self.err("E-WPX230", "int() argument type".to_string(), span, None); Ty::Int }
            },
            "decimal" => match &at {
                Ty::Int => Ty::Decimal { scale: Some(0) },
                Ty::Decimal { .. } => at.clone(),
                Ty::Str | Ty::Email => {
                    if let Expr::Lit { value: Literal::Str(s), .. } = arg {
                        match parse_decimal_literal(s) {
                            Some(scale) => Ty::Decimal { scale: Some(scale) },
                            None => { self.err("E-WPX261", "invalid decimal literal".to_string(), span, None); Ty::Decimal { scale: None } }
                        }
                    } else {
                        Ty::Nullable(Box::new(Ty::Decimal { scale: None }))
                    }
                }
                Ty::Unknown => Ty::Unknown,
                _ => { self.err("E-WPX230", "decimal() argument type".to_string(), span, None); Ty::Decimal { scale: None } }
            },
            "string" => match &at {
                Ty::Int | Ty::Decimal { .. } | Ty::DateTime | Ty::Email | Ty::Str => Ty::Str,
                Ty::Nullable(_) => { self.err("E-WPX231", "nullable value passed to string()".to_string(), span, None); Ty::Str }
                Ty::Unknown => Ty::Unknown,
                _ => { self.err("E-WPX230", "string() argument type".to_string(), span, None); Ty::Str }
            },
            "datetime" => match &at {
                Ty::DateTime => Ty::DateTime,
                Ty::Str | Ty::Email => {
                    if let Expr::Lit { value: Literal::Str(s), .. } = arg {
                        if parse_datetime_literal(s) { Ty::DateTime } else { self.err("E-WPX261", "invalid datetime literal".to_string(), span, None); Ty::DateTime }
                    } else {
                        Ty::Nullable(Box::new(Ty::DateTime))
                    }
                }
                Ty::Unknown => Ty::Unknown,
                _ => { self.err("E-WPX230", "datetime() argument type".to_string(), span, None); Ty::DateTime }
            },
            _ => match &at {
                Ty::Email => Ty::Email,
                Ty::Str => {
                    if let Expr::Lit { value: Literal::Str(s), .. } = arg {
                        if parse_email_literal(s) { Ty::Email } else { self.err("E-WPX261", "invalid email literal".to_string(), span, None); Ty::Email }
                    } else {
                        Ty::Nullable(Box::new(Ty::Email))
                    }
                }
                Ty::Unknown => Ty::Unknown,
                _ => { self.err("E-WPX230", "email() argument type".to_string(), span, None); Ty::Email }
            },
        }
    }

    fn check_member_call(&mut self, recv: &Expr, method: &Ident, args: &[Expr], mspan: Span, call_span: Span) -> Ty {
        if let Expr::Ident(rid) = recv {
            let is_value = self.is_local(&rid.name) || self.lookup_ty(&rid.name).is_some();
            if !is_value {
                if rid.name == "Order" {
                    for a in args { self.check_expr(a, None); }
                    self.err("E-WPX230", "sort direction is not callable".to_string(), call_span, None);
                    return Ty::Unknown;
                }
                if self.tables.models.contains_key(&rid.name) {
                    return self.check_model_call(&rid.name.clone(), method, args, mspan, call_span);
                }
                if self.tables.classes.contains_key(&rid.name) {
                    for a in args { self.check_expr(a, None); }
                    self.err("E-WPX230", "instance method called on a type".to_string(), mspan, None);
                    return Ty::Unknown;
                }
            }
        }
        let rt = self.check_expr(recv, None);
        match &rt {
            Ty::Unknown => {
                for a in args { self.check_expr(a, None); }
                Ty::Unknown
            }
            Ty::Nullable(_) => {
                for a in args { self.check_expr(a, None); }
                self.err("E-WPX231", "nullable receiver".to_string(), mspan, None);
                Ty::Unknown
            }
            Ty::Instance(type_name) => self.check_instance_method(type_name, method, args, mspan),
            Ty::Query { row, model } => self.check_query_method((**row).clone(), model, method, args, mspan, call_span),
            Ty::List(_) | Ty::Map(..) | Ty::Str | Ty::Email | Ty::Int => self.check_core_method(&rt, method, args, mspan),
            _ => {
                for a in args { self.check_expr(a, None); }
                self.err("E-WPX230", format!("unknown method `{}`", method.name), mspan, None);
                Ty::Unknown
            }
        }
    }

    fn check_instance_method(&mut self, type_name: &str, method: &Ident, args: &[Expr], mspan: Span) -> Ty {
        let is_model = self.tables.models.contains_key(type_name);
        if is_model && matches!(method.name.as_str(), "save" | "refresh") {
            self.arity_exact(args, 0, mspan);
            return Ty::Result(Box::new(Ty::Void));
        }
        let sig = self.tables.models.get(type_name).and_then(|m| m.methods.get(&method.name)).cloned()
            .or_else(|| self.tables.classes.get(type_name).and_then(|c| c.methods.get(&method.name)).cloned());
        match sig {
            Some(sig) => {
                let required = sig.params.iter().filter(|p| !p.has_default).count();
                if args.len() < required || args.len() > sig.params.len() {
                    self.err("E-WPX260", "wrong argument count".to_string(), mspan, None);
                }
                for (i, a) in args.iter().enumerate() {
                    if let Some(p) = sig.params.get(i) {
                        self.check_arg(a, &p.ty.clone());
                    } else {
                        self.check_expr(a, None);
                    }
                }
                sig.ret.clone()
            }
            None => {
                for a in args { self.check_expr(a, None); }
                self.err("E-WPX230", format!("unknown method `{}`", method.name), mspan, None);
                Ty::Unknown
            }
        }
    }

    fn arg_int(&mut self, args: &[Expr], idx: usize) {
        if let Some(a) = args.get(idx) {
            self.check_arg(a, &Ty::Int);
        }
    }

    fn check_model_call(&mut self, model: &str, method: &Ident, args: &[Expr], mspan: Span, call_span: Span) -> Ty {
        let info = self.tables.models.get(model).cloned().unwrap();
        let post_meta = matches!(info.storage, Some(StorageKind::PostMeta));
        let inst = Ty::Instance(model.to_string());
        match method.name.as_str() {
            "all" => {
                self.arity_exact(args, 0, mspan);
                if post_meta {
                    self.err("E-WPX268", "post_meta model has no query surface".to_string(), mspan, None);
                }
                Ty::Query { row: Box::new(inst), model: model.to_string() }
            }
            "find" => {
                self.arity_exact(args, 1, mspan);
                self.arg_int(args, 0);
                Ty::Nullable(Box::new(inst))
            }
            "find_or_fail" | "lock" => {
                self.arity_exact(args, 1, mspan);
                if method.name == "lock" && post_meta {
                    self.err("E-WPX268", "post_meta model has no lock surface".to_string(), mspan, None);
                }
                self.arg_int(args, 0);
                Ty::Result(Box::new(inst))
            }
            "refresh" => {
                self.arity_exact(args, 1, mspan);
                self.arg_int(args, 0);
                Ty::Result(Box::new(Ty::Void))
            }
            "create" => self.check_create(model, &info, args, mspan, call_span),
            "where" => {
                self.arity_exact(args, 1, mspan);
                if post_meta {
                    self.err("E-WPX268", "post_meta model has no query surface".to_string(), mspan, None);
                }
                if let Some(a) = args.first() {
                    self.check_predicate(a, model);
                }
                Ty::Query { row: Box::new(inst), model: model.to_string() }
            }
            "select" | "order" | "page" | "limit" => {
                for a in args { self.check_expr(a, None); }
                self.err("E-WPX230", "query method needs a query receiver (use all())".to_string(), mspan, None);
                Ty::Unknown
            }
            other => {
                for a in args { self.check_expr(a, None); }
                if info.methods.contains_key(other) {
                    self.err("E-WPX230", "instance method called on a type".to_string(), mspan, None);
                } else {
                    self.err("E-WPX230", format!("unknown model method `{}`", other), mspan, None);
                }
                Ty::Unknown
            }
        }
    }

    fn check_create(&mut self, model: &str, info: &ModelInfo, args: &[Expr], mspan: Span, call_span: Span) -> Ty {
        let inst = Ty::Instance(model.to_string());
        if args.len() != 1 {
            self.err("E-WPX260", "create takes one argument".to_string(), mspan, None);
            for a in args { self.check_expr(a, None); }
            return Ty::Result(Box::new(inst));
        }
        let arg = &args[0];
        if expr_contains_input(arg) {
            self.err("E-WPX212", "input() flowing directly into a model call".to_string(), arg.span(), Some("use validated()"));
        }
        if let Expr::Record { entries, .. } = arg {
            let mut seen: HashSet<String> = HashSet::new();
            for en in entries {
                let key = record_key_name(&en.key);
                if !seen.insert(key.clone()) {
                    self.err("E-WPX262", "duplicate record key".to_string(), en.span, None);
                    continue;
                }
                match info.fields.iter().find(|f| f.name == key) {
                    None => {
                        self.err("E-WPX230", format!("unknown create key `{}`", key), en.span, None);
                        self.check_expr(&en.value, None);
                    }
                    Some(f) if f.primary || f.has_auto => {
                        self.err("E-WPX230", format!("key `{}` is not writable by create", key), en.span, None);
                        self.check_expr(&en.value, None);
                    }
                    Some(f) => {
                        let fty = f.ty.clone();
                        let t = self.check_expr(&en.value, Some(&fty));
                        self.check_expected(&t, &fty, en.value.span());
                    }
                }
            }
            let _ = call_span;
            return Ty::Result(Box::new(inst));
        }
        let at = self.check_expr(arg, None);
        match &at {
            Ty::Record(fields) => {
                for (k, t) in fields {
                    match info.fields.iter().find(|f| &f.name == k) {
                        None => self.err("E-WPX230", format!("unknown create key `{}`", k), arg.span(), None),
                        Some(f) if f.primary || f.has_auto => self.err("E-WPX230", format!("key `{}` is not writable by create", k), arg.span(), None),
                        Some(f) => self.check_expected(t, &f.ty.clone(), arg.span()),
                    }
                }
            }
            Ty::Unknown => {}
            _ => {
                self.err("E-WPX230", "create expects a record".to_string(), arg.span(), None);
            }
        }
        Ty::Result(Box::new(inst))
    }

    fn field_ty_of_model(&self, model: &str, field: &str) -> Option<Ty> {
        self.tables.models.get(model).and_then(|m| m.fields.iter().find(|f| f.name == field)).map(|f| f.ty.clone())
    }

    fn field_ref_of(&self, expr: &Expr, model: &str) -> Option<Ty> {
        if let Expr::Member { target, name, .. } = expr {
            if let Expr::Ident(tid) = &**target {
                if tid.name == model {
                    return self.field_ty_of_model(model, &name.name);
                }
            }
        }
        None
    }

    fn check_field_ref_arg(&mut self, expr: &Expr, model: &str) -> Option<(String, Ty)> {
        if let Expr::Member { target, name, span } = expr {
            if let Expr::Ident(tid) = &**target {
                if tid.name == model {
                    return match self.field_ty_of_model(model, &name.name) {
                        Some(t) => Some((name.name.clone(), t)),
                        None => {
                            self.err("E-WPX230", format!("unknown field `{}`", name.name), *span, None);
                            None
                        }
                    };
                }
            }
        }
        self.check_expr(expr, None);
        self.err("E-WPX230", "expected a field reference".to_string(), expr.span(), None);
        None
    }

    fn check_predicate(&mut self, expr: &Expr, model: &str) {
        match expr {
            Expr::Binary { op, lhs, rhs, span } if matches!(op, BinOp::And | BinOp::Or) => {
                self.check_predicate(lhs, model);
                self.check_predicate(rhs, model);
                let _ = span;
            }
            Expr::Binary { op, lhs, rhs, span } if matches!(op, BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge) => {
                match self.field_ref_of(lhs, model) {
                    Some(ft) => {
                        let rt = self.check_expr(rhs, None);
                        self.ensure_value(&rt, rhs.span());
                        let ordering = matches!(op, BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge);
                        let ok = if ordering {
                            ordering_defined(&ft, &rt) || is_assignable(&rt, &ft)
                        } else {
                            equality_defined(&ft, &rt) || is_assignable(&rt, &ft)
                        };
                        if !ok && !rt.is_unknown() {
                            self.err("E-WPX230", "predicate operand type mismatch".to_string(), *span, None);
                        }
                    }
                    None => {
                        if let Expr::Member { target, .. } = &**lhs {
                            if let Expr::Ident(tid) = &**target {
                                if tid.name == model {
                                    self.check_expr(lhs, None);
                                    self.check_expr(rhs, None);
                                    return;
                                }
                            }
                        }
                        self.check_expr(lhs, None);
                        self.check_expr(rhs, None);
                        self.err("E-WPX230", "where expects a predicate over model fields".to_string(), *span, Some("use a field comparison like Student.status == \"active\""));
                    }
                }
            }
            Expr::Unary { expr: inner, .. } => {
                self.check_expr(inner, None);
                self.err("E-WPX230", "!pred is not a predicate form".to_string(), expr.span(), None);
            }
            _ => {
                self.check_expr(expr, None);
                self.err("E-WPX230", "where expects a predicate over model fields".to_string(), expr.span(), Some("use a field comparison like Student.status == \"active\""));
            }
        }
    }

    fn check_query_method(&mut self, row: Ty, model: &str, method: &Ident, args: &[Expr], mspan: Span, call_span: Span) -> Ty {
        let cur_q = Ty::Query { row: Box::new(row.clone()), model: model.to_string() };
        match method.name.as_str() {
            "where" => {
                self.arity_exact(args, 1, mspan);
                if let Some(a) = args.first() {
                    self.check_predicate(a, model);
                }
                cur_q
            }
            "select" => {
                if args.is_empty() {
                    self.err("E-WPX260", "select needs at least one field".to_string(), mspan, None);
                    return cur_q;
                }
                let mut fields: Vec<(String, Ty)> = Vec::new();
                let mut seen: HashSet<String> = HashSet::new();
                for a in args {
                    if let Some((fname, fty)) = self.check_field_ref_arg(a, model) {
                        if !seen.insert(fname.clone()) {
                            self.err("E-WPX262", "duplicate selected field".to_string(), a.span(), None);
                            continue;
                        }
                        fields.push((fname, fty));
                    }
                }
                let _ = call_span;
                Ty::Query { row: Box::new(Ty::Record(fields)), model: model.to_string() }
            }
            "order" => {
                self.arity_exact(args, 2, mspan);
                if let Some(a) = args.first() {
                    self.check_field_ref_arg(a, model);
                }
                if let Some(a) = args.get(1) {
                    let t = self.check_expr(a, None);
                    if !matches!(t, Ty::Direction) && !t.is_unknown() {
                        self.err("E-WPX230", "order direction must be Order.asc or Order.desc".to_string(), a.span(), None);
                    }
                }
                cur_q
            }
            "page" => {
                self.arity_exact(args, 2, mspan);
                self.arg_int(args, 0);
                self.arg_int(args, 1);
                cur_q
            }
            "limit" => {
                self.arity_exact(args, 1, mspan);
                self.arg_int(args, 0);
                cur_q
            }
            _ => {
                for a in args { self.check_expr(a, None); }
                self.err("E-WPX230", format!("unknown query method `{}`", method.name), mspan, None);
                Ty::Unknown
            }
        }
    }

    fn check_core_method(&mut self, recv: &Ty, method: &Ident, args: &[Expr], mspan: Span) -> Ty {
        match recv {
            Ty::Str | Ty::Email => match method.name.as_str() {
                "length" => { self.arity_exact(args, 0, mspan); Ty::Int }
                "trim" | "lower" | "upper" => { self.arity_exact(args, 0, mspan); Ty::Str }
                "slice" => {
                    self.arity_exact(args, 2, mspan);
                    self.arg_int(args, 0);
                    self.arg_int(args, 1);
                    Ty::Str
                }
                "contains" | "starts_with" => {
                    self.arity_exact(args, 1, mspan);
                    if let Some(a) = args.first() { self.check_arg(a, &Ty::Str); }
                    Ty::Bool
                }
                "split" => {
                    self.arity_exact(args, 1, mspan);
                    if let Some(a) = args.first() { self.check_arg(a, &Ty::Str); }
                    Ty::List(Box::new(Ty::Str))
                }
                _ => {
                    for a in args { self.check_expr(a, None); }
                    self.err("E-WPX230", format!("unknown method `{}`", method.name), mspan, None);
                    Ty::Unknown
                }
            },
            Ty::List(elem) => {
                let elem = (**elem).clone();
                match method.name.as_str() {
                    "length" => { self.arity_exact(args, 0, mspan); Ty::Int }
                    "get" => {
                        self.arity_exact(args, 1, mspan);
                        self.arg_int(args, 0);
                        Ty::Nullable(Box::new(elem))
                    }
                    "contains" => {
                        self.arity_exact(args, 1, mspan);
                        if let Some(a) = args.first() { self.check_arg(a, &elem.clone()); }
                        Ty::Bool
                    }
                    "push" => {
                        self.arity_exact(args, 1, mspan);
                        if let Some(a) = args.first() { self.check_arg(a, &elem.clone()); }
                        Ty::Void
                    }
                    _ => {
                        for a in args { self.check_expr(a, None); }
                        self.err("E-WPX230", format!("unknown method `{}`", method.name), mspan, None);
                        Ty::Unknown
                    }
                }
            }
            Ty::Map(k, v) => {
                let (k, v) = ((**k).clone(), (**v).clone());
                match method.name.as_str() {
                    "get" => {
                        self.arity_exact(args, 1, mspan);
                        if let Some(a) = args.first() { self.check_arg(a, &k.clone()); }
                        Ty::Nullable(Box::new(v))
                    }
                    "has" => {
                        self.arity_exact(args, 1, mspan);
                        if let Some(a) = args.first() { self.check_arg(a, &k.clone()); }
                        Ty::Bool
                    }
                    "keys" => { self.arity_exact(args, 0, mspan); Ty::List(Box::new(k)) }
                    "values" => { self.arity_exact(args, 0, mspan); Ty::List(Box::new(v)) }
                    _ => {
                        for a in args { self.check_expr(a, None); }
                        self.err("E-WPX230", format!("unknown method `{}`", method.name), mspan, None);
                        Ty::Unknown
                    }
                }
            }
            Ty::Int => {
                if method.name == "to_string" {
                    self.arity_exact(args, 0, mspan);
                    Ty::Str
                } else {
                    for a in args { self.check_expr(a, None); }
                    self.err("E-WPX230", format!("unknown method `{}`", method.name), mspan, None);
                    Ty::Unknown
                }
            }
            _ => {
                for a in args { self.check_expr(a, None); }
                self.err("E-WPX230", format!("unknown method `{}`", method.name), mspan, None);
                Ty::Unknown
            }
        }
    }

    fn check_match_expr(&mut self, subject: &Expr, arms: &[MatchArm], expected: Option<&Ty>, span: Span) -> Ty {
        let subj = self.check_expr(subject, None);
        let (inner, was_nullable) = subj.strip_nullable();
        let matchable = matches!(inner, Ty::Int | Ty::Str | Ty::Bool | Ty::Email | Ty::Result(_) | Ty::Unknown)
            || matches!(subj, Ty::Unknown);
        if !matchable {
            self.err("E-WPX230", "subject is not matchable".to_string(), subject.span(), None);
        }
        let mut has_wild = false;
        let mut has_true = false;
        let mut has_false = false;
        let mut has_success = false;
        let mut has_failure = false;
        for a in arms {
            match &a.pattern {
                Pattern::Wildcard { .. } => has_wild = true,
                Pattern::Literal(Literal::Bool(true)) => has_true = true,
                Pattern::Literal(Literal::Bool(false)) => has_false = true,
                Pattern::Success { .. } => has_success = true,
                Pattern::Failure { .. } => has_failure = true,
                _ => {}
            }
        }
        let bool_covered = matches!(inner, Ty::Bool) && has_true && has_false;
        let result_covered = matches!(inner, Ty::Result(_)) && has_success && has_failure;
        if !has_wild && !bool_covered && !result_covered {
            self.err("E-WPX233", "non-exhaustive match".to_string(), span, None);
        }
        if self.stmt_match_pos {
            for a in arms {
                self.check_match_arm(a, &inner, was_nullable, None);
            }
            return Ty::Void;
        }
        let is_deferred_null = |a: &MatchArm| matches!(a.value, Expr::Lit { value: Literal::Null, .. });
        let mut unified: Option<Ty> = expected.cloned();
        let defer = expected.is_none();
        let mut deferred: Vec<&MatchArm> = Vec::new();
        for a in arms {
            if defer && is_deferred_null(a) {
                deferred.push(a);
                continue;
            }
            let at = self.check_match_arm(a, &inner, was_nullable, unified.as_ref());
            match &unified {
                None => unified = Some(at),
                Some(u) => {
                    if expected.is_none() {
                        match unify(u, &at) {
                            Some(nu) => unified = Some(nu),
                            None => self.err("E-WPX230", "match arms have no unified type".to_string(), a.span, None),
                        }
                    } else {
                        self.check_expected(&at, u, a.value.span());
                    }
                }
            }
        }
        for a in deferred {
            let at = self.check_match_arm(a, &inner, was_nullable, unified.as_ref());
            if let Some(u) = &unified {
                match unify(u, &at) {
                    Some(nu) => unified = Some(nu),
                    None => self.err("E-WPX230", "match arms have no unified type".to_string(), a.span, None),
                }
            } else {
                unified = Some(at);
            }
        }
        unified.unwrap_or(Ty::Unknown)
    }

    fn check_match_arm(&mut self, arm: &MatchArm, subj_inner: &Ty, subj_nullable: bool, expected: Option<&Ty>) -> Ty {
        self.push_scope();
        match &arm.pattern {
            Pattern::Literal(lit) => {
                let lt = literal_ty(lit);
                if matches!(lit, Literal::Null) {
                    if !subj_nullable && !subj_inner.is_unknown() {
                        self.err("E-WPX230", "null pattern on a non-nullable subject".to_string(), arm.span, None);
                    }
                } else if !equality_defined(&lt, subj_inner) && !subj_inner.is_unknown() {
                    self.err("E-WPX230", "literal pattern does not match subject type".to_string(), arm.span, None);
                }
            }
            Pattern::Wildcard { .. } => {}
            Pattern::Success { payload, span } => {
                match subj_inner {
                    Ty::Result(inner_ty) => match payload {
                        ConstructorPayload::Bind(id) => {
                            if matches!(**inner_ty, Ty::Void) {
                                self.err("E-WPX230", "success(x) on Result<void>".to_string(), *span, None);
                            } else {
                                self.declare(&id.name.clone(), (**inner_ty).clone(), true);
                            }
                        }
                        ConstructorPayload::Discard { .. } => {}
                    },
                    Ty::Unknown => {}
                    _ => {
                        self.err("E-WPX230", "success pattern on a non-Result subject".to_string(), *span, None);
                    }
                }
            }
            Pattern::Failure { payload, span } => {
                match subj_inner {
                    Ty::Result(_) => match payload {
                        ConstructorPayload::Bind(id) => {
                            self.declare(&id.name.clone(), Ty::Record(vec![("code".to_string(), Ty::Str), ("message".to_string(), Ty::Str)]), true);
                        }
                        ConstructorPayload::Discard { .. } => {}
                    },
                    Ty::Unknown => {}
                    _ => {
                        self.err("E-WPX230", "failure pattern on a non-Result subject".to_string(), *span, None);
                    }
                }
            }
        }
        let vt = self.check_expr(&arm.value, expected);
        self.pop_scope();
        vt
    }

    fn renderable(t: &Ty) -> bool {
        matches!(t, Ty::Str | Ty::Email | Ty::Int | Ty::Decimal { .. } | Ty::DateTime | Ty::Unknown)
    }

    fn walk_template_body(&mut self, items: &[TemplateItem]) {
        let mut pending: Option<(Option<Ident>, Ty, Span)> = None;
        for item in items {
            match item {
                TemplateItem::TableOf { query, alias, span } => {
                    if let Some((_, _, pspan)) = pending.take() {
                        self.err("E-WPX229", "table of without columns".to_string(), pspan, None);
                    }
                    let qt = self.check_expr(query, None);
                    let row_ty = match &qt {
                        Ty::Query { row, .. } => (**row).clone(),
                        Ty::List(e) => (**e).clone(),
                        Ty::Unknown => Ty::Unknown,
                        Ty::Nullable(_) => {
                            self.err("E-WPX231", "nullable value used where a list is required".to_string(), query.span(), None);
                            Ty::Unknown
                        }
                        _ => {
                            self.err("E-WPX230", "table of needs a query or list".to_string(), query.span(), None);
                            Ty::Unknown
                        }
                    };
                    pending = Some((alias.clone(), row_ty, *span));
                }
                TemplateItem::Columns { items: citems, span } => {
                    match pending.take() {
                        None => {
                            self.err("E-WPX229", "columns without table of".to_string(), *span, None);
                            self.walk_template_body(citems);
                        }
                        Some((alias, row_ty, _)) => {
                            self.push_scope();
                            if let Some(a) = alias {
                                self.declare(&a.name.clone(), row_ty, true);
                            }
                            self.walk_template_body(citems);
                            self.pop_scope();
                        }
                    }
                }
                TemplateItem::Element { args, body, .. } => {
                    match args {
                        ElementArgs::Attrs(attrs) => {
                            for a in attrs {
                                let t = self.check_expr(&a.value, None);
                                if !Self::renderable(&t) {
                                    self.err("E-WPX230", "attribute value is not renderable".to_string(), a.value.span(), None);
                                }
                            }
                        }
                        ElementArgs::Expr(ex) => {
                            let t = self.check_expr(ex, None);
                            if !Self::renderable(&t) {
                                self.err("E-WPX230", "attribute value is not renderable".to_string(), ex.span(), None);
                            }
                        }
                        ElementArgs::None => {}
                    }
                    if let Some(b) = body {
                        self.walk_template_body(b);
                    }
                }
                TemplateItem::Output(e) => {
                    let t = self.check_expr(e, None);
                    if !Self::renderable(&t) {
                        self.err("E-WPX230", "template output is not renderable".to_string(), e.span(), None);
                    }
                }
                TemplateItem::UnsafePhp { .. } => {}
                TemplateItem::Return { value, .. } => {
                    if let Some(v) = value {
                        self.check_expr(v, None);
                    }
                }
            }
        }
        if let Some((_, _, pspan)) = pending {
            self.err("E-WPX229", "table of without columns".to_string(), pspan, None);
        }
    }
}

fn record_key_name(k: &RecordKey) -> String {
    match k {
        RecordKey::Ident(s) | RecordKey::Keyword(s) | RecordKey::Str(s) => s.clone(),
    }
}

fn const_zero_expr(e: &Expr) -> bool {
    match e {
        Expr::Lit { value: Literal::Int(0), .. } => true,
        Expr::Call { target, args, .. } => {
            if let Expr::Ident(i) = &**target {
                if i.name == "decimal" {
                    if let Some(Expr::Lit { value: Literal::Str(s), .. }) = args.first() {
                        return decimal_literal_is_zero(s);
                    }
                }
            }
            false
        }
        _ => false,
    }
}

pub fn ast_to_ty(t: &Type, visible: &HashSet<String>) -> Ty {
    let base = match &t.base {
        TypeBase::Decimal { scale, .. } => Ty::Decimal { scale: Some(*scale) },
        TypeBase::Named { name, args } => match name.as_str() {
            "int" => Ty::Int,
            "string" => Ty::Str,
            "bool" => Ty::Bool,
            "email" => Ty::Email,
            "datetime" => Ty::DateTime,
            "void" => Ty::Void,
            "decimal" => Ty::Decimal { scale: None },
            "list" => {
                if args.len() == 1 {
                    Ty::List(Box::new(ast_to_ty(&args[0], visible)))
                } else {
                    Ty::Unknown
                }
            }
            "map" => {
                if args.len() == 2 {
                    Ty::Map(Box::new(ast_to_ty(&args[0], visible)), Box::new(ast_to_ty(&args[1], visible)))
                } else {
                    Ty::Unknown
                }
            }
            "Result" => {
                if args.len() == 1 {
                    Ty::Result(Box::new(ast_to_ty(&args[0], visible)))
                } else {
                    Ty::Unknown
                }
            }
            "Query" => {
                if args.len() == 1 {
                    let row = ast_to_ty(&args[0], visible);
                    let model = match &row {
                        Ty::Instance(n) => n.clone(),
                        _ => String::new(),
                    };
                    Ty::Query { row: Box::new(row), model }
                } else {
                    Ty::Unknown
                }
            }
            other => {
                if args.is_empty() && visible.contains(other) {
                    Ty::Instance(other.to_string())
                } else {
                    Ty::Unknown
                }
            }
        },
    };
    if t.nullable_count > 0 && !matches!(base, Ty::Null | Ty::Unknown) {
        Ty::Nullable(Box::new(base))
    } else {
        base
    }
}

fn expr_contains_input(e: &Expr) -> bool {
    match e {
        Expr::Call { target, args, .. } => {
            if matches!(&**target, Expr::Ident(i) if i.name == "input") {
                return true;
            }
            expr_contains_input(target) || args.iter().any(expr_contains_input)
        }
        Expr::Unary { expr, .. } => expr_contains_input(expr),
        Expr::Binary { lhs, rhs, .. } | Expr::Coalesce { lhs, rhs, .. } => expr_contains_input(lhs) || expr_contains_input(rhs),
        Expr::Member { target, .. } => expr_contains_input(target),
        Expr::Index { target, index, .. } => expr_contains_input(target) || expr_contains_input(index),
        Expr::Try { expr, .. } => expr_contains_input(expr),
        Expr::List { items, .. } => items.iter().any(expr_contains_input),
        Expr::Record { entries, .. } => entries.iter().any(|en| expr_contains_input(&en.value)),
        Expr::Match { subject, arms, .. } => {
            expr_contains_input(subject) || arms.iter().any(|a| expr_contains_input(&a.value))
        }
        Expr::Template { items, .. } => items.iter().any(|it| match it {
            TemplateItem::Output(e) => expr_contains_input(e),
            TemplateItem::Element { args, body, .. } => {
                let in_args = match args {
                    ElementArgs::Attrs(attrs) => attrs.iter().any(|a| expr_contains_input(&a.value)),
                    ElementArgs::Expr(ex) => expr_contains_input(ex),
                    ElementArgs::None => false,
                };
                in_args || body.as_ref().map(|b| b.iter().any(|x| matches!(x, TemplateItem::Output(e) if expr_contains_input(e)))).unwrap_or(false)
            }
            TemplateItem::TableOf { query, .. } => expr_contains_input(query),
            TemplateItem::Columns { items: citems, .. } => citems.iter().any(|x| matches!(x, TemplateItem::Output(e) if expr_contains_input(e))),
            TemplateItem::Return { value, .. } => value.as_ref().map(expr_contains_input).unwrap_or(false),
            TemplateItem::UnsafePhp { .. } => false,
        }),
        Expr::Block(b) => b.statements.iter().any(stmt_contains_input),
        _ => false,
    }
}

fn stmt_contains_input(s: &Statement) -> bool {
    match s {
        Statement::Let { value, .. } | Statement::Const { value, .. } => expr_contains_input(value),
        Statement::Assign { target, value, .. } => expr_contains_input(target) || expr_contains_input(value),
        Statement::Return { value, .. } => value.as_ref().map(expr_contains_input).unwrap_or(false),
        Statement::If { condition, then_block, else_ifs, else_block, .. } => {
            expr_contains_input(condition)
                || then_block.statements.iter().any(stmt_contains_input)
                || else_ifs.iter().any(|(c, b)| expr_contains_input(c) || b.statements.iter().any(stmt_contains_input))
                || else_block.as_ref().map(|b| b.statements.iter().any(stmt_contains_input)).unwrap_or(false)
        }
        Statement::For { iterable, body, .. } => expr_contains_input(iterable) || body.statements.iter().any(stmt_contains_input),
        Statement::While { condition, body, .. } => expr_contains_input(condition) || body.statements.iter().any(stmt_contains_input),
        Statement::Transaction { body, .. } => body.statements.iter().any(stmt_contains_input),
        Statement::Expr { expr, .. } => expr_contains_input(expr),
        _ => false,
    }
}
