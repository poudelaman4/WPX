//! WPIR optimization passes (Phase 7.7; 4.2 deferral: "Optimization passes
//! above WPIR (inlining, dead code) — post-v0.1, NFR-02 measured first").
//!
//! Deliberately conservative, semantics-preserving passes:
//! - **Dead-code elimination**: statements after an unconditional
//!   `return`/`break`/`continue` in the same statement list are dropped.
//! - **Constant folding**: literal int arithmetic (`+ - *`, checked —
//!   overflowing folds are left for the runtime E-WPX236 path), literal
//!   int/string/bool comparisons, and literal bool logic.
//!
//! Not done (would change spec'd semantics or need a language decision):
//! query-result caching (05 §9: stored Query re-executes per evaluation),
//! inlining, and any WPIR pass that alters evaluation order.

use wpx_ast::{BinOp, UnaryOp};

use crate::wpir::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OptimizeStats {
    pub dead_removed: usize,
    pub folded: usize,
}

impl OptimizeStats {
    pub fn total(&self) -> usize {
        self.dead_removed + self.folded
    }
    fn add(&mut self, other: &OptimizeStats) {
        self.dead_removed += other.dead_removed;
        self.folded += other.folded;
    }
}

pub fn optimize_program(program: &mut WpirProgram) -> OptimizeStats {
    let mut total = OptimizeStats::default();
    for m in &mut program.modules {
        for d in &mut m.decls {
            let mut st = OptimizeStats::default();
            match d {
                WDecl::Fn(f) => optimize_stmts(&mut f.body, &mut st),
                WDecl::Class(c) => {
                    for meth in &mut c.methods {
                        optimize_stmts(&mut meth.body, &mut st);
                    }
                }
                WDecl::Model(mm) => {
                    for meth in &mut mm.methods {
                        optimize_stmts(&mut meth.body, &mut st);
                    }
                }
                WDecl::Endpoint(e) => optimize_stmts(&mut e.body, &mut st),
                WDecl::Hook(h) => optimize_stmts(&mut h.body, &mut st),
                WDecl::Filter(f) => optimize_stmts(&mut f.body, &mut st),
                WDecl::Block(b) => {
                    if let Some(r) = &mut b.render {
                        optimize_stmts(&mut r.body, &mut st);
                    }
                }
                WDecl::AdminPage(a) => {
                    if let Some(t) = &mut a.content {
                        optimize_template(&mut t.items, &mut st);
                    }
                }
                WDecl::Binding(b) => {
                    st.add(&fold_expr(&mut b.value));
                }
                WDecl::Component(c) => optimize_stmts(&mut c.body, &mut st),
                WDecl::PostType(_) | WDecl::Taxonomy(_) => {}
            }
            total.add(&st);
        }
    }
    total
}

fn optimize_stmts(stmts: &mut Vec<WStmt>, st: &mut OptimizeStats) {
    // Recurse first so nested lists are optimized even if this list is
    // later truncated.
    for s in stmts.iter_mut() {
        match &mut s.kind {
            WStmtKind::Let { value, .. } | WStmtKind::Const { value, .. } => {
                st.add(&fold_expr(value));
            }
            WStmtKind::Assign { place, value } => {
                optimize_place(place, st);
                st.add(&fold_expr(value));
            }
            WStmtKind::Return(Some(e)) => {
                st.add(&fold_expr(e));
            }
            WStmtKind::Return(None) | WStmtKind::Break | WStmtKind::Continue | WStmtKind::UnsafePhp { .. } => {}
            WStmtKind::If { cond, then, else_ifs, else_ } => {
                st.add(&fold_expr(cond));
                optimize_stmts(then, st);
                for (c, b) in else_ifs {
                    st.add(&fold_expr(c));
                    optimize_stmts(b, st);
                }
                if let Some(b) = else_ {
                    optimize_stmts(b, st);
                }
            }
            WStmtKind::While { cond, body } => {
                st.add(&fold_expr(cond));
                optimize_stmts(body, st);
            }
            WStmtKind::ForIn { iterable, body, .. } => {
                st.add(&fold_expr(iterable));
                optimize_stmts(body, st);
            }
            WStmtKind::Transaction { body, .. } => optimize_stmts(body, st),
            WStmtKind::ExprStmt(e) => {
                st.add(&fold_expr(e));
            }
        }
    }
    // Dead code: everything after an unconditional terminator in *this*
    // list is unreachable.
    if let Some(pos) = stmts.iter().position(|s| {
        matches!(s.kind, WStmtKind::Return(_) | WStmtKind::Break | WStmtKind::Continue)
    }) {
        let removed = stmts.len() - (pos + 1);
        if removed > 0 {
            stmts.truncate(pos + 1);
            st.dead_removed += removed;
        }
    }
}

fn optimize_place(place: &mut WPlace, st: &mut OptimizeStats) {
    match place {
        WPlace::Local(_) | WPlace::SelfField(_) => {}
        WPlace::Field { receiver, .. } => {
            st.add(&fold_expr(receiver));
        }
        WPlace::Index { base, index } => {
            st.add(&fold_expr(base));
            st.add(&fold_expr(index));
        }
    }
}

fn optimize_template(items: &mut [WTemplateItem], st: &mut OptimizeStats) {
    for item in items {
        match item {
            WTemplateItem::Output { expr, .. } => {
                st.add(&fold_expr(expr));
            }
            WTemplateItem::Element { attrs, children, .. } => {
                for (_, v, _) in attrs.iter_mut() {
                    st.add(&fold_expr(v));
                }
                optimize_template(children, st);
            }
            WTemplateItem::Table { source, body, .. } => {
                st.add(&fold_expr(source));
                optimize_template(body, st);
            }
            WTemplateItem::Unsafe { .. } => {}
            WTemplateItem::Return { value } => {
                if let Some(v) = value {
                    st.add(&fold_expr(v));
                }
            }
        }
    }
}

/// Fold literal subexpressions bottom-up. Returns stats (only `folded` used).
fn fold_expr(e: &mut WExpr) -> OptimizeStats {
    let mut st = OptimizeStats::default();
    // Children first.
    match &mut e.kind {
        WExprKind::Lit(_) | WExprKind::Ident(_) | WExprKind::Self_ | WExprKind::FieldRef { .. } | WExprKind::Validated => {}
        WExprKind::Unary { expr, .. } => {
            st.add(&fold_expr(expr));
        }
        WExprKind::Binary { lhs, rhs, .. } => {
            st.add(&fold_expr(lhs));
            st.add(&fold_expr(rhs));
        }
        WExprKind::Coalesce { lhs, rhs, .. } => {
            st.add(&fold_expr(lhs));
            st.add(&fold_expr(rhs));
        }
        WExprKind::Call { args, .. } => {
            for a in args {
                st.add(&fold_expr(a));
            }
        }
        WExprKind::MethodCall { receiver, args, .. } => {
            st.add(&fold_expr(receiver));
            for a in args {
                st.add(&fold_expr(a));
            }
        }
        WExprKind::FieldGet { receiver, .. } => {
            st.add(&fold_expr(receiver));
        }
        WExprKind::Index { base, index } => {
            st.add(&fold_expr(base));
            st.add(&fold_expr(index));
        }
        WExprKind::ListLit(items) => {
            for i in items {
                st.add(&fold_expr(i));
            }
        }
        WExprKind::RecordLit(entries) => {
            for (_, v) in entries {
                st.add(&fold_expr(v));
            }
        }
        WExprKind::Match { subject, arms, .. } => {
            st.add(&fold_expr(subject));
            for (_, v) in arms {
                st.add(&fold_expr(v));
            }
        }
        WExprKind::EarlyExit { value } => {
            st.add(&fold_expr(value));
        }
        WExprKind::RoundDecimal { arg, places } => {
            st.add(&fold_expr(arg));
            st.add(&fold_expr(places));
        }
        WExprKind::Convert { arg, .. } => {
            st.add(&fold_expr(arg));
        }
        WExprKind::Success { value } => {
            if let Some(v) = value {
                st.add(&fold_expr(v));
            }
        }
        WExprKind::Failure { code, message } => {
            st.add(&fold_expr(code));
            st.add(&fold_expr(message));
        }
        WExprKind::Input { arg } => {
            st.add(&fold_expr(arg));
        }
        WExprKind::Persistence(op) => match op {
            PersistenceOp::Find { id, .. }
            | PersistenceOp::FindOrFail { id, .. }
            | PersistenceOp::Lock { id, .. }
            | PersistenceOp::RefreshType { id, .. } => {
                st.add(&fold_expr(id));
            }
            PersistenceOp::Create { record, .. } => {
                st.add(&fold_expr(record));
            }
            PersistenceOp::Save { receiver, .. } | PersistenceOp::RefreshInstance { receiver } => {
                st.add(&fold_expr(receiver));
            }
        },
        WExprKind::QueryPlan(plan) => {
            for p in &mut plan.predicates {
                st.add(&fold_predicate(p));
            }
            if let Some((a, b)) = &mut plan.page {
                st.add(&fold_expr(a));
                st.add(&fold_expr(b));
            }
            if let Some(l) = &mut plan.limit {
                st.add(&fold_expr(l));
            }
        }
        WExprKind::Template(t) => optimize_template(&mut t.items, &mut st),
        WExprKind::Block(stmts) => optimize_stmts(stmts, &mut st),
    }

    // Then try to fold this node itself.
    if let Some(lit) = fold_literal(&e.kind) {
        e.kind = WExprKind::Lit(lit);
        st.folded += 1;
    }
    st
}

fn fold_predicate(p: &mut WPredicate) -> OptimizeStats {
    let mut st = OptimizeStats::default();
    match p {
        WPredicate::Compare { value, .. } => {
            st.add(&fold_expr(value));
        }
        WPredicate::IsNull { .. } => {}
        WPredicate::And(xs) | WPredicate::Or(xs) => {
            for x in xs {
                st.add(&fold_predicate(x));
            }
        }
        WPredicate::Expr(e) => {
            st.add(&fold_expr(e));
        }
    }
    st
}

fn fold_literal(kind: &WExprKind) -> Option<LitVal> {
    match kind {
        WExprKind::Unary { op: UnaryOp::Not, expr } => match &expr.kind {
            WExprKind::Lit(LitVal::Bool(b)) => Some(LitVal::Bool(!b)),
            _ => None,
        },
        WExprKind::Binary { op, lhs, rhs } => {
            let (l, r) = (&lhs.kind, &rhs.kind);
            match (op, l, r) {
                (BinOp::Add, WExprKind::Lit(LitVal::Int(a)), WExprKind::Lit(LitVal::Int(b))) => {
                    a.checked_add(*b).map(LitVal::Int)
                }
                (BinOp::Sub, WExprKind::Lit(LitVal::Int(a)), WExprKind::Lit(LitVal::Int(b))) => {
                    a.checked_sub(*b).map(LitVal::Int)
                }
                (BinOp::Mul, WExprKind::Lit(LitVal::Int(a)), WExprKind::Lit(LitVal::Int(b))) => {
                    a.checked_mul(*b).map(LitVal::Int)
                }
                (BinOp::Lt, WExprKind::Lit(LitVal::Int(a)), WExprKind::Lit(LitVal::Int(b))) => Some(LitVal::Bool(a < b)),
                (BinOp::Le, WExprKind::Lit(LitVal::Int(a)), WExprKind::Lit(LitVal::Int(b))) => Some(LitVal::Bool(a <= b)),
                (BinOp::Gt, WExprKind::Lit(LitVal::Int(a)), WExprKind::Lit(LitVal::Int(b))) => Some(LitVal::Bool(a > b)),
                (BinOp::Ge, WExprKind::Lit(LitVal::Int(a)), WExprKind::Lit(LitVal::Int(b))) => Some(LitVal::Bool(a >= b)),
                (BinOp::Eq, WExprKind::Lit(LitVal::Int(a)), WExprKind::Lit(LitVal::Int(b))) => Some(LitVal::Bool(a == b)),
                (BinOp::Ne, WExprKind::Lit(LitVal::Int(a)), WExprKind::Lit(LitVal::Int(b))) => Some(LitVal::Bool(a != b)),
                (BinOp::Eq, WExprKind::Lit(LitVal::Str(a)), WExprKind::Lit(LitVal::Str(b))) => Some(LitVal::Bool(a == b)),
                (BinOp::Ne, WExprKind::Lit(LitVal::Str(a)), WExprKind::Lit(LitVal::Str(b))) => Some(LitVal::Bool(a != b)),
                (BinOp::Eq, WExprKind::Lit(LitVal::Bool(a)), WExprKind::Lit(LitVal::Bool(b))) => Some(LitVal::Bool(a == b)),
                (BinOp::Ne, WExprKind::Lit(LitVal::Bool(a)), WExprKind::Lit(LitVal::Bool(b))) => Some(LitVal::Bool(a != b)),
                (BinOp::And, WExprKind::Lit(LitVal::Bool(a)), WExprKind::Lit(LitVal::Bool(b))) => Some(LitVal::Bool(*a && *b)),
                (BinOp::Or, WExprKind::Lit(LitVal::Bool(a)), WExprKind::Lit(LitVal::Bool(b))) => Some(LitVal::Bool(*a || *b)),
                // Div is intentionally not folded: division-by-zero is a
                // runtime E-WPX236 path, not a compile-time fold.
                _ => None,
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wpx_ast::Span;
    use wpx_check::Ty;

    fn lit(v: LitVal) -> WExpr {
        WExpr { kind: WExprKind::Lit(v), ty: Ty::Unknown, span: Span::new(0, 0, 0), scale: None }
    }

    fn stmt(kind: WStmtKind) -> WStmt {
        WStmt { kind, span: Span::new(0, 0, 0) }
    }

    #[test]
    fn dead_code_after_return_removed() {
        let mut body = vec![
            stmt(WStmtKind::Return(Some(lit(LitVal::Int(1))))),
            stmt(WStmtKind::ExprStmt(lit(LitVal::Int(2)))),
            stmt(WStmtKind::ExprStmt(lit(LitVal::Int(3)))),
        ];
        let mut st = OptimizeStats::default();
        optimize_stmts(&mut body, &mut st);
        assert_eq!(body.len(), 1);
        assert_eq!(st.dead_removed, 2);
    }

    #[test]
    fn branch_return_does_not_kill_outer_statements() {
        let mut body = vec![
            stmt(WStmtKind::If {
                cond: lit(LitVal::Bool(true)),
                then: vec![
                    stmt(WStmtKind::Return(Some(lit(LitVal::Int(1))))),
                    stmt(WStmtKind::ExprStmt(lit(LitVal::Int(9)))),
                ],
                else_ifs: vec![],
                else_: None,
            }),
            stmt(WStmtKind::ExprStmt(lit(LitVal::Int(2)))),
        ];
        let mut st = OptimizeStats::default();
        optimize_stmts(&mut body, &mut st);
        assert_eq!(body.len(), 2, "outer statement after if must survive");
        assert_eq!(st.dead_removed, 1);
    }

    #[test]
    fn folds_int_arithmetic_and_comparisons() {
        let mut e = WExpr {
            kind: WExprKind::Binary {
                op: BinOp::Add,
                lhs: Box::new(lit(LitVal::Int(1))),
                rhs: Box::new(lit(LitVal::Int(2))),
            },
            ty: Ty::Unknown,
            span: Span::new(0, 0, 0),
            scale: None,
        };
        let st = fold_expr(&mut e);
        assert_eq!(st.folded, 1);
        assert!(matches!(e.kind, WExprKind::Lit(LitVal::Int(3))));

        let mut e2 = WExpr {
            kind: WExprKind::Binary {
                op: BinOp::Lt,
                lhs: Box::new(lit(LitVal::Int(5))),
                rhs: Box::new(lit(LitVal::Int(2))),
            },
            ty: Ty::Unknown,
            span: Span::new(0, 0, 0),
            scale: None,
        };
        fold_expr(&mut e2);
        assert!(matches!(e2.kind, WExprKind::Lit(LitVal::Bool(false))));
    }

    #[test]
    fn overflowing_arithmetic_is_not_folded() {
        let mut e = WExpr {
            kind: WExprKind::Binary {
                op: BinOp::Add,
                lhs: Box::new(lit(LitVal::Int(i64::MAX))),
                rhs: Box::new(lit(LitVal::Int(1))),
            },
            ty: Ty::Unknown,
            span: Span::new(0, 0, 0),
            scale: None,
        };
        let st = fold_expr(&mut e);
        assert_eq!(st.folded, 0);
        assert!(matches!(e.kind, WExprKind::Binary { .. }));
    }

    #[test]
    fn division_is_not_folded() {
        let mut e = WExpr {
            kind: WExprKind::Binary {
                op: BinOp::Div,
                lhs: Box::new(lit(LitVal::Int(6))),
                rhs: Box::new(lit(LitVal::Int(2))),
            },
            ty: Ty::Unknown,
            span: Span::new(0, 0, 0),
            scale: None,
        };
        let st = fold_expr(&mut e);
        assert_eq!(st.folded, 0);
    }
}
