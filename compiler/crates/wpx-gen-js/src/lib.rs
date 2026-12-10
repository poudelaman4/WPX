//! JavaScript generation for Gutenberg block `edit` halves (Phase 8.1,
//! addendum D-177/D-178). Emits plain ESM using React `createElement`
//! (no JSX, no build step): one `assets/blocks/<block>/<block>.js` per block with
//! an `edit`, registering the block client-side with `save: () => null`
//! (the server-side `render_callback` from PHP generation does rendering).
//!
//! The emitter covers the subset reachable from edit bodies: templates,
//! pure expressions, and simple statements. Anything else is a hard
//! generation error naming the construct — never silently dropped.

use std::collections::{HashMap, HashSet};

use wpx_ast::{BinOp, UnaryOp};
use wpx_check::Ty;
use wpx_wpir::wpir::*;

#[derive(Clone, Debug)]
pub struct GenJsFile {
    pub path: String,
    pub contents: String,
    /// Generated-line -> WPX span entries (9.5 JS maps).
    pub line_maps: Vec<LineMapEntry>,
}

/// Filesystem stem for a block's JS asset: `/` and other non-word
/// characters become `-`, lowercased, trimmed. Keep in sync with the
/// duplicate in `wpx-gen-php` (editor-script registration).
pub fn block_asset_stem(block_name: &str) -> String {
    let mut out = String::new();
    for c in block_name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// WordPress script handle for a block's editor script.
pub fn block_script_handle(plugin_slug: &str, block_name: &str) -> String {
    format!("{}-block-{}", plugin_slug, block_asset_stem(block_name))
}

fn js_ident(name: &str) -> String {
    // Identifiers from WPX are already JS-safe in practice; keep as-is.
    name.to_string()
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[derive(Default)]
struct Helpers {
    esc_url: bool,
    esc_html: bool,
    esc_html_post: bool,
    fragment: bool,
    use_state: bool,
    round_decimal: bool,
    inspector_controls: bool,
    text_control: bool,
    toggle_control: bool,
}

fn helper_defs(h: &Helpers) -> String {
    let mut out = String::new();
    if h.esc_url {
        out.push_str(
            "function __wpx_escUrl(value) {\n  const s = String(value ?? \"\").trim();\n  if (/^(https?:|mailto:|tel:)/i.test(s)) return s;\n  if (/^[a-z][a-z0-9+.-]*:/i.test(s)) return \"\";\n  return s;\n}\n\n",
        );
    }
    if h.esc_html {
        out.push_str(
            "function __wpx_escHtml(value) {\n  return String(value ?? \"\").replace(/&/g, \"&amp;\").replace(/</g, \"&lt;\").replace(/>/g, \"&gt;\").replace(/\\\"/g, \"&quot;\").replace(/'/g, \"&#39;\");\n}\n\n",
        );
    }
    if h.esc_html_post {
        out.push_str(
            "function __wpx_escHtmlPost(value) {\n  const d = document.createElement(\"div\");\n  d.innerHTML = String(value ?? \"\");\n  d.querySelectorAll(\"script, style, iframe, svg, math, form\").forEach(function (n) { n.remove(); });\n  return d.innerHTML;\n}\n\n",
        );
    }
    if h.round_decimal {
        out.push_str(
            "function __wpx_roundDecimal(s, scale) {\n  let str = String(s ?? \"0\");\n  let neg = false;\n  if (str.startsWith(\"-\")) { neg = true; str = str.slice(1); }\n  const dot = str.indexOf(\".\");\n  const intPart = dot < 0 ? str : str.slice(0, dot);\n  const frac = dot < 0 ? \"\" : str.slice(dot + 1);\n  let digits = (intPart + frac).replace(/^0+(?=\\d)/, \"\");\n  if (digits === \"\") digits = \"0\";\n  const cur = frac.length;\n  if (scale >= cur) {\n    const f = frac.padEnd(scale, \"0\");\n    const res = scale === 0 ? intPart : intPart + \".\" + f;\n    return (neg && !/^0*$/.test(intPart + f) ? \"-\" : \"\") + res;\n  }\n  const drop = cur - scale;\n  let keep = digits.slice(0, Math.max(0, digits.length - drop));\n  const firstDropped = drop > 0 && digits.length > keep.length ? Number(digits[keep.length]) : 0;\n  if (firstDropped >= 5) {\n    const arr = keep.split(\"\");\n    let i = arr.length - 1;\n    let carry = 1;\n    while (i >= 0 && carry) { const d = Number(arr[i]) + carry; arr[i] = String(d % 10); carry = d >= 10 ? 1 : 0; i--; }\n    if (carry) arr.unshift(\"1\");\n    keep = arr.join(\"\");\n  }\n  if (/^0*$/.test(keep)) neg = false;\n  if (scale === 0) return (neg ? \"-\" : \"\") + (keep === \"\" ? \"0\" : keep);\n  const padded = keep.padStart(scale + 1, \"0\");\n  return (neg ? \"-\" : \"\") + padded.slice(0, padded.length - scale) + \".\" + padded.slice(padded.length - scale);\n}\n\n",
        );
    }
    out
}

struct Emitter {
    helpers: Helpers,
    /// Names bound by `use_state(...)` in this function (name -> setter js name).
    state_vars: HashMap<String, String>,
    /// Pure WPX functions emitted into this file (callable from edits).
    emitted_fns: HashSet<String>,
    /// Name of the edit's set_attributes parameter, when declared (D-182).
    edit_setter: Option<String>,
}

type GenResult<T> = Result<T, String>;

impl Emitter {
    fn unsupported(&self, what: &str) -> String {
        format!("JavaScript generation (8.1) does not support {what} in a block edit body")
    }

    fn stmts(&mut self, stmts: &[WStmt], indent: &str) -> GenResult<String> {
        let mut out = String::new();
        for s in stmts {
            match &s.kind {
                WStmtKind::Let { name, value, .. } => {
                    if let WExprKind::Call { callee: Callee::Native { symbol, .. }, args } = &value.kind {
                        if symbol == "__wpx_useState" && args.len() == 1 {
                            self.helpers.use_state = true;
                            let setter = format!("__wpx_set_{}", js_ident(name));
                            self.state_vars.insert(name.clone(), setter.clone());
                            out.push_str(&format!("{indent}const [{}, {}] = useState({});\n", js_ident(name), setter, self.expr(&args[0])?));
                            continue;
                        }
                    }
                    out.push_str(&format!("{indent}let {} = {};\n", js_ident(name), self.expr(value)?));
                }
                WStmtKind::Const { name, value, .. } => {
                    out.push_str(&format!("{indent}const {} = {};\n", js_ident(name), self.expr(value)?));
                }
                WStmtKind::Assign { place, value } => {
                    if let WPlace::Local(n) = place {
                        if self.state_vars.contains_key(n) {
                            return Err(self.unsupported("assignment to a use_state variable (use .set() instead)"));
                        }
                    }
                    let target = match place {
                        WPlace::Local(n) => js_ident(n),
                        WPlace::SelfField(f) => format!("this.{f}"),
                        WPlace::Field { receiver, field } => format!("{}.{}", self.expr(receiver)?, field),
                        WPlace::Index { base, index } => format!("{}[{}]", self.expr(base)?, self.expr(index)?),
                    };
                    out.push_str(&format!("{indent}{target} = {};\n", self.expr(value)?));
                }
                WStmtKind::Return(None) => {
                    out.push_str(&format!("{indent}return;\n"));
                }
                WStmtKind::Return(Some(e)) => {
                    match &e.kind {
                        WExprKind::Template(t) => {
                            out.push_str(&format!("{indent}return {};\n", self.template(&t.items)?));
                        }
                        _ => {
                            out.push_str(&format!("{indent}return {};\n", self.expr(e)?));
                        }
                    }
                }
                WStmtKind::ExprStmt(e) => {
                    out.push_str(&format!("{indent}{};\n", self.expr(e)?));
                }
                WStmtKind::If { cond, then, else_ifs, else_ } => {
                    out.push_str(&format!("{indent}if ({}) {{\n", self.expr(cond)?));
                    out.push_str(&self.stmts(then, &format!("{indent}  "))?);
                    for (c, b) in else_ifs {
                        out.push_str(&format!("{indent}}} else if ({}) {{\n", self.expr(c)?));
                        out.push_str(&self.stmts(b, &format!("{indent}  "))?);
                    }
                    if let Some(b) = else_ {
                        out.push_str(&format!("{indent}}} else {{\n"));
                        out.push_str(&self.stmts(b, &format!("{indent}  "))?);
                    }
                    out.push_str(&format!("{indent}}}\n"));
                }
                WStmtKind::While { cond, body } => {
                    out.push_str(&format!("{indent}while ({}) {{\n", self.expr(cond)?));
                    out.push_str(&self.stmts(body, &format!("{indent}  "))?);
                    out.push_str(&format!("{indent}}}\n"));
                }
                WStmtKind::ForIn { var, iterable, body } => {
                    out.push_str(&format!("{indent}for (const {} of {}) {{\n", js_ident(var), self.expr(iterable)?));
                    out.push_str(&self.stmts(body, &format!("{indent}  "))?);
                    out.push_str(&format!("{indent}}}\n"));
                }
                WStmtKind::Break | WStmtKind::Continue => {
                    return Err(self.unsupported("break/continue in edit bodies"));
                }
                WStmtKind::Transaction { .. } => {
                    return Err(self.unsupported("transactions in edit bodies"));
                }
                WStmtKind::UnsafePhp { .. } => {
                    return Err(self.unsupported("unsafe php in edit bodies"));
                }
            }
        }
        Ok(out)
    }

    fn template(&mut self, items: &[WTemplateItem]) -> GenResult<String> {
        if items.is_empty() {
            self.helpers.fragment = true;
            return Ok("createElement(Fragment, null)".to_string());
        }
        let mut parts: Vec<String> = Vec::new();
        for item in items {
            parts.push(self.template_item(item)?);
        }
        if parts.len() == 1 {
            return Ok(parts.pop().unwrap());
        }
        self.helpers.fragment = true;
        Ok(format!("createElement(Fragment, null, {})", parts.join(", ")))
    }

    fn special_element(
        &mut self,
        tag: &str,
        attrs: &[(String, WExpr, OutCtx)],
        children: &[WTemplateItem],
    ) -> GenResult<String> {
        let (component, is_toggle) = match tag {
            "inspector_controls" => {
                self.helpers.inspector_controls = true;
                ("InspectorControls", false)
            }
            "text_control" => {
                self.helpers.text_control = true;
                ("TextControl", false)
            }
            _ => {
                self.helpers.toggle_control = true;
                ("ToggleControl", true)
            }
        };
        let mut props: Vec<String> = Vec::new();
        for (name, value, _ctx) in attrs {
            if let Some(rest) = name.strip_prefix("on_") {
                let mut camel = String::from("on");
                for part in rest.split('_') {
                    camel.push_str(&part.chars().next().map(|c| c.to_ascii_uppercase().to_string() + &part[1..]).unwrap_or_default());
                }
                let v = match &value.kind {
                    WExprKind::Call { .. } | WExprKind::MethodCall { .. } => format!("() => {}", self.expr(value)?),
                    _ => self.expr(value)?,
                };
                props.push(format!("{}: {}", json_str(&camel), v));
                continue;
            }
            let key = if is_toggle && name == "value" { "checked" } else { name.as_str() };
            props.push(format!("{}: {}", json_str(key), self.expr(value)?));
        }
        let props_code = if props.is_empty() {
            "null".to_string()
        } else {
            format!("{{ {} }}", props.join(", "))
        };
        let mut args = vec![component.to_string(), props_code];
        for child in children {
            args.push(self.template_item(child)?);
        }
        Ok(format!("createElement({})", args.join(", ")))
    }

    fn template_item(&mut self, item: &WTemplateItem) -> GenResult<String> {
        match item {
            WTemplateItem::Output { expr, context } => match context {
                OutCtx::LinkUrl => {
                    self.helpers.esc_url = true;
                    Ok(format!("__wpx_escUrl({})", self.expr(expr)?))
                }
                OutCtx::Text | OutCtx::Attr | OutCtx::UrlAttr | OutCtx::Raw => self.expr(expr),
            },
            WTemplateItem::Element { tag, attrs, children } => {
                match tag.as_str() {
                    "inspector_controls" | "text_control" | "toggle_control" => {
                        return self.special_element(tag, attrs, children);
                    }
                    _ => {}
                }
                let mut props: Vec<String> = Vec::new();
                for (name, value, ctx) in attrs {
                    // 8.2 event handlers: on_click -> onClick, call values
                    // arrow-wrapped, bare fn references emitted as-is.
                    if let Some(rest) = name.strip_prefix("on_") {
                        let mut camel = String::from("on");
                        for (i, part) in rest.split('_').enumerate() {
                            if i == 0 {
                                camel.push_str(&part.chars().next().map(|c| c.to_ascii_uppercase().to_string() + &part[1..]).unwrap_or_default());
                            } else {
                                camel.push_str(&part.chars().next().map(|c| c.to_ascii_uppercase().to_string() + &part[1..]).unwrap_or_default());
                            }
                        }
                        let v = match &value.kind {
                            WExprKind::Call { .. } | WExprKind::MethodCall { .. } => format!("() => {}", self.expr(value)?),
                            _ => self.expr(value)?,
                        };
                        props.push(format!("{}: {}", json_str(&camel), v));
                        continue;
                    }
                    let key = match name.as_str() {
                        "class" => "className".to_string(),
                        "for" => "htmlFor".to_string(),
                        other => other.to_string(),
                    };
                    let v = if *ctx == OutCtx::UrlAttr {
                        self.helpers.esc_url = true;
                        format!("__wpx_escUrl({})", self.expr(value)?)
                    } else {
                        self.expr(value)?
                    };
                    props.push(format!("{}: {}", json_str(&key), v));
                }
                let props_code = if props.is_empty() {
                    "null".to_string()
                } else {
                    format!("{{ {} }}", props.join(", "))
                };
                let mut args = vec![json_str(tag), props_code];
                for child in children {
                    args.push(self.template_item(child)?);
                }
                Ok(format!("createElement({})", args.join(", ")))
            }
            WTemplateItem::Table { source, row_var, body } => {
                let src = self.expr(source)?;
                let body_code = self.template(body)?;
                let mapped = match row_var {
                    Some(var) => format!("{}.map(function ({}) {{ return createElement(\"tr\", null, {}); }})", src, js_ident(var), body_code),
                    None => format!("{}.map(function () {{ return createElement(\"tr\", null, {}); }})", src, body_code),
                };
                Ok(format!("createElement(\"table\", null, createElement(\"tbody\", null, {}))", mapped))
            }
            WTemplateItem::Unsafe { .. } => Err(self.unsupported("unsafe php in edit templates")),
            WTemplateItem::Return { .. } => Err(self.unsupported("return inside an edit template")),
        }
    }

    fn expr(&mut self, e: &WExpr) -> GenResult<String> {
        match &e.kind {
            WExprKind::Lit(lit) => Ok(match lit {
                LitVal::Int(v) => v.to_string(),
                LitVal::Str(s) => json_str(s),
                LitVal::Bool(b) => b.to_string(),
                LitVal::Null => "null".to_string(),
            }),
            WExprKind::Ident(name) => Ok(js_ident(name)),
            WExprKind::Self_ => Err(self.unsupported("self in edit bodies")),
            WExprKind::Unary { op, expr } => match op {
                UnaryOp::Not => Ok(format!("!({})", self.expr(expr)?)),
            },
            WExprKind::Binary { op, lhs, rhs } => {
                let js_op = match op {
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                    BinOp::Lt => "<",
                    BinOp::Le => "<=",
                    BinOp::Gt => ">",
                    BinOp::Ge => ">=",
                    BinOp::Eq => "===",
                    BinOp::Ne => "!==",
                    BinOp::And => "&&",
                    BinOp::Or => "||",
                };
                Ok(format!("({} {} {})", self.expr(lhs)?, js_op, self.expr(rhs)?))
            }
            WExprKind::Coalesce { lhs, rhs } => Ok(format!("({} ?? {})", self.expr(lhs)?, self.expr(rhs)?)),
            WExprKind::FieldGet { receiver, field } => {
                if field == "value" {
                    if let WExprKind::Ident(name) = &receiver.kind {
                        if self.state_vars.contains_key(name) {
                            return Ok(js_ident(name));
                        }
                    }
                }
                Ok(format!("{}.{}", self.expr(receiver)?, field))
            }
            WExprKind::Index { base, index } => Ok(format!("{}[{}]", self.expr(base)?, self.expr(index)?)),
            WExprKind::ListLit(items) => {
                let mut parts = Vec::new();
                for i in items {
                    parts.push(self.expr(i)?);
                }
                Ok(format!("[{}]", parts.join(", ")))
            }
            WExprKind::RecordLit(entries) => {
                let mut parts = Vec::new();
                for (k, v) in entries {
                    parts.push(format!("{}: {}", json_str(k), self.expr(v)?));
                }
                Ok(format!("{{ {} }}", parts.join(", ")))
            }
            WExprKind::RoundDecimal { arg, places } => {
                self.helpers.round_decimal = true;
                Ok(format!("__wpx_roundDecimal({}, {})", self.expr(arg)?, self.expr(places)?))
            }
            WExprKind::Convert { kind, arg, .. } => match kind {
                ConvertKind::Str => Ok(format!("String({})", self.expr(arg)?)),
                _ => Err(self.unsupported("non-string conversions in edit bodies")),
            },
            WExprKind::Call { callee, args } => self.call(callee, args),
            WExprKind::MethodCall { receiver, method, args } => {
                if method == "set" {
                    if let WExprKind::Ident(name) = &receiver.kind {
                        if let Some(setter) = self.state_vars.get(name).cloned() {
                            let arg = if args.len() == 1 { self.expr(&args[0])? } else { return Err(self.unsupported("state.set arity in edit bodies")); };
                            return Ok(format!("{}({})", setter, arg));
                        }
                    }
                }
                Err(self.unsupported("method calls in edit bodies"))
            }
            WExprKind::Template(t) => self.template(&t.items),
            WExprKind::FieldRef { .. } => Err(self.unsupported("field references in edit bodies")),
            WExprKind::Match { .. } => Err(self.unsupported("match expressions in edit bodies")),
            WExprKind::EarlyExit { .. } => Err(self.unsupported("? early-exit in edit bodies")),
            WExprKind::Success { .. } | WExprKind::Failure { .. } => Err(self.unsupported("Result values in edit bodies")),
            WExprKind::Validated => Err(self.unsupported("validated() in edit bodies")),
            WExprKind::Input { .. } => Err(self.unsupported("input() in edit bodies")),
            WExprKind::Persistence(_) => Err(self.unsupported("model persistence in edit bodies")),
            WExprKind::QueryPlan(_) => Err(self.unsupported("query evaluation in edit bodies")),
            WExprKind::Block(_) => Err(self.unsupported("block expressions in edit bodies")),
        }
    }

    fn call(&mut self, callee: &Callee, args: &[WExpr]) -> GenResult<String> {
        match callee {
            // escape.* wrappers lower to native esc_* calls (7.2).
            Callee::Native { symbol, .. } => {
                if self.edit_setter.as_deref() == Some(symbol.as_str()) {
                    if args.len() != 2 {
                        return Err(self.unsupported("set_attributes arity in edit bodies"));
                    }
                    let key = match &args[0].kind {
                        WExprKind::Lit(LitVal::Str(k)) => k.clone(),
                        _ => return Err(self.unsupported("set_attributes key must be a string literal")),
                    };
                    return Ok(format!("setAttributes({{ {}: {} }})", json_str(&key), self.expr(&args[1])?));
                }
                if args.len() != 1 {
                    return Err(self.unsupported("native calls with arity other than one in edit bodies"));
                }
                let arg = self.expr(&args[0])?;
                match symbol.as_str() {
                    "esc_html" => {
                        self.helpers.esc_html = true;
                        Ok(format!("__wpx_escHtml({arg})"))
                    }
                    "esc_url" => {
                        self.helpers.esc_url = true;
                        Ok(format!("__wpx_escUrl({arg})"))
                    }
                    "wp_kses_post" => {
                        self.helpers.esc_html_post = true;
                        Ok(format!("__wpx_escHtmlPost({arg})"))
                    }
                    other => Err(self.unsupported(&format!("native call `{other}` in edit bodies"))),
                }
            }
            Callee::UserFn(name) => {
                if self.emitted_fns.contains(name) {
                    let mut parts = Vec::new();
                    for a in args {
                        parts.push(self.expr(a)?);
                    }
                    Ok(format!("{}({})", js_ident(name), parts.join(", ")))
                } else {
                    Err(self.unsupported("user function calls in edit bodies (8.1 emits edit components only)"))
                }
            }
            Callee::Constructor(_) => Err(self.unsupported("constructor calls in edit bodies")),
        }
    }
}

fn edit_fn_name(block_name: &str) -> String {
    format!("__wpx_edit_{}", block_asset_stem(block_name).replace('-', "_"))
}

fn collect_user_calls_expr(e: &WExpr, out: &mut Vec<String>, fn_names: &HashSet<String>) {
    match &e.kind {
        WExprKind::Call { callee: Callee::UserFn(name), args } => {
            out.push(name.clone());
            for a in args {
                collect_user_calls_expr(a, out, fn_names);
            }
        }
        WExprKind::Call { args, .. } => {
            for a in args {
                collect_user_calls_expr(a, out, fn_names);
            }
        }
        WExprKind::MethodCall { receiver, args, .. } => {
            collect_user_calls_expr(receiver, out, fn_names);
            for a in args {
                collect_user_calls_expr(a, out, fn_names);
            }
        }
        WExprKind::Unary { expr, .. }
        | WExprKind::EarlyExit { value: expr, .. }
        | WExprKind::Convert { arg: expr, .. }
        | WExprKind::RoundDecimal { arg: expr, .. }
        | WExprKind::Input { arg: expr }
        | WExprKind::FieldGet { receiver: expr, .. } => collect_user_calls_expr(expr, out, fn_names),
        WExprKind::Binary { lhs, rhs, .. } | WExprKind::Coalesce { lhs, rhs, .. } => {
            collect_user_calls_expr(lhs, out, fn_names);
            collect_user_calls_expr(rhs, out, fn_names);
        }
        WExprKind::Index { base, index } => {
            collect_user_calls_expr(base, out, fn_names);
            collect_user_calls_expr(index, out, fn_names);
        }
        WExprKind::ListLit(items) => {
            for i in items {
                collect_user_calls_expr(i, out, fn_names);
            }
        }
        WExprKind::RecordLit(entries) => {
            for (_, v) in entries {
                collect_user_calls_expr(v, out, fn_names);
            }
        }
        WExprKind::Match { subject, arms, .. } => {
            collect_user_calls_expr(subject, out, fn_names);
            for (_, v) in arms {
                collect_user_calls_expr(v, out, fn_names);
            }
        }
        WExprKind::Success { value } => {
            if let Some(v) = value {
                collect_user_calls_expr(v, out, fn_names);
            }
        }
        WExprKind::Failure { code, message } => {
            collect_user_calls_expr(code, out, fn_names);
            collect_user_calls_expr(message, out, fn_names);
        }
        WExprKind::Persistence(op) => match op {
            PersistenceOp::Find { id, .. }
            | PersistenceOp::FindOrFail { id, .. }
            | PersistenceOp::Lock { id, .. }
            | PersistenceOp::RefreshType { id, .. } => collect_user_calls_expr(id, out, fn_names),
            PersistenceOp::Create { record, .. } => collect_user_calls_expr(record, out, fn_names),
            PersistenceOp::Save { receiver, .. } | PersistenceOp::RefreshInstance { receiver } => {
                collect_user_calls_expr(receiver, out, fn_names);
            }
        },
        WExprKind::QueryPlan(plan) => {
            for p in &plan.predicates {
                collect_user_calls_predicate(p, out, fn_names);
            }
            if let Some((a, b)) = &plan.page {
                collect_user_calls_expr(a, out, fn_names);
                collect_user_calls_expr(b, out, fn_names);
            }
            if let Some(l) = &plan.limit {
                collect_user_calls_expr(l, out, fn_names);
            }
        }
        WExprKind::Template(t) => {
            for it in &t.items {
                collect_user_calls_template(it, out, fn_names);
            }
        }
        WExprKind::Block(stmts) => collect_user_calls_stmts(stmts, out, fn_names),
        WExprKind::Lit(_)
        | WExprKind::Ident(_)
        | WExprKind::Self_
        | WExprKind::FieldRef { .. }
        | WExprKind::Validated => {}
    }
}

fn collect_user_calls_predicate(p: &WPredicate, out: &mut Vec<String>, fn_names: &HashSet<String>) {
    match p {
        WPredicate::Compare { value, .. } => collect_user_calls_expr(value, out, fn_names),
        WPredicate::IsNull { .. } => {}
        WPredicate::And(xs) | WPredicate::Or(xs) => {
            for x in xs {
                collect_user_calls_predicate(x, out, fn_names);
            }
        }
        WPredicate::Expr(e) => collect_user_calls_expr(e, out, fn_names),
    }
}

fn collect_user_calls_template(it: &WTemplateItem, out: &mut Vec<String>, fn_names: &HashSet<String>) {
    match it {
        WTemplateItem::Output { expr, .. } => collect_user_calls_expr(expr, out, fn_names),
        WTemplateItem::Element { attrs, children, .. } => {
            for (aname, v, _) in attrs {
                if aname.starts_with("on_") {
                    if let WExprKind::Ident(n) = &v.kind {
                        if fn_names.contains(n) {
                            out.push(n.clone());
                        }
                    }
                }
                collect_user_calls_expr(v, out, fn_names);
            }
            for c in children {
                collect_user_calls_template(c, out, fn_names);
            }
        }
        WTemplateItem::Table { source, body, .. } => {
            collect_user_calls_expr(source, out, fn_names);
            for c in body {
                collect_user_calls_template(c, out, fn_names);
            }
        }
        WTemplateItem::Unsafe { .. } | WTemplateItem::Return { .. } => {}
    }
}

fn collect_user_calls_stmts(stmts: &[WStmt], out: &mut Vec<String>, fn_names: &HashSet<String>) {
    for s in stmts {
        match &s.kind {
            WStmtKind::Let { value, .. } | WStmtKind::Const { value, .. } => collect_user_calls_expr(value, out, fn_names),
            WStmtKind::Assign { place, value } => {
                match place {
                    WPlace::Field { receiver, .. } => collect_user_calls_expr(receiver, out, fn_names),
                    WPlace::Index { base, index } => {
                        collect_user_calls_expr(base, out, fn_names);
                        collect_user_calls_expr(index, out, fn_names);
                    }
                    _ => {}
                }
                collect_user_calls_expr(value, out, fn_names);
            }
            WStmtKind::Return(Some(e)) => collect_user_calls_expr(e, out, fn_names),
            WStmtKind::Return(None) | WStmtKind::Break | WStmtKind::Continue | WStmtKind::UnsafePhp { .. } => {}
            WStmtKind::If { cond, then, else_ifs, else_ } => {
                collect_user_calls_expr(cond, out, fn_names);
                collect_user_calls_stmts(then, out, fn_names);
                for (c, b) in else_ifs {
                    collect_user_calls_expr(c, out, fn_names);
                    collect_user_calls_stmts(b, out, fn_names);
                }
                if let Some(b) = else_ {
                    collect_user_calls_stmts(b, out, fn_names);
                }
            }
            WStmtKind::While { cond, body } => {
                collect_user_calls_expr(cond, out, fn_names);
                collect_user_calls_stmts(body, out, fn_names);
            }
            WStmtKind::ForIn { iterable, body, .. } => {
                collect_user_calls_expr(iterable, out, fn_names);
                collect_user_calls_stmts(body, out, fn_names);
            }
            WStmtKind::Transaction { body, .. } => collect_user_calls_stmts(body, out, fn_names),
            WStmtKind::ExprStmt(e) => collect_user_calls_expr(e, out, fn_names),
        }
    }
}

/// WPX type -> TypeScript type (addendum D-189).
fn ts_type(ty: &Ty) -> String {
    match ty {
        Ty::Str | Ty::Email | Ty::DateTime | Ty::Decimal { .. } => "string".to_string(),
        Ty::Int => "number".to_string(),
        Ty::Bool => "boolean".to_string(),
        Ty::Void => "void".to_string(),
        Ty::Null => "null".to_string(),
        Ty::Nullable(inner) => format!("{} | null", ts_type(inner)),
        Ty::List(inner) => format!("{}[]", ts_type(inner)),
        Ty::Map(k, v) => format!("Record<{}, {}>", ts_type(k), ts_type(v)),
        Ty::Record(fields) => {
            let parts: Vec<String> = fields.iter().map(|(n, t)| format!("{}: {}", n, ts_type(t))).collect();
            format!("{{ {} }}", parts.join("; "))
        }
        Ty::Instance(name) => name.clone(),
        Ty::Result(inner) => format!(
            "{{ ok: true; value: {} }} | {{ ok: false; error: WpxError }}",
            ts_type(inner)
        ),
        Ty::Query { model, .. } => format!("{model}[]"),
        Ty::FieldRef { ty, .. } => ts_type(ty),
        Ty::Unknown | Ty::Predicate(_) => "unknown".to_string(),
        Ty::Direction => "unknown".to_string(),
    }
}

fn collect_returns(stmts: &[WStmt], out: &mut Vec<WExpr>) {
    for s in stmts {
        match &s.kind {
            WStmtKind::Return(Some(e)) => out.push(e.clone()),
            WStmtKind::If { then, else_ifs, else_, .. } => {
                collect_returns(then, out);
                for (_, b) in else_ifs {
                    collect_returns(b, out);
                }
                if let Some(b) = else_ {
                    collect_returns(b, out);
                }
            }
            WStmtKind::While { body, .. } | WStmtKind::ForIn { body, .. } | WStmtKind::Transaction { body, .. } => {
                collect_returns(body, out);
            }
            WStmtKind::Let { value, .. } | WStmtKind::Const { value, .. } => {
                if let WExprKind::Block(inner) = &value.kind {
                    collect_returns(inner, out);
                }
            }
            _ => {}
        }
    }
}

fn infer_return_type(e: &WEndpoint, exprs: &[WExpr]) -> String {
    let mut seen: Vec<String> = Vec::new();
    let mut push = |t: String, seen: &mut Vec<String>| {
        if !seen.iter().any(|x| x == &t) {
            seen.push(t);
        }
    };
    for e2 in exprs {
        // Error paths are not part of the success type.
        match &e2.kind {
            WExprKind::Failure { .. } => continue,
            WExprKind::EarlyExit { value } if matches!(value.kind, WExprKind::Failure { .. }) => continue,
            _ => {}
        }
        let t = match &e2.kind {
            WExprKind::QueryPlan(plan) => {
                if e.paginate.is_some() {
                    format!("{{ items: {}[]; page: number; per_page: number; total: number }}", plan.model)
                } else {
                    format!("{}[]", plan.model)
                }
            }
            WExprKind::Persistence(op) => match op {
                PersistenceOp::Create { model, .. }
                | PersistenceOp::FindOrFail { model, .. }
                | PersistenceOp::Lock { model, .. }
                | PersistenceOp::RefreshType { model, .. } => model.clone(),
                PersistenceOp::Find { model, .. } => format!("{model} | null"),
                PersistenceOp::Save { .. } | PersistenceOp::RefreshInstance { .. } => match &e2.ty {
                    Ty::Result(inner) => ts_type(inner),
                    other => ts_type(other),
                },
            },
            _ => match &e2.ty {
                Ty::Result(inner) => ts_type(inner),
                other => ts_type(other),
            },
        };
        push(t, &mut seen);
    }
    let filtered: Vec<String> = if seen.len() > 1 {
        seen.iter().filter(|t| t.as_str() != "unknown").cloned().collect()
    } else {
        seen.clone()
    };
    if filtered.is_empty() {
        "unknown".to_string()
    } else {
        filtered.join(" | ")
    }
}

fn pascal_segment(seg: &str) -> String {
    let mut out = String::new();
    for part in seg.split(['-', '_']) {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.push_str(&first.to_ascii_uppercase().to_string());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn client_fn_name(method: &str, path: &str) -> String {
    let mut name = method.to_lowercase();
    for seg in path.split('/').filter(|s| !s.is_empty()) {
        if seg.starts_with('{') && seg.ends_with('}') {
            name.push_str(&format!("By{}", pascal_segment(&seg[1..seg.len() - 1])));
        } else {
            name.push_str(&pascal_segment(seg));
        }
    }
    if name == method.to_lowercase() {
        name.push_str("Root");
    }
    name
}

fn gen_types_dts(program: &WpirProgram) -> Option<String> {
    let mut models: Vec<&WModel> = Vec::new();
    for m in &program.modules {
        for d in &m.decls {
            if let WDecl::Model(mm) = d {
                models.push(mm);
            }
        }
    }
    if models.is_empty() {
        return None;
    }
    let mut out = String::new();
    out.push_str("export interface WpxError {\n  code: string;\n  message: string;\n  data?: unknown;\n}\n\n");
    out.push_str("export type WpxResult<T> = { ok: true; value: T } | { ok: false; error: WpxError };\n");
    for mm in models {
        out.push_str(&format!("\nexport interface {} {{\n", mm.name));
        for f in &mm.fields {
            out.push_str(&format!("  {}: {};\n", f.name, ts_type(&f.ty)));
        }
        out.push_str("}\n");
    }
    Some(out)
}

fn gen_client_ts(program: &WpirProgram, slug: &str, api: &str) -> Option<String> {
    let endpoints: Vec<&WEndpoint> = program
        .modules
        .iter()
        .flat_map(|m| m.decls.iter())
        .filter_map(|d| if let WDecl::Endpoint(e) = d { Some(e) } else { None })
        .collect();
    if endpoints.is_empty() {
        return None;
    }
    let model_names: HashSet<String> = program
        .modules
        .iter()
        .flat_map(|m| m.decls.iter())
        .filter_map(|d| if let WDecl::Model(mm) = d { Some(mm.name.clone()) } else { None })
        .collect();

    let mut used_models: Vec<String> = Vec::new();
    let mut bodies = String::new();
    for e in &endpoints {
        let mut returns: Vec<WExpr> = Vec::new();
        collect_returns(&e.body, &mut returns);
        let ret = infer_return_type(e, &returns);
        for name in &model_names {
            if ret.contains(name.as_str()) && !used_models.contains(name) {
                used_models.push(name.clone());
            }
        }

        // Argument fields: params block, then pagination, then validate
        // (validate wins on name collision).
        let mut fields: Vec<(String, String, bool)> = Vec::new(); // (name, ts type, optional)
        let mut set_field = |name: &str, ty: String, optional: bool, fields: &mut Vec<(String, String, bool)>| {
            if let Some(existing) = fields.iter_mut().find(|(n, _, _)| n == name) {
                existing.1 = ty;
                existing.2 = optional;
            } else {
                fields.push((name.to_string(), ty, optional));
            }
        };
        for p in &e.params {
            let optional = p.default.is_some() || p.ty.is_nullable();
            set_field(&p.name, ts_type(&p.ty), optional, &mut fields);
        }
        if e.paginate.is_some() {
            set_field("page", "number".to_string(), true, &mut fields);
            set_field("per_page", "number".to_string(), true, &mut fields);
        }
        let mutating = matches!(e.method.as_str(), "POST" | "PUT" | "PATCH" | "DELETE");
        if mutating {
            for v in &e.validate {
                let required = v.constraint.atoms.iter().any(|a| a.name == "required");
                set_field(&v.field, "string".to_string(), !required, &mut fields);
            }
        }

        let fn_name = client_fn_name(&e.method, &e.path);
        let mut sig_parts: Vec<String> = Vec::new();
        for pp in &e.path_params {
            sig_parts.push(format!("{}: string", pp));
        }
        if !fields.is_empty() {
            let field_strs: Vec<String> = fields
                .iter()
                .map(|(n, t, opt)| format!("{}{}: {}", n, if *opt { "?" } else { "" }, t))
                .collect();
            sig_parts.push(format!("args: {{ {} }}", field_strs.join("; ")));
        }
        // URL template with encoded path params.
        let mut url_template = String::new();
        let base = format!("{}/{}{}", slug, api, e.path);
        let mut rest = base.as_str();
        for pp in &e.path_params {
            let needle = format!("{{{pp}}}");
            if let Some(pos) = rest.find(&needle) {
                url_template.push_str(&rest[..pos]);
                url_template.push_str(&format!("${{encodeURIComponent({pp})}}"));
                rest = &rest[pos + needle.len()..];
            }
        }
        url_template.push_str(rest);

        let mut body = String::new();
        body.push_str(&format!(
            "export async function {}({}): Promise<{}> {{\n",
            fn_name,
            sig_parts.join(", "),
            ret
        ));
        body.push_str("  const root = (window as any).wpApiSettings?.root ?? \"\";\n");
        let mut url_expr = format!("`${{root}}{url_template}`");
        if !mutating && !fields.is_empty() {
            body.push_str("  const qs = args ? \"?\" + Object.entries(args).filter(function (kv) { return kv[1] !== undefined && kv[1] !== null; }).map(function (kv) { return kv[0] + \"=\" + encodeURIComponent(String(kv[1])); }).join(\"&\") : \"\";\n");
            url_expr = format!("(`${{root}}{url_template}` + qs)");
        }
        let mut fetch_args = format!("\"{}\"", e.method);
        let mut opts = format!("{{ method: {}, credentials: \"same-origin\", headers: {{ \"X-WP-Nonce\": (window as any).wpApiSettings?.nonce ?? \"\" }}", fetch_args);
        fetch_args.clear();
        if mutating && !fields.is_empty() {
            opts.push_str(", body: JSON.stringify(args ?? {})");
        }
        opts.push('}');
        body.push_str(&format!("  const res = await fetch({}, {});\n", url_expr, opts));
        body.push_str("  if (!res.ok) { throw await res.json(); }\n");
        body.push_str("  return (await res.json()) as unknown as ");
        body.push_str(&ret);
        body.push_str(";\n}\n\n");
        bodies.push_str(&body);
    }

    let mut out = String::new();
    if !used_models.is_empty() {
        let mut sorted = used_models.clone();
        sorted.sort();
        out.push_str(&format!("import type {{ {} }} from \"./types\";\n\n", sorted.join(", ")));
    }
    out.push_str(&bodies);
    Some(out)
}

pub fn generate_js(program: &WpirProgram, slug: &str, api: &str) -> Result<Vec<GenJsFile>, String> {
    // Top-level functions and components by emitted JS name (8.2/8.4;
    // methods are not emitted).
    let mut fn_map: HashMap<String, (Vec<String>, &Vec<WStmt>, wpx_ast::Span, String)> = HashMap::new();
    for m in &program.modules {
        for d in &m.decls {
            match d {
                WDecl::Fn(f) => {
                    fn_map.entry(f.name.clone()).or_insert_with(|| {
                        (
                            f.params.iter().map(|p| p.name.clone()).collect(),
                            &f.body,
                            f.span,
                            format!("fn {}", f.name),
                        )
                    });
                }
                WDecl::Component(c) => {
                    fn_map.entry(component_fn_name(&c.name)).or_insert_with(|| {
                        (
                            c.params.iter().map(|p| p.name.clone()).collect(),
                            &c.body,
                            c.span,
                            format!("component {}", c.name),
                        )
                    });
                }
                _ => {}
            }
        }
    }

    let mut files = Vec::new();
    for m in &program.modules {
        for d in &m.decls {
            let WDecl::Block(b) = d else { continue };
            let Some(edit) = &b.edit else { continue };

            // Reachable pure functions (BFS from the edit body).
            let mut reachable: Vec<String> = Vec::new();
            let mut seen: HashSet<String> = HashSet::new();
            let fn_names: HashSet<String> = fn_map.keys().cloned().collect();
            let mut queue: Vec<String> = Vec::new();
            collect_user_calls_stmts(&edit.body, &mut queue, &fn_names);
            while let Some(name) = queue.first().cloned() {
                queue.remove(0);
                if !seen.insert(name.clone()) {
                    continue;
                }
                if let Some((_, body, _, _)) = fn_map.get(&name) {
                    reachable.push(name.clone());
                    collect_user_calls_stmts(body, &mut queue, &fn_names);
                } else {
                    return Err(format!(
                        "JavaScript generation (8.2) cannot resolve function `{name}` called from a block edit body"
                    ));
                }
            }

            let mut em = Emitter {
                helpers: Helpers::default(),
                state_vars: HashMap::new(),
                emitted_fns: reachable.iter().cloned().collect(),
                edit_setter: edit.set_param.clone(),
            };
            let fn_name = edit_fn_name(&b.name);

            // Emit reachable fns/components first (helpers flags settle),
            // then assemble in file order with line tracking (9.5 maps).
            let mut fn_chunks: Vec<(String, Option<(wpx_ast::Span, String)>)> = Vec::new();
            for name in &reachable {
                let (param_names, body, span, label) = &fn_map[name];
                let params: Vec<String> = param_names.iter().map(|p| js_ident(p)).collect();
                let body_code = em.stmts(body, "  ")?;
                let chunk = format!("function {}({}) {{\n{}}}\n\n", js_ident(name), params.join(", "), body_code);
                fn_chunks.push((chunk, Some((*span, label.clone()))));
            }
            let body_code = em.stmts(&edit.body, "  ")?;
            let edit_params = match &edit.set_param {
                Some(sp) => format!("{}, {}", js_ident(&edit.param), js_ident(sp)),
                None => js_ident(&edit.param),
            };
            let edit_chunk = format!("function {}({}) {{\n{}}}\n\n", fn_name, edit_params, body_code);

            let mut imports = vec!["createElement".to_string()];
            if em.helpers.fragment {
                imports.push("Fragment".to_string());
            }
            if em.helpers.use_state {
                imports.push("useState".to_string());
            }
            let mut chunks: Vec<(String, Option<(wpx_ast::Span, String)>)> = Vec::new();
            chunks.push((format!("import {{ {} }} from \"@wordpress/element\";\n", imports.join(", ")), None));
            chunks.push(("import { registerBlockType } from \"@wordpress/blocks\";\n".to_string(), None));
            if em.helpers.inspector_controls {
                chunks.push(("import { InspectorControls } from \"@wordpress/block-editor\";\n".to_string(), None));
            }
            {
                let mut comps: Vec<&str> = Vec::new();
                if em.helpers.text_control {
                    comps.push("TextControl");
                }
                if em.helpers.toggle_control {
                    comps.push("ToggleControl");
                }
                if !comps.is_empty() {
                    chunks.push((format!("import {{ {} }} from \"@wordpress/components\";\n", comps.join(", ")), None));
                }
            }
            chunks.push(("\n".to_string(), None));
            let helpers_text = helper_defs(&em.helpers);
            if !helpers_text.is_empty() {
                chunks.push((helpers_text, None));
            }
            chunks.extend(fn_chunks);
            chunks.push((edit_chunk, Some((edit.span, format!("block {} edit", b.name)))));
            let mut reg: Vec<String> = Vec::new();
            if let Some(t) = &b.title {
                reg.push(format!("title: {}", json_str(t)));
            }
            if let Some(c) = &b.category {
                reg.push(format!("category: {}", json_str(c)));
            }
            reg.push(format!("edit: {fn_name}"));
            reg.push("save: function () { return null; }".to_string());
            chunks.push((format!("registerBlockType({}, {{\n  {}\n}});\n", json_str(&b.name), reg.join(",\n  ")), None));

            let mut out = String::new();
            let mut entries: Vec<LineMapEntry> = Vec::new();
            let mut cursor: u32 = 0;
            for (text, mapped) in &chunks {
                let lines_here = text.matches('\n').count() as u32;
                if let Some((span, label)) = mapped {
                    for i in 0..lines_here {
                        entries.push(LineMapEntry {
                            gen_line: cursor + i + 1,
                            file_id: span.file_id,
                            start: span.start,
                            end: span.end,
                            decl: label.clone(),
                        });
                    }
                }
                out.push_str(text);
                cursor += lines_here;
            }
            files.push(GenJsFile {
                path: format!("assets/blocks/{}/{}.js", block_asset_stem(&b.name), block_asset_stem(&b.name)),
                contents: out,
                line_maps: entries,
            });
        }
    }
    if let Some(types) = gen_types_dts(program) {
        files.push(GenJsFile { path: "assets/api/types.d.ts".to_string(), contents: types, line_maps: Vec::new() });
    }
    if let Some(client) = gen_client_ts(program, slug, api) {
        files.push(GenJsFile { path: "assets/api/client.ts".to_string(), contents: client, line_maps: Vec::new() });
    }
    Ok(files)
}
