//! Static query/performance analysis (Phase 7.6, FR-PERF-02/04).
//!
//! Walks the WPIR program and reports, per function-like declaration, the
//! static database callsites it contains (find/create/save/lock/refresh/
//! fetch), plus "loop-nested" findings: database evaluations inside a
//! `for`/`while` body or a template `table` body, which execute once per
//! iteration/row (the classic N+1 shape). Counts are static callsites, not
//! executed queries; user-function calls are not inlined.

use std::collections::BTreeMap;
use std::path::Path;

use wpx_ast::Span;
use wpx_diagnostics::{exit_code, has_errors, Diagnostic, Phase, Severity};
use wpx_resolve::ResolvedProject;
use wpx_wpir::wpir::*;
use wpx_wpir::lower_project;

use crate::project::Project;

#[derive(Clone, Debug, Default)]
pub struct OpCounts {
    pub find: usize,
    pub create: usize,
    pub save: usize,
    pub lock: usize,
    pub refresh: usize,
    pub fetch: usize,
}

impl OpCounts {
    pub fn total(&self) -> usize {
        self.find + self.create + self.save + self.lock + self.refresh + self.fetch
    }
    pub fn is_empty(&self) -> bool {
        self.total() == 0
    }
    fn add(&mut self, other: &OpCounts) {
        self.find += other.find;
        self.create += other.create;
        self.save += other.save;
        self.lock += other.lock;
        self.refresh += other.refresh;
        self.fetch += other.fetch;
    }
}

#[derive(Clone, Debug)]
pub struct FunctionQueries {
    pub name: String,
    pub counts: OpCounts,
    /// Callsites that sit inside a loop body or template table body.
    pub loop_nested: usize,
}

#[derive(Clone, Debug)]
pub struct LoopFinding {
    pub function: String,
    pub op: &'static str,
    pub context: &'static str, // "loop" | "table"
    pub span: Span,
}

#[derive(Clone, Debug, Default)]
pub struct QueryReport {
    pub functions: Vec<FunctionQueries>,
    pub findings: Vec<LoopFinding>,
    pub totals: OpCounts,
}

pub struct AnalyzeOutcome {
    pub report: Option<QueryReport>,
    pub diagnostics: Vec<Diagnostic>,
    pub exit_code: i32,
    /// Span -> `path:line` resolver for report rendering.
    pub loc: Box<dyn Fn(Span) -> String>,
}

/// Load, check, and lower the project at `root`, then analyze the WPIR.
pub fn analyze_project(root: &Path) -> AnalyzeOutcome {
    let fallback_loc: Box<dyn Fn(Span) -> String> = Box::new(|s: Span| format!("#{}:{}", s.file_id, s.start));
    let project = match Project::load_with(root, true) {
        Ok(p) => p,
        Err(diagnostics) => {
            let code = exit_code(&diagnostics);
            return AnalyzeOutcome { report: None, diagnostics, exit_code: code, loc: fallback_loc };
        }
    };
    let mut diagnostics = project.diagnostics.clone();
    let (resolved, types) = match wpx_check::check_project_typed(&project.app_package_id, &project.packages) {
        Ok(v) => v,
        Err(ds) => {
            diagnostics.extend(ds);
            let code = exit_code(&diagnostics);
            return AnalyzeOutcome { report: None, diagnostics, exit_code: code, loc: fallback_loc };
        }
    };
    diagnostics.extend(resolved.diagnostics.iter().cloned());
    diagnostics.extend(crate::driver::header_matrix_diags(&resolved));
    diagnostics.extend(crate::project::header_manifest_diags(&resolved, &project.manifest));
    let loc = location_resolver(&resolved, &project.packages);
    if has_errors(&diagnostics) {
        let code = exit_code(&diagnostics);
        return AnalyzeOutcome { report: None, diagnostics, exit_code: code, loc };
    }
    let program = lower_project(&resolved, &types);
    let report = analyze_program(&program);
    AnalyzeOutcome { report: Some(report), diagnostics, exit_code: 0, loc }
}

struct Walker<'a> {
    counts: OpCounts,
    loop_nested: usize,
    findings: &'a mut Vec<LoopFinding>,
    function: String,
}

impl<'a> Walker<'a> {
    fn record(&mut self, op: &'static str, span: Span, depth: usize, context: &'static str) {
        match op {
            "find" => self.counts.find += 1,
            "create" => self.counts.create += 1,
            "save" => self.counts.save += 1,
            "lock" => self.counts.lock += 1,
            "refresh" => self.counts.refresh += 1,
            "fetch" => self.counts.fetch += 1,
            _ => {}
        }
        if depth > 0 {
            self.loop_nested += 1;
            self.findings.push(LoopFinding {
                function: self.function.clone(),
                op,
                context,
                span,
            });
        }
    }

    fn stmts(&mut self, stmts: &[WStmt], depth: usize, context: &'static str) {
        for s in stmts {
            match &s.kind {
                WStmtKind::Let { value, .. } | WStmtKind::Const { value, .. } => self.expr(value, depth, context),
                WStmtKind::Assign { place, value } => {
                    self.place(place, depth, context);
                    self.expr(value, depth, context);
                }
                WStmtKind::Return(Some(e)) => self.expr(e, depth, context),
                WStmtKind::Return(None) => {}
                WStmtKind::If { cond, then, else_ifs, else_ } => {
                    self.expr(cond, depth, context);
                    self.stmts(then, depth, context);
                    for (c, b) in else_ifs {
                        self.expr(c, depth, context);
                        self.stmts(b, depth, context);
                    }
                    if let Some(b) = else_ {
                        self.stmts(b, depth, context);
                    }
                }
                WStmtKind::While { cond, body } => {
                    self.expr(cond, depth, context);
                    self.stmts(body, depth + 1, "loop");
                }
                WStmtKind::ForIn { iterable, body, .. } => {
                    self.expr(iterable, depth, context);
                    self.stmts(body, depth + 1, "loop");
                }
                WStmtKind::Break | WStmtKind::Continue | WStmtKind::UnsafePhp { .. } => {}
                WStmtKind::Transaction { body, .. } => self.stmts(body, depth, context),
                WStmtKind::ExprStmt(e) => self.expr(e, depth, context),
            }
        }
    }

    fn place(&mut self, place: &WPlace, depth: usize, context: &'static str) {
        match place {
            WPlace::Local(_) | WPlace::SelfField(_) => {}
            WPlace::Field { receiver, .. } => self.expr(receiver, depth, context),
            WPlace::Index { base, index } => {
                self.expr(base, depth, context);
                self.expr(index, depth, context);
            }
        }
    }

    fn expr(&mut self, e: &WExpr, depth: usize, context: &'static str) {
        match &e.kind {
            WExprKind::Persistence(op) => {
                let (name, inner): (&'static str, Option<&WExpr>) = match op {
                    PersistenceOp::Find { id, .. } => ("find", Some(id)),
                    PersistenceOp::FindOrFail { id, .. } => ("find", Some(id)),
                    PersistenceOp::Create { record, .. } => ("create", Some(record)),
                    PersistenceOp::Save { receiver, .. } => ("save", Some(receiver)),
                    PersistenceOp::Lock { id, .. } => ("lock", Some(id)),
                    PersistenceOp::RefreshType { id, .. } => ("refresh", Some(id)),
                    PersistenceOp::RefreshInstance { receiver } => ("refresh", Some(receiver)),
                };
                self.record(name, e.span, depth, context);
                if let Some(inner) = inner {
                    self.expr(inner, depth, context);
                }
            }
            WExprKind::QueryPlan(plan) => {
                self.record("fetch", e.span, depth, context);
                for p in &plan.predicates {
                    self.predicate(p, depth, context);
                }
                if let Some((page, per)) = &plan.page {
                    self.expr(page, depth, context);
                    self.expr(per, depth, context);
                }
                if let Some(limit) = &plan.limit {
                    self.expr(limit, depth, context);
                }
            }
            WExprKind::Lit(_) | WExprKind::Ident(_) | WExprKind::Self_ | WExprKind::FieldRef { .. } => {}
            WExprKind::Unary { expr, .. } => self.expr(expr, depth, context),
            WExprKind::Binary { lhs, rhs, .. } | WExprKind::Coalesce { lhs, rhs, .. } => {
                self.expr(lhs, depth, context);
                self.expr(rhs, depth, context);
            }
            WExprKind::Call { callee, args } => {
                if let Callee::Native { .. } = callee {
                    // Native calls are not database callsites we can count.
                }
                for a in args {
                    self.expr(a, depth, context);
                }
            }
            WExprKind::MethodCall { receiver, args, .. } => {
                self.expr(receiver, depth, context);
                for a in args {
                    self.expr(a, depth, context);
                }
            }
            WExprKind::FieldGet { receiver, .. } => self.expr(receiver, depth, context),
            WExprKind::Index { base, index } => {
                self.expr(base, depth, context);
                self.expr(index, depth, context);
            }
            WExprKind::ListLit(items) => {
                for i in items {
                    self.expr(i, depth, context);
                }
            }
            WExprKind::RecordLit(entries) => {
                for (_, v) in entries {
                    self.expr(v, depth, context);
                }
            }
            WExprKind::Match { subject, arms } => {
                self.expr(subject, depth, context);
                for (_, v) in arms {
                    self.expr(v, depth, context);
                }
            }
            WExprKind::EarlyExit { value } => self.expr(value, depth, context),
            WExprKind::RoundDecimal { arg, places } => {
                self.expr(arg, depth, context);
                self.expr(places, depth, context);
            }
            WExprKind::Convert { arg, .. } => self.expr(arg, depth, context),
            WExprKind::Success { value } => {
                if let Some(v) = value {
                    self.expr(v, depth, context);
                }
            }
            WExprKind::Failure { code, message } => {
                self.expr(code, depth, context);
                self.expr(message, depth, context);
            }
            WExprKind::Validated => {}
            WExprKind::Input { arg } => self.expr(arg, depth, context),
            WExprKind::Template(t) => self.template(&t.items, depth, context),
            WExprKind::Block(stmts) => self.stmts(stmts, depth, context),
        }
    }

    fn predicate(&mut self, p: &WPredicate, depth: usize, context: &'static str) {
        match p {
            WPredicate::Compare { value, .. } => self.expr(value, depth, context),
            WPredicate::IsNull { .. } => {}
            WPredicate::And(xs) | WPredicate::Or(xs) => {
                for x in xs {
                    self.predicate(x, depth, context);
                }
            }
            WPredicate::Expr(e) => self.expr(e, depth, context),
        }
    }

    fn template(&mut self, items: &[WTemplateItem], depth: usize, context: &'static str) {
        for item in items {
            match item {
                WTemplateItem::Output { expr, .. } => self.expr(expr, depth, context),
                WTemplateItem::Element { attrs, children, .. } => {
                    for (_, v, _) in attrs {
                        self.expr(v, depth, context);
                    }
                    self.template(children, depth, context);
                }
                WTemplateItem::Table { source, body, .. } => {
                    // The row source query runs once; the body runs per row.
                    self.expr(source, depth, context);
                    self.template(body, depth + 1, "table");
                }
                WTemplateItem::Unsafe { .. } | WTemplateItem::Return { .. } => {}
            }
        }
    }
}

fn analyze_body(name: String, body: &[WStmt], findings: &mut Vec<LoopFinding>) -> FunctionQueries {
    let mut w = Walker {
        counts: OpCounts::default(),
        loop_nested: 0,
        findings,
        function: name.clone(),
    };
    w.stmts(body, 0, "loop");
    FunctionQueries { name, counts: w.counts, loop_nested: w.loop_nested }
}

pub fn analyze_program(program: &WpirProgram) -> QueryReport {
    let mut report = QueryReport::default();
    for m in &program.modules {
        for d in &m.decls {
            let mut bodies: Vec<(String, &Vec<WStmt>)> = Vec::new();
            match d {
                WDecl::Fn(f) => bodies.push((f.name.clone(), &f.body)),
                WDecl::Class(c) => {
                    for meth in &c.methods {
                        bodies.push((format!("{}::{}", c.name, meth.name), &meth.body));
                    }
                }
                WDecl::Model(mm) => {
                    for meth in &mm.methods {
                        bodies.push((format!("{}::{}", mm.name, meth.name), &meth.body));
                    }
                }
                WDecl::Endpoint(e) => bodies.push((format!("{} {}", e.method, e.path), &e.body)),
                WDecl::Hook(h) => bodies.push((format!("hook {}", h.name), &h.body)),
                WDecl::Filter(f) => bodies.push((format!("filter {}", f.name), &f.body)),
                WDecl::Block(b) => {
                    if let Some(r) = &b.render {
                        bodies.push((format!("block {}", b.name), &r.body));
                    }
                    if let Some(e) = &b.edit {
                        bodies.push((format!("block {} (edit)", b.name), &e.body));
                    }
                }
                WDecl::Component(c) => bodies.push((format!("component {}", c.name), &c.body)),
                WDecl::PostType(_) | WDecl::Taxonomy(_) | WDecl::AdminPage(_) | WDecl::Binding(_) => {}
            }
            if let WDecl::AdminPage(a) = d {
                if let Some(t) = &a.content {
                    let name = format!("admin_page {}", a.slug);
                    let mut w = Walker {
                        counts: OpCounts::default(),
                        loop_nested: 0,
                        findings: &mut report.findings,
                        function: name.clone(),
                    };
                    w.template(&t.items, 0, "loop");
                    let fq = FunctionQueries { name, counts: w.counts.clone(), loop_nested: w.loop_nested };
                    report.totals.add(&fq.counts);
                    report.functions.push(fq);
                }
            }
            for (name, body) in bodies {
                let fq = analyze_body(name, body, &mut report.findings);
                report.totals.add(&fq.counts);
                report.functions.push(fq);
            }
        }
    }
    report.functions.retain(|f| !f.counts.is_empty());
    report
}

/// Render the report as human-readable text. `loc` resolves a span to
/// `path:line` (or a fallback) for finding locations.
pub fn render_text(report: &QueryReport, loc: &dyn Fn(Span) -> String) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "query analysis: {} function(s), {} database callsite(s), {} loop-nested\n",
        report.functions.len(),
        report.totals.total(),
        report.findings.len()
    ));
    let mut sorted: Vec<&FunctionQueries> = report.functions.iter().collect();
    sorted.sort_by(|a, b| b.counts.total().cmp(&a.counts.total()).then(a.name.cmp(&b.name)));
    for f in sorted {
        let c = &f.counts;
        out.push_str(&format!(
            "  {}: {} callsite(s) (find {}, create {}, save {}, lock {}, refresh {}, fetch {}){}\n",
            f.name,
            c.total(),
            c.find,
            c.create,
            c.save,
            c.lock,
            c.refresh,
            c.fetch,
            if f.loop_nested > 0 { format!(", {} loop-nested", f.loop_nested) } else { String::new() }
        ));
    }
    if !report.findings.is_empty() {
        out.push_str("possible N+1 (database evaluation inside a loop/table body):\n");
        for find in &report.findings {
            out.push_str(&format!(
                "  {} in {} at {} (in {})\n",
                find.op, find.context, loc(find.span), find.function
            ));
        }
    }
    out
}

/// Render a minimal JSON report (names are identifiers/paths; quotes escaped).
pub fn render_json(report: &QueryReport, loc: &dyn Fn(Span) -> String) -> String {
    fn esc(s: &str) -> String {
        s.replace('\\', "\\\\").replace('"', "\\\"")
    }
    let mut funcs: Vec<String> = Vec::new();
    for f in &report.functions {
        let c = &f.counts;
        funcs.push(format!(
            "{{\"name\":\"{}\",\"find\":{},\"create\":{},\"save\":{},\"lock\":{},\"refresh\":{},\"fetch\":{},\"loop_nested\":{}}}",
            esc(&f.name), c.find, c.create, c.save, c.lock, c.refresh, c.fetch, f.loop_nested
        ));
    }
    let mut finds: Vec<String> = Vec::new();
    for find in &report.findings {
        finds.push(format!(
            "{{\"op\":\"{}\",\"context\":\"{}\",\"at\":\"{}\",\"function\":\"{}\"}}",
            find.op,
            find.context,
            esc(&loc(find.span)),
            esc(&find.function)
        ));
    }
    format!(
        "{{\"functions\":[{}],\"totals\":{{\"find\":{},\"create\":{},\"save\":{},\"lock\":{},\"refresh\":{},\"fetch\":{}}},\"findings\":[{}]}}",
        funcs.join(","),
        report.totals.find,
        report.totals.create,
        report.totals.save,
        report.totals.lock,
        report.totals.refresh,
        report.totals.fetch,
        finds.join(",")
    )
}

/// Build a span-to-`path:line` resolver from the resolved files + package
/// sources (falls back to `file_id:start` when a mapping is unavailable).
pub fn location_resolver(resolved: &ResolvedProject, packages: &[wpx_resolve::PackageInput]) -> Box<dyn Fn(Span) -> String> {
    let mut by_id: BTreeMap<u32, (String, String)> = BTreeMap::new();
    let sources: BTreeMap<(String, String), String> = packages
        .iter()
        .flat_map(|p| p.files.iter().map(|f| ((p.id.clone(), f.path.clone()), f.source.clone())))
        .collect();
    for f in &resolved.files {
        let file_id = match &f.unit {
            wpx_ast::CompilationUnit::App(a) => a.span.file_id,
            wpx_ast::CompilationUnit::Module(m) => m.span.file_id,
        };
        let source = sources
            .get(&(f.package_id.clone(), f.path.clone()))
            .cloned()
            .unwrap_or_default();
        by_id.insert(file_id, (f.path.clone(), source));
    }
    Box::new(move |span: Span| match by_id.get(&span.file_id) {
        Some((path, source)) => {
            let upto = (span.start as usize).min(source.len());
            let line = source[..upto].matches('\n').count() + 1;
            format!("{path}:{line}")
        }
        None => format!("#{}:{}", span.file_id, span.start),
    })
}

pub fn analyze_diag_error(code: &str, message: String) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        code: code.to_string(),
        message,
        spans: vec![Span::new(0, 0, 0)],
        hint: None,
        phase: Phase::Load,
    }
}


pub struct CheckOutcome {
    pub diagnostics: Vec<Diagnostic>,
    pub exit_code: i32,
    pub slug: Option<String>,
    pub file_count: usize,
}

/// Fast-path check (4.3 §7): load + lock verification + resolve/check/lower,
/// with no code generation or assembly. Diagnostics and exit codes match
/// `build`; this is the CI/LSP path.
pub fn check_project(root: &Path) -> CheckOutcome {
    let project = match Project::load_with(root, true) {
        Ok(p) => p,
        Err(diagnostics) => {
            let code = exit_code(&diagnostics);
            return CheckOutcome { diagnostics, exit_code: code, slug: None, file_count: 0 };
        }
    };
    let slug = project.manifest.slug.clone();
    let file_count: usize = project.packages.iter().map(|p| p.files.len()).sum();
    let mut diagnostics = project.diagnostics.clone();
    let (resolved, types) = match wpx_check::check_project_typed(&project.app_package_id, &project.packages) {
        Ok(v) => v,
        Err(ds) => {
            diagnostics.extend(ds);
            let code = exit_code(&diagnostics);
            return CheckOutcome { diagnostics, exit_code: code, slug: Some(slug), file_count };
        }
    };
    diagnostics.extend(resolved.diagnostics.iter().cloned());
    diagnostics.extend(crate::driver::header_matrix_diags(&resolved));
    diagnostics.extend(crate::project::header_manifest_diags(&resolved, &project.manifest));
    if has_errors(&diagnostics) {
        let code = exit_code(&diagnostics);
        return CheckOutcome { diagnostics, exit_code: code, slug: Some(slug), file_count };
    }
    let _program = lower_project(&resolved, &types);
    CheckOutcome { diagnostics, exit_code: 0, slug: Some(slug), file_count }
}
