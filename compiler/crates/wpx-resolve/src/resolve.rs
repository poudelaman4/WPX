use std::collections::{HashMap, HashSet};

use wpx_ast::*;
use wpx_diagnostics::{Diagnostic, Phase, Severity};
use wpx_parser::Parser;

use crate::semantic::{check_file, PackageTable, SymbolInfo};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackageKind {
    App,
    Library,
}

#[derive(Clone, Debug)]
pub struct SourceFile {
    pub path: String,
    pub source: String,
}

#[derive(Clone, Debug)]
pub struct PackageInput {
    pub id: String,
    /// Package slug used for the emitted PHP namespace (2.4 §3.5). For the app
    /// package this is informational; generation uses the header slug. Library
    /// packages use their manifest slug, independent of the import id.
    pub slug: String,
    pub kind: PackageKind,
    pub entry: String,
    pub files: Vec<SourceFile>,
    /// Root-app-only strict capability checking (3.4 §4.3): unknown
    /// capabilities are errors. Always false for libraries.
    pub strict_capabilities: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistrationKind {
    Endpoint,
    Hook,
    Filter,
    PostType,
    Taxonomy,
    AdminPage,
    Block,
}

#[derive(Clone, Debug)]
pub struct Registration {
    pub package_id: String,
    pub path: String,
    pub decl_index: usize,
    pub kind: RegistrationKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct ResolvedFile {
    pub package_id: String,
    pub path: String,
    pub unit: CompilationUnit,
}

#[derive(Clone, Debug)]
pub struct ResolvedProject {
    pub files: Vec<ResolvedFile>,
    pub registrations: Vec<Registration>,
    pub diagnostics: Vec<Diagnostic>,
    /// package id → manifest slug (2.4 §3.5), used for emitted PHP namespaces.
    pub package_slugs: HashMap<String, String>,
}

#[derive(Clone)]
struct ParsedFile {
    pkg_idx: usize,
    file_id: u32,
    unit: CompilationUnit,
}

#[derive(Clone)]
struct Edge {
    from: (usize, String),
    to: (usize, String),
    named: bool,
    span: Span,
    names: Vec<ImportName>,
}

fn err_diag(code: &str, msg: impl Into<String>, span: Span, hint: Option<String>, phase: Phase) -> Diagnostic {
    Diagnostic { severity: Severity::Error, code: code.to_string(), message: msg.into(), spans: vec![span], hint, phase }
}

fn warn_diag(code: &str, msg: impl Into<String>, span: Span, hint: Option<String>) -> Diagnostic {
    Diagnostic { severity: Severity::Warning, code: code.to_string(), message: msg.into(), spans: vec![span], hint, phase: Phase::Resolve }
}

pub fn imports_of(unit: &CompilationUnit) -> Vec<ImportDecl> {
    match unit {
        CompilationUnit::App(a) => {
            let mut v = a.imports.clone();
            v.extend(a.plugin.imports.iter().cloned());
            v
        }
        CompilationUnit::Module(m) => m.imports.clone(),
    }
}

pub fn decls_of(unit: &CompilationUnit) -> Vec<TopDecl> {
    match unit {
        CompilationUnit::App(a) => a.plugin.decls.clone(),
        CompilationUnit::Module(m) => m.decls.clone(),
    }
}

pub fn decl_span(d: &TopDecl) -> Span {
    match d {
        TopDecl::ModuleBinding(b) => b.span,
        TopDecl::Fn(f) => f.span,
        TopDecl::Class(c) => c.span,
        TopDecl::Model(m) => m.span,
        TopDecl::PostType(p) => p.span,
        TopDecl::Taxonomy(t) => t.span,
        TopDecl::Endpoint(e) => e.span,
        TopDecl::Hook(h) => h.span,
        TopDecl::Filter(f) => f.span,
        TopDecl::AdminPage(a) => a.span,
        TopDecl::Block(b) => b.span,
        TopDecl::Component(c) => c.span,
    }
}

pub fn decl_public(d: &TopDecl) -> bool {
    match d {
        TopDecl::ModuleBinding(b) => b.public,
        TopDecl::Fn(f) => f.public,
        TopDecl::Class(c) => c.public,
        TopDecl::Model(m) => m.public,
        TopDecl::PostType(p) => p.public,
        TopDecl::Taxonomy(t) => t.public,
        TopDecl::Endpoint(e) => e.public,
        TopDecl::Hook(h) => h.public,
        TopDecl::Filter(f) => f.public,
        TopDecl::AdminPage(a) => a.public,
        TopDecl::Block(b) => b.public,
        TopDecl::Component(c) => c.public,
    }
}

pub fn registrable_kind(d: &TopDecl) -> Option<RegistrationKind> {
    match d {
        TopDecl::Endpoint(_) => Some(RegistrationKind::Endpoint),
        TopDecl::Hook(_) => Some(RegistrationKind::Hook),
        TopDecl::Filter(_) => Some(RegistrationKind::Filter),
        TopDecl::PostType(_) => Some(RegistrationKind::PostType),
        TopDecl::Taxonomy(_) => Some(RegistrationKind::Taxonomy),
        TopDecl::AdminPage(_) => Some(RegistrationKind::AdminPage),
        TopDecl::Block(_) => Some(RegistrationKind::Block),
        _ => None,
    }
}

pub fn method_str(m: HttpMethod) -> &'static str {
    match m {
        HttpMethod::Get => "GET",
        HttpMethod::Head => "HEAD",
        HttpMethod::Post => "POST",
        HttpMethod::Put => "PUT",
        HttpMethod::Patch => "PATCH",
        HttpMethod::Delete => "DELETE",
    }
}

fn import_span(imp: &ImportDecl) -> Span {
    match imp {
        ImportDecl::Bare { span, .. } => *span,
        ImportDecl::Named { span, .. } => *span,
    }
}

fn is_local_source(source: &str) -> bool {
    source.ends_with(".wpx") || source.starts_with("./") || source.starts_with("../")
}

fn normalize_join(from_path: &str, source: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(idx) = from_path.rfind('/') {
        for seg in from_path[..idx].split('/') {
            if !seg.is_empty() && seg != "." {
                parts.push(seg.to_string());
            }
        }
    }
    for seg in source.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                if matches!(parts.last().map(|s| s.as_str()), Some("..")) || parts.is_empty() {
                    parts.push("..".to_string());
                } else {
                    parts.pop();
                }
            }
            other => parts.push(other.to_string()),
        }
    }
    parts.join("/")
}

struct Ctx {
    packages: Vec<PackageInput>,
    parsed: Vec<ParsedFile>,
    index: HashMap<(usize, String), usize>,
    pkg_by_id: HashMap<String, usize>,
    diags: Vec<Diagnostic>,
    edges: Vec<Edge>,
    visited: HashSet<(usize, String)>,
    stack: Vec<(usize, String)>,
    order: Vec<(usize, String)>,
}

impl Ctx {
    fn file_idx(&self, key: &(usize, String)) -> Option<usize> {
        self.index.get(key).copied()
    }

    fn visit(&mut self, key: (usize, String)) {
        if self.visited.contains(&key) {
            return;
        }
        let Some(fi) = self.file_idx(&key) else { return };
        self.stack.push(key.clone());
        let imports = imports_of(&self.parsed[fi].unit.clone());
        let from_path = key.1.clone();
        let from_pkg = key.0;
        for imp in &imports {
            let (source, named, names) = match imp {
                ImportDecl::Bare { source, .. } => (source.clone(), false, Vec::new()),
                ImportDecl::Named { names, source, .. } => (source.clone(), true, names.clone()),
            };
            let span = import_span(imp);
            let target: Option<(usize, String)> = if is_local_source(&source) {
                let target_path = normalize_join(&from_path, &source);
                let cand = (from_pkg, target_path);
                if self.file_idx(&cand).is_some() {
                    Some(cand)
                } else {
                    self.diags.push(err_diag("E-WPX242", format!("unresolved import `{}`", source), span, None, Phase::Resolve));
                    None
                }
            } else if !named {
                self.diags.push(err_diag("E-WPX242", format!("bare package import `{}`", source), span, Some("libraries cannot register; use a named import".to_string()), Phase::Resolve));
                None
            } else {
                match self.pkg_by_id.get(&source).copied() {
                    Some(tp) => {
                        let entry = self.packages[tp].entry.clone();
                        let cand = (tp, entry);
                        if self.file_idx(&cand).is_some() {
                            Some(cand)
                        } else {
                            self.diags.push(err_diag("E-WPX242", format!("package `{}` has no entry file", source), span, None, Phase::Resolve));
                            None
                        }
                    }
                    None => {
                        self.diags.push(err_diag("E-WPX242", format!("unresolved package `{}`", source), span, None, Phase::Resolve));
                        None
                    }
                }
            };
            if let Some(to) = target {
                if self.stack.contains(&to) {
                    self.diags.push(err_diag("E-WPX240", "circular import".to_string(), span, None, Phase::Resolve));
                    continue;
                }
                self.edges.push(Edge { from: key.clone(), to: to.clone(), named, span, names });
                if !self.visited.contains(&to) {
                    self.visit(to);
                }
            }
        }
        self.stack.pop();
        self.visited.insert(key.clone());
        self.order.push(key);
    }
}

pub fn resolve_project(app_package_id: &str, packages: &[PackageInput]) -> Result<ResolvedProject, Vec<Diagnostic>> {
    let mut ctx = Ctx {
        packages: packages.to_vec(),
        parsed: Vec::new(),
        index: HashMap::new(),
        pkg_by_id: HashMap::new(),
        diags: Vec::new(),
        edges: Vec::new(),
        visited: HashSet::new(),
        stack: Vec::new(),
        order: Vec::new(),
    };
    for (i, p) in packages.iter().enumerate() {
        ctx.pkg_by_id.insert(p.id.clone(), i);
    }
    let Some(&app_pkg) = ctx.pkg_by_id.get(app_package_id) else {
        let sp = Span::new(0, 0, 0);
        return Err(vec![err_diag("E-WPX242", format!("unknown app package `{}`", app_package_id), sp, None, Phase::Resolve)]);
    };

    let mut next_file_id: u32 = 1;
    let mut parse_diags: Vec<Diagnostic> = Vec::new();
    for (pkg_idx, pkg) in packages.iter().enumerate() {
        for f in &pkg.files {
            let fid = next_file_id;
            next_file_id += 1;
            match Parser::parse(&f.source, fid) {
                Ok(unit) => {
                    let idx = ctx.parsed.len();
                    ctx.index.insert((pkg_idx, f.path.clone()), idx);
                    ctx.parsed.push(ParsedFile { pkg_idx, file_id: fid, unit });
                }
                Err(mut ds) => {
                    parse_diags.append(&mut ds);
                    let idx = ctx.parsed.len();
                    ctx.index.insert((pkg_idx, f.path.clone()), idx);
                    ctx.parsed.push(ParsedFile { pkg_idx, file_id: fid, unit: CompilationUnit::Module(ModuleFile { imports: vec![], decls: vec![], span: Span::new(fid, 0, 0) }) });
                }
            }
        }
    }
    if !parse_diags.is_empty() {
        return Err(parse_diags);
    }

    let entry_path = ctx.packages[app_pkg].entry.clone();
    let entry_key = (app_pkg, entry_path.clone());
    if ctx.file_idx(&entry_key).is_none() {
        let sp = Span::new(0, 0, 0);
        return Err(vec![err_diag("E-WPX242", format!("entry file `{}` not found", entry_path), sp, None, Phase::Resolve)]);
    }
    ctx.visit(entry_key.clone());

    let visited_packages: HashSet<usize> = ctx.visited.iter().map(|k| k.0).collect();

    for (pkg_idx, pkg) in ctx.packages.iter().enumerate() {
        if !visited_packages.contains(&pkg_idx) {
            continue;
        }
        for f in &pkg.files {
            let key = (pkg_idx, f.path.clone());
            if !ctx.visited.contains(&key) {
                if let Some(fi) = ctx.file_idx(&key) {
                    let fid = ctx.parsed[fi].file_id;
                    ctx.diags.push(warn_diag("E-WPX249", format!("file `{}` is unreachable from entry", f.path), Span::new(fid, 0, 0), None));
                }
            }
        }
    }

    if let Some(fi) = ctx.file_idx(&entry_key) {
        if matches!(ctx.parsed[fi].unit, CompilationUnit::Module(_)) {
            let fid = ctx.parsed[fi].file_id;
            ctx.diags.push(err_diag("E-WPX246", "app entry must contain exactly one plugin", Span::new(fid, 0, 0), None, Phase::Resolve));
        }
    }
    for pkg_idx in &visited_packages {
        let pkg = &ctx.packages[*pkg_idx];
        if pkg.kind == PackageKind::Library {
            let entry = ( *pkg_idx, pkg.entry.clone());
            if let Some(fi) = ctx.file_idx(&entry) {
                if let CompilationUnit::App(a) = &ctx.parsed[fi].unit {
                    ctx.diags.push(err_diag("E-WPX250", "library must not contain plugin/header", a.plugin.span, None, Phase::Resolve));
                }
            }
        }
    }

    let mut tables: HashMap<usize, PackageTable> = HashMap::new();
    for pkg_idx in &visited_packages {
        let mut table = PackageTable::default();
        for key in &ctx.order {
            if key.0 != *pkg_idx {
                continue;
            }
            let Some(fi) = ctx.file_idx(key) else { continue };
            for d in decls_of(&ctx.parsed[fi].unit.clone()) {
                let name = symbol_name(&d);
                let Some(name) = name else { continue };
                let sp = decl_span(&d);
                if table.symbols.contains_key(name) {
                    let first = table.symbols[name].span;
                    ctx.diags.push(Diagnostic { severity: Severity::Error, code: "E-WPX241".to_string(), message: format!("duplicate symbol `{}` in package", name), spans: vec![sp, first], hint: None, phase: Phase::Resolve });
                    continue;
                }
                table.symbols.insert(name.to_string(), SymbolInfo::from_decl(&d));
            }
        }
        tables.insert(*pkg_idx, table);
    }

    let edges_snapshot = ctx.edges.clone();
    for edge in &edges_snapshot {
        if edge.named {
            let Some(tfi) = ctx.file_idx(&edge.to) else { continue };
            let target_decls = decls_of(&ctx.parsed[tfi].unit.clone());
            if target_decls.iter().any(|d| registrable_kind(d).is_some()) {
                ctx.diags.push(warn_diag("E-WPX248", "named import of a file that declares registrable constructs", edge.span, Some("import it without braces to register them".to_string())));
            }
            let Some(table) = tables.get(&edge.to.0) else { continue };
            for n in &edge.names {
                let nm = n.name.name.as_str();
                match table.symbols.get(nm) {
                    None => {
                        ctx.diags.push(err_diag("E-WPX242", format!("unresolved import symbol `{}`", nm), edge.span, None, Phase::Resolve));
                    }
                    Some(sym) => {
                        if edge.to.0 != edge.from.0 && !sym.public {
                            ctx.diags.push(err_diag("E-WPX245", format!("symbol `{}` is not pub", nm), edge.span, None, Phase::Resolve));
                        }
                    }
                }
            }
        }
    }

    let mut labels_by_file: HashMap<(usize, String), Vec<(String, Span)>> = HashMap::new();
    for edge in &edges_snapshot {
        if edge.named {
            for n in &edge.names {
                let label = n.alias.as_ref().map(|a| a.name.clone()).unwrap_or_else(|| n.name.name.clone());
                labels_by_file.entry(edge.from.clone()).or_default().push((label, edge.span));
            }
        }
    }
    for (key, labels) in &labels_by_file {
        let mut seen: HashMap<String, Span> = HashMap::new();
        for (label, span) in labels {
            if let Some(first) = seen.get(label) {
                ctx.diags.push(Diagnostic { severity: Severity::Error, code: "E-WPX241".to_string(), message: format!("ambiguous import `{}`", label), spans: vec![*span, *first], hint: Some("use an alias with `as`".to_string()), phase: Phase::Resolve });
            } else {
                seen.insert(label.clone(), *span);
            }
        }
        let _ = key;
    }

    for pkg_idx in &visited_packages {
        if ctx.packages[*pkg_idx].kind != PackageKind::Library {
            continue;
        }
        for key in &ctx.order {
            if key.0 != *pkg_idx { continue; }
            let Some(fi) = ctx.file_idx(key) else { continue };
            for d in decls_of(&ctx.parsed[fi].unit.clone()) {
                if registrable_kind(&d).is_some() {
                    ctx.diags.push(err_diag("E-WPX250", "library must not contain registrable constructs", decl_span(&d), None, Phase::Resolve));
                }
                if let TopDecl::Model(m) = &d {
                    let has_post_meta = m.members.iter().any(|mm| matches!(mm, ModelMember::Storage { kind: StorageKind::PostMeta, .. }));
                    if has_post_meta {
                        ctx.diags.push(err_diag("E-WPX250", "library model must use storage: table", m.span, None, Phase::Resolve));
                    }
                }
            }
        }
    }

    for key in &ctx.order.clone() {
        let pkg = &ctx.packages[key.0];
        if pkg.kind != PackageKind::Library {
            continue;
        }
        let Some(fi) = ctx.file_idx(key) else { continue };
        let mut found: Vec<(String, Span)> = Vec::new();
        for d in decls_of(&ctx.parsed[fi].unit.clone()) {
            collect_unsafe_decl(&d, &mut found);
        }
        for (raw, span) in found {
            if LIBRARY_REGISTRATION_SITES.iter().any(|s| raw.contains(s)) {
                ctx.diags.push(warn_diag("E-WPX258", "library unsafe php may register public surface (heuristic scan)".to_string(), span, None));
            }
        }
    }

    let mut globals: HashMap<(String, String), Span> = HashMap::new();
    let mut add_global = |ctx_diags: &mut Vec<Diagnostic>, kind: &str, value: String, span: Span| {
        if value.is_empty() { return; }
        let k = (kind.to_string(), value.clone());
        if let Some(first) = globals.get(&k) {
            ctx_diags.push(Diagnostic { severity: Severity::Error, code: "E-WPX251".to_string(), message: format!("artifact-global name collision: {} `{}`", kind, value), spans: vec![span, *first], hint: None, phase: Phase::Resolve });
        } else {
            globals.insert(k, span);
        }
    };
    for key in &ctx.order.clone() {
        let Some(fi) = ctx.file_idx(key) else { continue };
        for d in decls_of(&ctx.parsed[fi].unit.clone()) {
            match &d {
                TopDecl::Model(m) => {
                    for mm in &m.members {
                        if let ModelMember::Table { name, span } = mm {
                            add_global(&mut ctx.diags, "table", name.clone(), *span);
                        }
                    }
                }
                TopDecl::PostType(p) => add_global(&mut ctx.diags, "postType", p.name.clone(), p.span),
                TopDecl::Taxonomy(t) => add_global(&mut ctx.diags, "taxonomy", t.slug.clone(), t.span),
                TopDecl::Block(b) => add_global(&mut ctx.diags, "block", b.name.clone(), b.span),
                TopDecl::AdminPage(a) => add_global(&mut ctx.diags, "admin", a.slug.clone(), a.span),
                TopDecl::Endpoint(e) => add_global(&mut ctx.diags, "route", format!("{} {}", method_str(e.method), e.path), e.span),
                _ => {}
            }
        }
    }

    let mut registered: HashSet<(usize, String)> = HashSet::new();
    registered.insert(entry_key.clone());
    let mut frontier = vec![entry_key.clone()];
    while let Some(cur) = frontier.pop() {
        for e in &ctx.edges {
            if e.from == cur && !e.named && registered.insert(e.to.clone()) {
                frontier.push(e.to.clone());
            }
        }
    }
    let mut registrations: Vec<Registration> = Vec::new();
    for key in &ctx.order {
        if !registered.contains(key) { continue; }
        let Some(fi) = ctx.file_idx(key) else { continue };
        for (i, d) in decls_of(&ctx.parsed[fi].unit.clone()).iter().enumerate() {
            if let Some(kind) = registrable_kind(d) {
                registrations.push(Registration { package_id: ctx.packages[key.0].id.clone(), path: key.1.clone(), decl_index: i, kind, span: decl_span(d) });
            }
        }
    }

    let mut post_type_slugs: HashSet<String> = HashSet::new();
    for key in &ctx.order {
        if let Some(fi) = ctx.file_idx(key) {
            for d in decls_of(&ctx.parsed[fi].unit.clone()) {
                if let TopDecl::PostType(p) = &d { post_type_slugs.insert(p.name.clone()); }
            }
        }
    }

    for key in ctx.order.clone() {
        let Some(fi) = ctx.file_idx(&key) else { continue };
        let parsed = ctx.parsed[fi].clone();
        let Some(table) = tables.get(&parsed.pkg_idx) else { continue };
        let mut file_import_labels: HashMap<String, bool> = HashMap::new();
        for e in &ctx.edges {
            if e.from == key && e.named {
                for n in &e.names {
                    let label = n.alias.as_ref().map(|a| a.name.clone()).unwrap_or_else(|| n.name.name.clone());
                    file_import_labels.insert(label, true);
                }
            }
        }
        let strict = packages[parsed.pkg_idx].strict_capabilities;
        let mut ds = check_file(&parsed.unit, table, &file_import_labels, key == entry_key, &post_type_slugs, strict);
        ctx.diags.append(&mut ds);
    }

    let order_index: HashMap<u32, usize> = ctx.order.iter().enumerate().map(|(i, k)| {
        let fi = ctx.index.get(k).copied().unwrap_or(0);
        (ctx.parsed[fi].file_id, i)
    }).collect();
    ctx.diags.sort_by(|a, b| {
        let fa = a.spans.first().map(|s| s.file_id).unwrap_or(0);
        let fb = b.spans.first().map(|s| s.file_id).unwrap_or(0);
        let oa = order_index.get(&fa).copied().unwrap_or(usize::MAX);
        let ob = order_index.get(&fb).copied().unwrap_or(usize::MAX);
        oa.cmp(&ob)
            .then_with(|| a.spans.first().map(|s| s.start).unwrap_or(0).cmp(&b.spans.first().map(|s| s.start).unwrap_or(0)))
            .then_with(|| a.code.cmp(&b.code))
    });

    let has_error = ctx.diags.iter().any(|d| d.severity == Severity::Error);
    if has_error {
        return Err(ctx.diags);
    }
    let files: Vec<ResolvedFile> = ctx.order.iter().map(|k| {
        let fi = ctx.index[k];
        ResolvedFile { package_id: ctx.packages[k.0].id.clone(), path: k.1.clone(), unit: ctx.parsed[fi].unit.clone() }
    }).collect();
    let package_slugs: HashMap<String, String> = ctx
        .packages
        .iter()
        .map(|p| (p.id.clone(), if p.slug.is_empty() { p.id.clone() } else { p.slug.clone() }))
        .collect();
    Ok(ResolvedProject { files, registrations, diagnostics: ctx.diags, package_slugs })
}

fn symbol_name(d: &TopDecl) -> Option<&str> {
    match d {
        TopDecl::ModuleBinding(b) => Some(b.name.name.as_str()),
        TopDecl::Fn(f) => Some(f.name.name.as_str()),
        TopDecl::Class(c) => Some(c.name.name.as_str()),
        TopDecl::Model(m) => Some(m.name.name.as_str()),
        TopDecl::Component(c) => Some(c.name.name.as_str()),
        _ => None,
    }
}

const LIBRARY_REGISTRATION_SITES: &[&str] = &[
    "register_rest_route",
    "add_action",
    "add_filter",
    "register_post_type",
    "register_block_type",
    "add_menu_page",
    "wp_schedule_event",
];

fn collect_unsafe_decl(d: &TopDecl, out: &mut Vec<(String, Span)>) {
    match d {
        TopDecl::ModuleBinding(b) => collect_unsafe_expr(&b.value, out),
        TopDecl::Fn(f) => collect_unsafe_stmts(&f.body.statements, out),
        TopDecl::Class(c) => {
            for m in &c.members {
                match m {
                    ClassMember::Field { default: Some(e), .. } => collect_unsafe_expr(e, out),
                    ClassMember::Fn(f) => collect_unsafe_stmts(&f.body.statements, out),
                    _ => {}
                }
            }
        }
        TopDecl::Model(m) => {
            for mm in &m.members {
                if let ModelMember::Fn(f) = mm {
                    collect_unsafe_stmts(&f.body.statements, out);
                }
            }
        }
        TopDecl::Endpoint(e) => {
            for item in &e.items {
                if let EndpointItem::Statement(s) = item {
                    collect_unsafe_stmts(std::slice::from_ref(s), out);
                }
            }
        }
        TopDecl::Hook(h) => collect_unsafe_stmts(&h.body.statements, out),
        TopDecl::Filter(f) => collect_unsafe_stmts(&f.body.statements, out),
        TopDecl::Taxonomy(_) => {}
        TopDecl::AdminPage(a) => {
            for item in &a.items {
                if let AdminItem::Content { items, .. } = item {
                    collect_unsafe_template(items, out);
                }
            }
        }
        TopDecl::Block(b) => {
            for item in &b.items {
                match item {
                    BlockItem::Render { body, .. } | BlockItem::Edit { body, .. } => {
                        collect_unsafe_stmts(&body.statements, out);
                    }
                    _ => {}
                }
            }
        }
        TopDecl::Component(c) => {
            collect_unsafe_stmts(&c.body.statements, out);
        }
        TopDecl::PostType(_) => {}
    }
}

fn collect_unsafe_stmts(stmts: &[Statement], out: &mut Vec<(String, Span)>) {
    for s in stmts {
        match s {
            Statement::UnsafePhp { raw, span } => out.push((raw.clone(), *span)),
            Statement::Let { value, .. } | Statement::Const { value, .. } => collect_unsafe_expr(value, out),
            Statement::Assign { target, value, .. } => {
                collect_unsafe_expr(target, out);
                collect_unsafe_expr(value, out);
            }
            Statement::Return { value, .. } => {
                if let Some(v) = value {
                    collect_unsafe_expr(v, out);
                }
            }
            Statement::If { condition, then_block, else_ifs, else_block, .. } => {
                collect_unsafe_expr(condition, out);
                collect_unsafe_stmts(&then_block.statements, out);
                for (c, b) in else_ifs {
                    collect_unsafe_expr(c, out);
                    collect_unsafe_stmts(&b.statements, out);
                }
                if let Some(b) = else_block {
                    collect_unsafe_stmts(&b.statements, out);
                }
            }
            Statement::For { iterable, body, .. } => {
                collect_unsafe_expr(iterable, out);
                collect_unsafe_stmts(&body.statements, out);
            }
            Statement::While { condition, body, .. } => {
                collect_unsafe_expr(condition, out);
                collect_unsafe_stmts(&body.statements, out);
            }
            Statement::Transaction { body, .. } => collect_unsafe_stmts(&body.statements, out),
            Statement::Expr { expr, .. } => collect_unsafe_expr(expr, out),
            Statement::Break { .. } | Statement::Continue { .. } => {}
        }
    }
}

fn collect_unsafe_expr(e: &Expr, out: &mut Vec<(String, Span)>) {
    match e {
        Expr::Block(b) => collect_unsafe_stmts(&b.statements, out),
        Expr::Match { subject, arms, .. } => {
            collect_unsafe_expr(subject, out);
            for a in arms {
                collect_unsafe_expr(&a.value, out);
            }
        }
        Expr::Template { items, .. } => collect_unsafe_template(items, out),
        Expr::Unary { expr, .. } => collect_unsafe_expr(expr, out),
        Expr::Binary { lhs, rhs, .. } | Expr::Coalesce { lhs, rhs, .. } => {
            collect_unsafe_expr(lhs, out);
            collect_unsafe_expr(rhs, out);
        }
        Expr::Member { target, .. } => collect_unsafe_expr(target, out),
        Expr::Index { target, index, .. } => {
            collect_unsafe_expr(target, out);
            collect_unsafe_expr(index, out);
        }
        Expr::Call { target, args, .. } => {
            collect_unsafe_expr(target, out);
            for a in args {
                collect_unsafe_expr(a, out);
            }
        }
        Expr::Try { expr, .. } => collect_unsafe_expr(expr, out),
        Expr::List { items, .. } => {
            for it in items {
                collect_unsafe_expr(it, out);
            }
        }
        Expr::Record { entries, .. } => {
            for en in entries {
                collect_unsafe_expr(&en.value, out);
            }
        }
        _ => {}
    }
}

fn collect_unsafe_template(items: &[TemplateItem], out: &mut Vec<(String, Span)>) {
    for item in items {
        match item {
            TemplateItem::UnsafePhp { raw, span } => out.push((raw.clone(), *span)),
            TemplateItem::Output(e) => collect_unsafe_expr(e, out),
            TemplateItem::Element { args, body, .. } => {
                match args {
                    ElementArgs::Attrs(attrs) => {
                        for a in attrs {
                            collect_unsafe_expr(&a.value, out);
                        }
                    }
                    ElementArgs::Expr(ex) => collect_unsafe_expr(ex, out),
                    ElementArgs::None => {}
                }
                if let Some(b) = body {
                    collect_unsafe_template(b, out);
                }
            }
            TemplateItem::TableOf { query, .. } => collect_unsafe_expr(query, out),
            TemplateItem::Columns { items: citems, .. } => collect_unsafe_template(citems, out),
            TemplateItem::Return { value, .. } => {
                if let Some(v) = value {
                    collect_unsafe_expr(v, out);
                }
            }
        }
    }
}
