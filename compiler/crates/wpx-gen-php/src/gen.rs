use std::collections::{HashMap, HashSet};

use wpx_ast::*;
use wpx_check::Ty;
use wpx_resolve::ResolvedProject;
use wpx_wpir::wpir::*;

use crate::helpers;

pub struct GenFile {
    pub path: String,
    pub contents: String,
}

pub struct GeneratedArtifact {
    pub files: Vec<GenFile>,
    pub slug: String,
}

struct ModelGenInfo {
    ns: String,
    storage: StorageKind,
    fields: Vec<MFieldG>,
}

#[derive(Clone)]
struct MFieldG {
    name: String,
    ty: Ty,
    primary: bool,
    has_default: bool,
    default: Option<LitVal>,
    auto: Option<AutoKind>,
    nullable: bool,
}

pub struct Gen {
    root_ns: String,
    slug: String,
    api: String,
    plugin_name: String,
    version: String,
    php_req: String,
    wp_req: String,
    pkg_ns: HashMap<String, String>,
    symbol_pkg: HashMap<String, String>,
    classes: HashSet<String>,
    models: HashMap<String, ModelGenInfo>,
    fields_by_type: HashMap<String, Vec<(String, Ty, bool)>>,
    fn_params: HashMap<String, Vec<Ty>>,
    method_params: HashMap<(String, String), Vec<Ty>>,
    bindings: HashMap<String, String>,
    binding_tys: HashMap<String, Ty>,
}

pub fn generate(project: &ResolvedProject, program: &WpirProgram) -> GeneratedArtifact {
    let mut gen = Gen::new(project, program);
    let mut files: Vec<GenFile> = Vec::new();
    for (path, contents) in helpers::helper_files(&gen.root_ns) {
        files.push(GenFile { path, contents });
    }
    for m in &program.modules {
        let contents = gen.gen_module(m);
        let path = format!("src/{}/{}.php", gen.pkg_ns.get(&m.package_id).cloned().unwrap_or_else(|| gen.root_ns.clone()), sanitize_path(&m.path));
        files.push(GenFile { path, contents });
    }
    files.push(GenFile { path: format!("{}.php", gen.slug), contents: gen.gen_bootstrap(program) });
    files.push(GenFile { path: "wpx/autoload.php".to_string(), contents: gen.gen_autoload(program) });
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let slug = gen.slug.clone();
    let _ = &mut gen;
    GeneratedArtifact { files, slug }
}

fn sanitize_path(p: &str) -> String {
    p.strip_suffix(".wpx").unwrap_or(p).to_string()
}

pub fn slug_normalize(slug: &str) -> String {
    let mut out = String::new();
    for seg in slug.split('-') {
        if seg.is_empty() {
            continue;
        }
        let mut chars = seg.chars();
        match chars.next() {
            Some(first) if first.is_ascii_digit() => {
                out.push('N');
                out.push_str(seg);
            }
            Some(first) => {
                out.extend(first.to_uppercase());
                out.push_str(chars.as_str());
            }
            None => {}
        }
    }
    if out.is_empty() { "App".to_string() } else { out }
}

pub fn php_ident(name: &str) -> String {
    const RESERVED: &[&str] = &[
        "abstract", "and", "array", "as", "break", "callable", "case", "catch", "class", "clone",
        "const", "continue", "declare", "default", "do", "echo", "else", "elseif", "empty",
        "enddeclare", "endfor", "endforeach", "endif", "endswitch", "endwhile", "extends", "final",
        "finally", "fn", "for", "foreach", "function", "global", "goto", "if", "implements",
        "include", "include_once", "instanceof", "insteadof", "interface", "isset", "list",
        "match", "namespace", "new", "or", "print", "private", "protected", "public", "readonly",
        "require", "require_once", "return", "static", "switch", "throw", "trait", "try", "unset",
        "use", "var", "while", "xor", "yield",
    ];
    if RESERVED.contains(&name.to_ascii_lowercase().as_str()) {
        format!("{}__wpx", name)
    } else {
        name.to_string()
    }
}

impl Gen {
    fn new(project: &ResolvedProject, program: &WpirProgram) -> Self {
        let mut slug = "app".to_string();
        let mut api = "v1".to_string();
        let mut plugin_name = "WPX Plugin".to_string();
        let mut version = "0.1.0".to_string();
        let mut php_req = "8.3".to_string();
        let mut wp_req = "6.5".to_string();
        let mut app_pkg: Option<String> = None;
        for f in &project.files {
            if let CompilationUnit::App(a) = &f.unit {
                app_pkg = Some(f.package_id.clone());
                for e in &a.plugin.header.entries {
                    match e {
                        HeaderEntry::Name { value, .. } => plugin_name = value.clone(),
                        HeaderEntry::Slug { value, .. } => slug = value.clone(),
                        HeaderEntry::Version { value, .. } => version = value.clone(),
                        HeaderEntry::ApiVersion { value, .. } => api = value.clone(),
                        HeaderEntry::Requires { requirements, .. } => {
                            for r in requirements {
                                let v = extract_version(&r.constraint);
                                if r.target == "php" {
                                    php_req = v;
                                } else if r.target == "wordpress" {
                                    wp_req = v;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                break;
            }
        }
        let root_ns = slug_normalize(&slug);
        let mut pkg_ns: HashMap<String, String> = HashMap::new();
        let mut symbol_pkg: HashMap<String, String> = HashMap::new();
        let mut classes: HashSet<String> = HashSet::new();
        let mut models: HashMap<String, ModelGenInfo> = HashMap::new();
        let mut fields_by_type: HashMap<String, Vec<(String, Ty, bool)>> = HashMap::new();
        let mut fn_params: HashMap<String, Vec<Ty>> = HashMap::new();
        let mut method_params: HashMap<(String, String), Vec<Ty>> = HashMap::new();
        let mut bindings: HashMap<String, String> = HashMap::new();
        let mut binding_tys: HashMap<String, Ty> = HashMap::new();

        for m in &program.modules {
            let ns = if Some(&m.package_id) == app_pkg.as_ref() {
                root_ns.clone()
            } else {
                let last = m.package_id.rsplit('/').next().unwrap_or(&m.package_id).to_string();
                slug_normalize(&last)
            };
            pkg_ns.insert(m.package_id.clone(), ns.clone());
            for d in &m.decls {
                match d {
                    WDecl::Fn(f) => {
                        symbol_pkg.insert(f.name.clone(), m.package_id.clone());
                        fn_params.insert(f.name.clone(), f.params.iter().map(|p| p.ty.clone()).collect());
                    }
                    WDecl::Class(c) => {
                        symbol_pkg.insert(c.name.clone(), m.package_id.clone());
                        classes.insert(c.name.clone());
                        fields_by_type.insert(c.name.clone(), c.fields.iter().map(|f| (f.name.clone(), f.ty.clone(), f.is_const)).collect());
                        for meth in &c.methods {
                            method_params.insert((c.name.clone(), meth.name.clone()), meth.params.iter().map(|p| p.ty.clone()).collect());
                        }
                    }
                    WDecl::Model(mm) => {
                        symbol_pkg.insert(mm.name.clone(), m.package_id.clone());
                        fields_by_type.insert(mm.name.clone(), mm.fields.iter().map(|f| (f.name.clone(), f.ty.clone(), false)).collect());
                        for meth in &mm.methods {
                            method_params.insert((mm.name.clone(), meth.name.clone()), meth.params.iter().map(|p| p.ty.clone()).collect());
                        }
                        let fields: Vec<MFieldG> = mm.fields.iter().map(|f| MFieldG {
                            name: f.name.clone(),
                            ty: f.ty.clone(),
                            primary: f.primary,
                            has_default: f.default.is_some(),
                            default: f.default.clone(),
                            auto: f.auto,
                            nullable: f.ty.is_nullable(),
                        }).collect();
                        models.insert(mm.name.clone(), ModelGenInfo {
                            ns: ns.clone(),
                            storage: mm.storage,
                            fields,
                        });
                    }
                    WDecl::Binding(b) => {
                        if b.name != "_" {
                            bindings.insert(b.name.clone(), m.package_id.clone());
                            binding_tys.insert(b.name.clone(), b.ty.clone());
                        }
                    }
                    _ => {}
                }
            }
        }
        if app_pkg.is_none() {
            for m in &program.modules {
                pkg_ns.entry(m.package_id.clone()).or_insert_with(|| root_ns.clone());
            }
        }
        Gen {
            root_ns,
            slug,
            api,
            plugin_name,
            version,
            php_req,
            wp_req,
            pkg_ns,
            symbol_pkg,
            classes,
            models,
            fields_by_type,
            fn_params,
            method_params,
            bindings,
            binding_tys,
        }
    }

    fn ns_of_package(&self, pkg: &str) -> String {
        self.pkg_ns.get(pkg).cloned().unwrap_or_else(|| self.root_ns.clone())
    }

    fn ns_of_symbol(&self, name: &str) -> String {
        match self.symbol_pkg.get(name) {
            Some(pkg) => self.ns_of_package(pkg),
            None => self.root_ns.clone(),
        }
    }

    fn class_ref(&self, name: &str) -> String {
        format!("\\{}\\{}", self.ns_of_symbol(name), php_ident(name))
    }

    fn php_type(&self, ty: &Ty) -> String {
        match ty {
            Ty::Int => "int".to_string(),
            Ty::Bool => "bool".to_string(),
            Ty::Str | Ty::Email | Ty::DateTime => "string".to_string(),
            Ty::Decimal { .. } => "string".to_string(),
            Ty::Void => "void".to_string(),
            Ty::Null => "mixed".to_string(),
            Ty::Unknown => "mixed".to_string(),
            Ty::Nullable(inner) => {
                if matches!(&**inner, Ty::Void) {
                    "mixed".to_string()
                } else {
                    format!("?{}", self.php_type(inner))
                }
            }
            Ty::List(_) | Ty::Map(..) | Ty::Record(_) => "array".to_string(),
            Ty::Result(_) => format!("\\{}\\WPX\\Result", self.root_ns),
            Ty::Query { .. } => format!("\\{}\\WPX\\Query", self.root_ns),
            Ty::Instance(name) => self.class_ref(name),
            Ty::FieldRef { .. } | Ty::Predicate(_) | Ty::Direction => "mixed".to_string(),
        }
    }

    fn gen_module(&self, m: &WpirModule) -> String {
        let mut ctx = Ctx::new(self, m.package_id.clone());
        ctx.file_path = m.path.clone();
        let mut out = String::new();
        out.push_str("<?php\ndeclare(strict_types=1);\n\n");
        out.push_str(&format!("namespace {};\n\n", ctx.ns));
        for (idx, d) in m.decls.iter().enumerate() {
            out.push_str(&format!("// wpx: {} decl {}\n", m.path, idx));
            for line in self.gen_decl(d, idx, &mut ctx) {
                out.push_str(&line);
                out.push('\n');
            }
            out.push('\n');
        }
        out
    }

    fn gen_autoload(&self, program: &WpirProgram) -> String {
        let mut entries: Vec<(String, String)> = Vec::new();
        for helper in ["Result", "Decimal", "Util", "Query"] {
            entries.push((format!("{}\\WPX\\{}", self.root_ns, helper), format!("__DIR__ . '/vendor/{}.php'", helper)));
        }
        for m in &program.modules {
            let ns = self.ns_of_package(&m.package_id);
            let src_path = format!("src/{}/{}.php", ns, sanitize_path(&m.path));
            for d in &m.decls {
                match d {
                    WDecl::Class(c) => entries.push((format!("{}\\{}", ns, php_ident(&c.name)), format!("__DIR__ . '/../{}'", src_path))),
                    WDecl::Model(mm) => entries.push((format!("{}\\{}", ns, php_ident(&mm.name)), format!("__DIR__ . '/../{}'", src_path))),
                    _ => {}
                }
            }
        }
        entries.sort();
        entries.dedup();
        let mut out = String::from("<?php\ndeclare(strict_types=1);\n\nreturn [\n");
        for (cls, path) in &entries {
            out.push_str(&format!("    '{}' => {},\n", cls.replace('\\', "\\\\"), path));
        }
        out.push_str("];\n");
        out
    }

    fn gen_bootstrap(&self, program: &WpirProgram) -> String {
        let mut out = String::new();
        out.push_str("<?php\n/*\n");
        out.push_str(&format!("Plugin Name: {}\n", self.plugin_name));
        out.push_str(&format!("Version: {}\n", self.version));
        out.push_str(&format!("Requires PHP: {}\n", self.php_req));
        out.push_str(&format!("Requires at least: {}\n", self.wp_req));
        out.push_str("*/\ndeclare(strict_types=1);\n\n");
        out.push_str("require_once __DIR__ . '/wpx/vendor/Result.php';\n");
        out.push_str("require_once __DIR__ . '/wpx/vendor/Decimal.php';\n");
        out.push_str("require_once __DIR__ . '/wpx/vendor/Util.php';\n");
        out.push_str("require_once __DIR__ . '/wpx/vendor/Query.php';\n");
        for m in &program.modules {
            let ns = self.ns_of_package(&m.package_id);
            out.push_str(&format!("require_once __DIR__ . '/src/{}/{}.php';\n", ns, sanitize_path(&m.path)));
        }
        out.push('\n');
        out.push_str("function __wpx_requirements_met(): bool\n{\n    return true;\n}\n\n");
        out.push_str("function __wpx_load_registrations(): void\n{\n");
        out.push_str("    if (!__wpx_requirements_met()) {\n");
        out.push_str("        \\add_action('admin_notices', static function (): void {\n");
        out.push_str("            echo '<div class=\"notice notice-warning\"><p>A required WPX plugin is missing.</p></div>';\n");
        out.push_str("        });\n        return;\n    }\n");
        for m in &program.modules {
            let ns = self.ns_of_package(&m.package_id);
            for d in &m.decls {
                match d {
                    WDecl::Hook(h) => {
                        out.push_str(&format!("    \\add_action('{}', '\\\\{}\\{}', 10, {});\n", h.name, ns, php_ident(&format!("__wpx_hook_{}", h.name)), h.params.len()));
                    }
                    WDecl::Filter(f) => {
                        out.push_str(&format!("    \\add_filter('{}', '\\\\{}\\{}', 10, {});\n", f.name, ns, php_ident(&format!("__wpx_filter_{}", f.name)), f.params.len()));
                    }
                    _ => {}
                }
            }
        }
        out.push_str("    \\add_action('rest_api_init', '__wpx_register_rest');\n");
        out.push_str("    \\add_action('init', '__wpx_register_init', 9);\n");
        out.push_str("    \\add_action('admin_menu', '__wpx_register_admin', 9);\n");
        out.push_str("}\n\n");
        out.push_str("\\add_action('plugins_loaded', '__wpx_load_registrations');\n\n");

        out.push_str("function __wpx_register_rest(): void\n{\n");
        for m in &program.modules {
            let ns = self.ns_of_package(&m.package_id);
            for (idx, d) in m.decls.iter().enumerate() {
                if let WDecl::Endpoint(e) = d {
                    let route = route_path(&e.path);
                    let (handler, perm) = endpoint_fn_names(e, idx);
                    out.push_str(&format!("    \\register_rest_route('{}/{}', '{}', [\n", self.slug, self.api, route));
                    out.push_str(&format!("        'methods' => ['{}'],\n", e.method));
                    out.push_str(&format!("        'callback' => '\\\\{}\\{}',\n", ns, handler));
                    out.push_str(&format!("        'permission_callback' => '\\\\{}\\{}',\n", ns, perm));
                    out.push_str("    ]);\n");
                }
            }
        }
        out.push_str("}\n\n");

        out.push_str("function __wpx_register_init(): void\n{\n");
        for m in &program.modules {
            for d in &m.decls {
                if let WDecl::PostType(p) = d {
                    out.push_str("    \\register_post_type(");
                    out.push_str(&format!("'{}', [", escape_sq(&p.name)));
                    if let Some(v) = &p.label { out.push_str(&format!("'label' => '{}', ", escape_sq(v))); }
                    if let Some(v) = p.public_flag { out.push_str(&format!("'public' => {}, ", php_bool(v))); }
                    if let Some(v) = p.show_ui { out.push_str(&format!("'show_ui' => {}, ", php_bool(v))); }
                    if !p.supports.is_empty() {
                        let vals: Vec<String> = p.supports.iter().map(|e| match &e.kind {
                            WExprKind::Lit(LitVal::Str(s)) => format!("'{}'", escape_sq(s)),
                            _ => "''".to_string(),
                        }).collect();
                        out.push_str(&format!("'supports' => [{}], ", vals.join(", ")));
                    }
                    if let Some(v) = p.show_in_rest { out.push_str(&format!("'show_in_rest' => {}, ", php_bool(v))); }
                    if let Some(v) = &p.rest_base { out.push_str(&format!("'rest_base' => '{}', ", escape_sq(v))); }
                    out.push_str("]);\n");
                }
            }
        }
        for m in &program.modules {
            let ns = self.ns_of_package(&m.package_id);
            for d in &m.decls {
                if let WDecl::Block(b) = d {
                    let render_fn = format!("__wpx_block_{}", slugify_fn(&b.name));
                    out.push_str(&format!("    \\register_block_type('{}', [\n", escape_sq(&b.name)));
                    if let Some(t) = &b.title { out.push_str(&format!("        'title' => '{}',\n", escape_sq(t))); }
                    if let Some(c) = &b.category { out.push_str(&format!("        'category' => '{}',\n", escape_sq(c))); }
                    out.push_str("        'attributes' => [\n");
                    for a in &b.attributes {
                        out.push_str(&format!("            '{}' => ['type' => '{}'", escape_sq(&a.name), block_attr_type(&a.ty)));
                        if let Some(def) = &a.default {
                            out.push_str(&format!(", 'default' => {}", lit_php(def)));
                        }
                        out.push_str("],\n");
                    }
                    out.push_str("        ],\n");
                    out.push_str(&format!("        'render_callback' => '\\\\{}\\{}',\n", ns, php_ident(&render_fn)));
                    out.push_str("    ]);\n");
                }
            }
        }
        out.push_str("}\n\n");

        out.push_str("function __wpx_register_admin(): void\n{\n");
        for m in &program.modules {
            let ns = self.ns_of_package(&m.package_id);
            for d in &m.decls {
                if let WDecl::AdminPage(a) = d {
                    let cb = format!("__wpx_admin_{}", slugify_fn(&a.slug));
                    out.push_str(&format!("    \\add_menu_page('{}', '{}', '{}', '{}', '\\\\{}\\{}', '{}', {});\n",
                        escape_sq(a.title.as_deref().unwrap_or("")),
                        escape_sq(&a.menu_label.clone().unwrap_or_else(|| a.title.clone().unwrap_or_default())),
                        escape_sq(&capability_of(&a.permission)),
                        escape_sq(&a.slug),
                        ns,
                        php_ident(&cb),
                        escape_sq(a.menu_icon.as_deref().unwrap_or("")),
                        a.menu_position.map(|v| v.to_string()).unwrap_or_else(|| "null".to_string()),
                    ));
                }
            }
        }
        out.push_str("}\n\n");

        out.push_str("\\register_activation_hook(__FILE__, '__wpx_activate');\n\n");
        out.push_str("function __wpx_activate(): void\n{\n");
        out.push_str("    if (\\is_multisite()) {\n        \\wp_die('WPX v0.1 does not support multisite.');\n    }\n");
        out.push_str("    __wpx_dbdelta();\n}\n\n");
        out.push_str("function __wpx_dbdelta(): void\n{\n");
        out.push_str("    global $wpdb;\n");
        out.push_str("    if (!\\function_exists('dbDelta')) {\n        require_once ABSPATH . 'wp-admin/includes/upgrade.php';\n    }\n");
        for m in &program.modules {
            for d in &m.decls {
                if let WDecl::Model(mm) = d {
                    if mm.storage == StorageKind::Table {
                        if let Some(table) = &mm.table {
                            let cols = ddl_columns(mm);
                            out.push_str(&format!("    $sql{} = \"CREATE TABLE IF NOT EXISTS {{$wpdb->prefix}}{} ({}) \" . $wpdb->get_charset_collate();\n", sanitize_ident(&mm.name), table, cols));
                            out.push_str(&format!("    dbDelta($sql{});\n", sanitize_ident(&mm.name)));
                        }
                    }
                }
            }
        }
        out.push_str("}\n");
        let key = slug_key(&self.slug);
        let mut out = out;
        for fname in ["__wpx_requirements_met", "__wpx_load_registrations", "__wpx_register_rest", "__wpx_register_init", "__wpx_register_admin", "__wpx_activate", "__wpx_dbdelta"] {
            let renamed = format!("__wpx_{}_{}", key, fname.strip_prefix("__wpx_").unwrap_or(fname));
            out = out.replace(fname, &renamed);
        }
        out
    }

    fn gen_decl(&self, d: &WDecl, idx: usize, ctx: &mut Ctx) -> Vec<String> {
        match d {
            WDecl::Fn(f) => vec![self.gen_function(f, ctx)],
            WDecl::Class(c) => self.gen_class(c, ctx),
            WDecl::Model(m) => self.gen_model(m, ctx),
            WDecl::PostType(p) => vec![format!("// wpx: postType {} registered in bootstrap (span {})", p.name, span_line(p.span))],
            WDecl::Endpoint(e) => self.gen_endpoint_fns(e, idx, ctx),
            WDecl::Hook(h) => vec![self.gen_hook_wrapper(h, ctx)],
            WDecl::Filter(f) => vec![self.gen_filter_wrapper(f, ctx)],
            WDecl::AdminPage(a) => vec![self.gen_admin_callback(a, ctx)],
            WDecl::Block(b) => vec![self.gen_block_render(b, ctx)],
            WDecl::Binding(b) => self.gen_binding(b, ctx),
        }
    }

    fn gen_binding(&self, b: &WBinding, ctx: &mut Ctx) -> Vec<String> {
        let saved = ctx.result_context;
        ctx.result_context = false;
        let (pre, code) = self.gen_expr_with_pre(&b.value, ctx, "");
        ctx.result_context = saved;
        let mut lines = pre;
        if b.is_const {
            lines.push(format!("const {} = {};", php_ident(&b.name), code));
        } else {
            lines.push(format!("$GLOBALS['{}'] = {};", binding_global(&self.slug, &b.name), code));
        }
        lines
    }

    pub(crate) fn var_ref(&self, name: &str, ctx: &Ctx) -> String {
        if ctx.is_local(name) {
            return format!("${}", name);
        }
        if self.bindings.contains_key(name) {
            return format!("$GLOBALS['{}']", binding_global(&self.slug, name));
        }
        format!("${}", name)
    }

    pub(crate) fn effective_ty(&self, e: &WExpr, ctx: &Ctx) -> Ty {
        if !e.ty.is_unknown() {
            return e.ty.clone();
        }
        if let WExprKind::Ident(name) = &e.kind {
            if let Some(t) = ctx.lookup_ty(name) {
                return t;
            }
        }
        Ty::Unknown
    }
}

fn binding_global(slug: &str, name: &str) -> String {
    format!("__wpx_{}_binding_{}", slug_key(slug), name)
}

fn slug_key(slug: &str) -> String {
    slug.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect()
}

fn extract_version(constraint: &str) -> String {
    let t = constraint.trim_start_matches(|c: char| !c.is_ascii_digit());
    let v: String = t.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    if v.is_empty() { "0".to_string() } else { v }
}

fn escape_sq(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

pub fn lit_php(l: &LitVal) -> String {
    match l {
        LitVal::Int(v) => v.to_string(),
        LitVal::Str(s) => format!("'{}'", escape_sq(s)),
        LitVal::Bool(b) => if *b { "true".to_string() } else { "false".to_string() },
        LitVal::Null => "null".to_string(),
    }
}

fn php_bool(b: bool) -> &'static str {
    if b { "true" } else { "false" }
}

fn span_line(s: Span) -> String {
    format!("{}:{}", s.file_id, s.start)
}

fn sanitize_ident(s: &str) -> String {
    let cleaned: String = s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect();
    if cleaned.is_empty() { "x".to_string() } else { cleaned }
}

pub fn slugify_fn(s: &str) -> String {
    let cleaned: String = s.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() { "x".to_string() } else { trimmed.to_string() }
}

fn route_path(path: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = path.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '{' {
            let mut j = i + 1;
            let mut name = String::new();
            while j < chars.len() && chars[j] != '}' {
                name.push(chars[j]);
                j += 1;
            }
            out.push_str(&format!("(?P<{}>[^/]+)", name));
            i = j + 1;
        } else {
            let mut seg = String::new();
            while i < chars.len() && chars[i] != '{' {
                seg.push(chars[i]);
                i += 1;
            }
            out.push_str(&regex_escape(&seg));
        }
    }
    out
}

fn regex_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if "\\.+*?()|[]{}^$".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn block_attr_type(ty: &Ty) -> &'static str {
    match ty {
        Ty::Int => "integer",
        Ty::Bool => "boolean",
        Ty::List(_) => "array",
        Ty::Map(..) | Ty::Record(_) => "object",
        _ => "string",
    }
}

fn capability_of(p: &Option<WPermission>) -> String {
    match p {
        Some(WPermission::Capability(c)) => c.clone(),
        _ => "read".to_string(),
    }
}

fn ddl_columns(m: &WModel) -> String {
    let mut cols: Vec<String> = Vec::new();
    let mut pk: Option<String> = None;
    for f in &m.fields {
        let col_type = match &f.ty {
            Ty::Int => {
                if f.primary {
                    pk = Some(f.name.clone());
                    "bigint(20) unsigned NOT NULL AUTO_INCREMENT".to_string()
                } else if f.ty.is_nullable() {
                    "bigint(20) NULL".to_string()
                } else {
                    "bigint(20) NOT NULL".to_string()
                }
            }
            Ty::Str | Ty::Email => if f.ty.is_nullable() { "longtext NULL".to_string() } else { "longtext NOT NULL".to_string() },
            Ty::Bool => if f.ty.is_nullable() { "tinyint(1) NULL".to_string() } else { "tinyint(1) NOT NULL".to_string() },
            Ty::DateTime => if f.ty.is_nullable() { "datetime NULL".to_string() } else { "datetime NOT NULL".to_string() },
            Ty::Decimal { scale } => {
                let inner = match scale {
                    Some(_) => {
                        let stripped = f.ty.strip_nullable().0;
                        match &stripped {
                            Ty::Decimal { scale: Some(s) } => format!("decimal(20,{})", s),
                            _ => "decimal(20,6)".to_string(),
                        }
                    }
                    None => "decimal(20,6)".to_string(),
                };
                if f.ty.is_nullable() { format!("{} NULL", inner) } else { format!("{} NOT NULL", inner) }
            }
            _ => {
                if f.ty.is_nullable() { "longtext NULL".to_string() } else { "longtext NOT NULL".to_string() }
            }
        };
        if f.primary && pk.is_none() {
            pk = Some(f.name.clone());
        }
        cols.push(format!("`{}` {}", f.name, col_type));
    }
    let mut sql = cols.join(", ");
    if let Some(pk_name) = pk {
        sql.push_str(&format!(", PRIMARY KEY (`{}`)", pk_name));
    }
    sql
}

pub fn endpoint_fn_names(e: &WEndpoint, idx: usize) -> (String, String) {
    let handler = format!("__wpx_ep_{}_{}", e.method.to_lowercase(), idx);
    let perm = format!("__wpx_ep_perm_{}", idx);
    (handler, perm)
}

pub struct Ctx<'g> {
    pub gen: &'g Gen,
    pub pkg: String,
    pub ns: String,
    pub temps: usize,
    pub scopes: Vec<std::collections::HashMap<String, Ty>>,
    pub file_path: String,
    pub endpoint_paginate: bool,
    pub in_txn: u32,
    pub in_endpoint: bool,
    pub result_context: bool,
    pub cur_return: Ty,
    pub cur_self: Option<String>,
}

impl<'g> Ctx<'g> {
    pub fn new(gen: &'g Gen, pkg: String) -> Self {
        let ns = gen.ns_of_package(&pkg);
        Ctx {
            gen,
            pkg,
            ns,
            temps: 0,
            scopes: vec![std::collections::HashMap::new()],
            file_path: String::new(),
            endpoint_paginate: false,
            in_txn: 0,
            in_endpoint: false,
            result_context: false,
            cur_return: Ty::Void,
            cur_self: None,
        }
    }
    pub fn fresh(&mut self, prefix: &str) -> String {
        let n = self.temps;
        self.temps += 1;
        format!("$__wpx_{}{}", prefix, n)
    }
    pub fn push_scope(&mut self) {
        self.scopes.push(std::collections::HashMap::new());
    }
    pub fn pop_scope(&mut self) {
        self.scopes.pop();
    }
    pub fn declare(&mut self, name: &str, ty: Ty) {
        if let Some(s) = self.scopes.last_mut() {
            s.insert(name.to_string(), ty);
        }
    }
    pub fn lookup_ty(&self, name: &str) -> Option<Ty> {
        for s in self.scopes.iter().rev() {
            if let Some(t) = s.get(name) {
                return Some(t.clone());
            }
        }
        self.gen.binding_tys.get(name).cloned()
    }
    pub fn is_local(&self, name: &str) -> bool {
        self.scopes.iter().rev().any(|s| s.contains_key(name))
    }
    pub fn capture_names(&self) -> Vec<String> {
        let mut set = std::collections::BTreeSet::new();
        for s in &self.scopes {
            for k in s.keys() {
                set.insert(k.clone());
            }
        }
        set.into_iter().collect()
    }
}

impl Gen {
    fn params_sig(&self, params: &[WParam], ctx: &Ctx) -> String {
        params
            .iter()
            .map(|p| {
                let mut s = format!("{} ${}", self.php_type(&p.ty), p.name);
                if let Some(d) = &p.default {
                    s.push_str(&format!(" = {}", lit_php(d)));
                }
                let _ = ctx;
                s
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn gen_function(&self, f: &WFn, ctx: &mut Ctx) -> String {
        ctx.scopes = vec![std::collections::HashMap::new()];
        ctx.temps = 0;
        for p in &f.params {
            ctx.declare(&p.name, p.ty.clone());
        }
        let saved_ret = std::mem::replace(&mut ctx.cur_return, f.ret.clone());
        let saved_rc = ctx.result_context;
        ctx.result_context = matches!(f.ret, Ty::Result(_));
        let saved_txn = ctx.in_txn;
        ctx.in_txn = 0;
        let body_lines = self.gen_stmts(&f.body, ctx, "    ");
        ctx.cur_return = saved_ret;
        ctx.result_context = saved_rc;
        ctx.in_txn = saved_txn;
        let mut out = format!(
            "function {}({}): {} {{\n",
            php_ident(&f.name),
            self.params_sig(&f.params, ctx),
            self.php_type(&f.ret)
        );
        for l in body_lines {
            out.push_str(&l);
            out.push('\n');
        }
        out.push('}');
        out
    }

    fn gen_class(&self, c: &WClass, ctx: &mut Ctx) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        out.push(format!("final class {}", php_ident(&c.name)));
        out.push("{".to_string());
        for f in &c.fields {
            let ro = if f.is_const { "readonly " } else { "" };
            out.push(format!("    public {}{}{} ${};", ro, self.php_type(&f.ty), if f.is_const { "" } else { "" }, f.name));
        }
        let mut ctor_params: Vec<String> = Vec::new();
        let mut ctor_pre: Vec<String> = Vec::new();
        let mut ctor_assign: Vec<String> = Vec::new();
        for f in &c.fields {
            let nullable_prefix = if f.ty.is_nullable() { "" } else { "" };
            let _ = nullable_prefix;
            match &f.default {
                None => {
                    ctor_params.push(format!("{} ${}", self.php_type(&f.ty), f.name));
                    ctor_assign.push(format!("        $this->{} = ${};", f.name, f.name));
                }
                Some(def) => {
                    if matches!(def.kind, WExprKind::Lit(_)) {
                        ctor_params.push(format!("{} ${} = {}", self.php_type(&f.ty), f.name, lit_php(match &def.kind { WExprKind::Lit(v) => v, _ => unreachable!() })));
                        ctor_assign.push(format!("        $this->{} = ${};", f.name, f.name));
                    } else {
                        let base_ty = self.php_type(&f.ty.strip_nullable().0);
                        let param_ty = if f.ty.is_nullable() { self.php_type(&f.ty) } else { format!("{}|null", base_ty) };
                        ctor_params.push(format!("{} ${} = null", param_ty, f.name));
                        ctx.scopes = vec![std::collections::HashMap::new()];
                        ctx.declare(&f.name.clone(), f.ty.clone());
                        let (pre, code) = self.gen_expr_with_pre(def, ctx, "        ");
                        ctor_pre.extend(pre);
                        ctor_assign.push(format!("        $this->{} = ${} ?? ({});", f.name, f.name, code));
                    }
                }
            }
        }
        out.push(format!("    public function __construct({})", ctor_params.join(", ")));
        out.push("    {".to_string());
        out.extend(ctor_pre);
        out.extend(ctor_assign);
        out.push("    }".to_string());
        let saved_self = ctx.cur_self.take();
        ctx.cur_self = Some(c.name.clone());
        for m in &c.methods {
            let mut sig = format!("    public function {}({}): {}", php_ident(&m.name), self.params_sig(&m.params, ctx), self.php_type(&m.ret));
            ctx.scopes = vec![std::collections::HashMap::new()];
            ctx.temps = 0;
            for p in &m.params {
                ctx.declare(&p.name, p.ty.clone());
            }
            let saved_ret = std::mem::replace(&mut ctx.cur_return, m.ret.clone());
            let saved_rc = ctx.result_context;
            ctx.result_context = matches!(m.ret, Ty::Result(_));
            let body_lines = self.gen_stmts(&m.body, ctx, "        ");
            ctx.cur_return = saved_ret;
            ctx.result_context = saved_rc;
            sig.push_str("\n    {\n");
            out.push(sig);
            out.extend(body_lines);
            out.push("    }".to_string());
        }
        ctx.cur_self = saved_self;
        out.push("}".to_string());
        out
    }

    fn ph_placeholder(ty: &Ty) -> &'static str {
        match ty.strip_nullable().0 {
            Ty::Int | Ty::Bool => "%d",
            _ => "%s",
        }
    }

    fn zero_lit(ty: &Ty) -> String {
        match ty.strip_nullable().0 {
            Ty::Int => "0".to_string(),
            Ty::Bool => "false".to_string(),
            Ty::List(_) | Ty::Map(..) | Ty::Record(_) => "[]".to_string(),
            _ => "''".to_string(),
        }
    }

    fn cast_code(&self, ty: &Ty, expr_code: &str) -> String {
        let (inner, nullable) = ty.strip_nullable();
        let cast = match &inner {
            Ty::Int => format!("(int)({})", expr_code),
            Ty::Bool => format!("(bool)({})", expr_code),
            Ty::Str | Ty::Email | Ty::DateTime | Ty::Decimal { .. } => format!("(string)({})", expr_code),
            _ => expr_code.to_string(),
        };
        if nullable {
            format!("({} ?? null)", cast)
        } else {
            cast
        }
    }

    fn gen_model(&self, m: &WModel, ctx: &mut Ctx) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let is_post_meta = matches!(m.storage, StorageKind::PostMeta);
        let pk_name: Option<String> = m.fields.iter().find(|f| f.primary).map(|f| f.name.clone());
        out.push(format!("final class {}", php_ident(&m.name)));
        out.push("{".to_string());
        if is_post_meta && !m.fields.iter().any(|f| f.name == "id") {
            out.push("    public int $id;".to_string());
        }
        for f in &m.fields {
            out.push(format!("    public {} ${};", self.php_type(&f.ty), f.name));
        }
        let mut ctor_params: Vec<String> = Vec::new();
        if is_post_meta && !m.fields.iter().any(|f| f.name == "id") {
            ctor_params.push("int $id = 0".to_string());
        }
        for f in &m.fields {
            let dflt = match &f.default {
                Some(d) => format!(" = {}", lit_php(d)),
                None => {
                    if f.ty.is_nullable() {
                        " = null".to_string()
                    } else if f.fields_default_zero() {
                        format!(" = {}", Self::zero_lit(&f.ty))
                    } else {
                        String::new()
                    }
                }
            };
            ctor_params.push(format!("{} ${}{}", self.php_type(&f.ty), f.name, dflt));
        }
        out.push(format!("    public function __construct({})", ctor_params.join(", ")));
        out.push("    {".to_string());
        if is_post_meta && !m.fields.iter().any(|f| f.name == "id") {
            out.push("        $this->id = $id;".to_string());
        }
        for f in &m.fields {
            out.push(format!("        $this->{} = ${};", f.name, f.name));
        }
        out.push("    }".to_string());

        out.push("    public function toArray(): array".to_string());
        out.push("    {".to_string());
        let mut arr_parts: Vec<String> = Vec::new();
        if is_post_meta {
            arr_parts.push("'id' => $this->id".to_string());
        }
        for f in &m.fields {
            arr_parts.push(format!("'{}' => $this->{}", escape_sq(&f.name), f.name));
        }
        out.push(format!("        return [{}];", arr_parts.join(", ")));
        out.push("    }".to_string());

        out.push("    public static function fromRow(array $row): static".to_string());
        out.push("    {".to_string());
        out.push("        $o = (new \\ReflectionClass(static::class))->newInstanceWithoutConstructor();".to_string());
        if is_post_meta {
            out.push("        $o->id = (int) ($row['id'] ?? 0);".to_string());
        }
        for f in &m.fields {
            let cast = self.cast_code(&f.ty, &format!("($row['{}'] ?? null)", escape_sq(&f.name)));
            out.push(format!("        $o->{} = {};", f.name, cast));
        }
        out.push("        return $o;".to_string());
        out.push("    }".to_string());

        let has_validate = m.fields.iter().any(|f| f.validate.is_some());
        if has_validate {
            out.extend(self.gen_validate_values(m));
        }

        if is_post_meta {
            out.extend(self.gen_post_meta_ops(m, ctx, has_validate));
        } else {
            out.extend(self.gen_table_ops(m, ctx, pk_name.as_deref(), has_validate));
        }

        let saved_self = ctx.cur_self.take();
        ctx.cur_self = Some(m.name.clone());
        for meth in &m.methods {
            let mut sig = format!("    public function {}({}): {}", php_ident(&meth.name), self.params_sig(&meth.params, ctx), self.php_type(&meth.ret));
            ctx.scopes = vec![std::collections::HashMap::new()];
            ctx.temps = 0;
            for p in &meth.params {
                ctx.declare(&p.name, p.ty.clone());
            }
            let saved_ret = std::mem::replace(&mut ctx.cur_return, meth.ret.clone());
            let saved_rc = ctx.result_context;
            ctx.result_context = matches!(meth.ret, Ty::Result(_));
            let body_lines = self.gen_stmts(&meth.body, ctx, "        ");
            ctx.cur_return = saved_ret;
            ctx.result_context = saved_rc;
            sig.push_str("\n    {\n");
            out.push(sig);
            out.extend(body_lines);
            out.push("    }".to_string());
        }
        ctx.cur_self = saved_self;
        out.push("}".to_string());
        out
    }

    fn gen_validate_values(&self, m: &WModel) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        out.push("    private static function validateValues(array $v): ?string".to_string());
        out.push("    {".to_string());
        for f in &m.fields {
            let Some(c) = &f.validate else { continue };
            out.push(format!("        $__wpx_s = (string) ($v['{}'] ?? '');", escape_sq(&f.name)));
            for atom in &c.atoms {
                match atom.name.as_str() {
                    "required" => out.push(format!("        if ($__wpx_s === '') {{ return '{}'; }}", escape_sq(&f.name))),
                    "email" => out.push(format!("        if (\\filter_var($__wpx_s, \\FILTER_VALIDATE_EMAIL) === false) {{ return '{}'; }}", escape_sq(&f.name))),
                    "string" | "length" => {
                        let (minv, maxv) = constraint_bounds(atom);
                        if let (Some(min), Some(max)) = (minv, maxv) {
                            out.push(format!("        $__wpx_len = \\mb_strlen($__wpx_s); if ($__wpx_len < {} || $__wpx_len > {}) {{ return '{}'; }}", min, max, escape_sq(&f.name)));
                        }
                    }
                    _ => {}
                }
            }
        }
        out.push("        return null;".to_string());
        out.push("    }".to_string());
        out
    }

    fn gen_table_ops(&self, m: &WModel, _ctx: &mut Ctx, pk: Option<&str>, has_validate: bool) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let table = m.table.clone().unwrap_or_default();
        let pk_name = pk.unwrap_or("id").to_string();
        let root = self.root_ns.clone();
        let cols_list = {
            let cols: Vec<String> = m.fields.iter().map(|f| format!("`{}`", f.name)).collect();
            cols.join(", ")
        };
        let field_assign_lines = |recv: &str| -> Vec<String> {
            m.fields.iter().map(|f| format!("            {}->{} = $fresh->{};", recv, f.name, f.name)).collect()
        };
        let _ = &field_assign_lines;

        out.push("    public static function find(int $id): ?static".to_string());
        out.push("    {".to_string());
        out.push("        global $wpdb;".to_string());
        out.push(format!("        $row = $wpdb->get_row($wpdb->prepare(\"SELECT {} FROM {{$wpdb->prefix}}{} WHERE `{}` = %d\", $id), ARRAY_A);", cols_list, escape_sq(&table), pk_name));
        out.push("        return $row === null ? null : static::fromRow($row);".to_string());
        out.push("    }".to_string());

        out.push(format!("    public static function findOrFail(int $id): \\{}\\WPX\\Result", root));
        out.push("    {".to_string());
        out.push(format!("        $row = static::find($id);\n        return $row === null ? \\{}\\WPX\\Result::failure('not_found', '{} not found.') : \\{}\\WPX\\Result::success($row);", root, m.name, root));
        out.push("    }".to_string());

        out.push(format!("    public static function lock(int $id): \\{}\\WPX\\Result", root));
        out.push("    {".to_string());
        out.push("        global $wpdb;".to_string());
        out.push(format!("        $row = $wpdb->get_row($wpdb->prepare(\"SELECT {} FROM {{$wpdb->prefix}}{} WHERE `{}` = %d FOR UPDATE\", $id), ARRAY_A);", cols_list, escape_sq(&table), pk_name));
        out.push(format!("        return $row === null ? \\{}\\WPX\\Result::failure('not_found', '{} not found.') : \\{}\\WPX\\Result::success(static::fromRow($row));", root, m.name, root));
        out.push("    }".to_string());

        out.push(format!("    public static function refreshById(int $id): \\{}\\WPX\\Result", root));
        out.push("    {".to_string());
        out.push("        global $wpdb;".to_string());
        out.push(format!("        $row = $wpdb->get_row($wpdb->prepare(\"SELECT {} FROM {{$wpdb->prefix}}{} WHERE `{}` = %d\", $id), ARRAY_A);", cols_list, escape_sq(&table), pk_name));
        out.push(format!("        return $row === null ? \\{}\\WPX\\Result::failure('not_found', '{} not found.') : \\{}\\WPX\\Result::success();", root, m.name, root));
        out.push("    }".to_string());

        out.push(format!("    public function refresh(): \\{}\\WPX\\Result", root));
        out.push("    {".to_string());
        out.push("        global $wpdb;".to_string());
        out.push(format!("        $row = $wpdb->get_row($wpdb->prepare(\"SELECT {} FROM {{$wpdb->prefix}}{} WHERE `{}` = %d\", $this->{}), ARRAY_A);", cols_list, escape_sq(&table), pk_name, pk_name));
        out.push(format!("        if ($row === null) {{ return \\{}\\WPX\\Result::failure('not_found', '{} not found.'); }}", root, m.name));
        out.push("        $fresh = static::fromRow($row);".to_string());
        for f in &m.fields {
            out.push(format!("        $this->{} = $fresh->{};", f.name, f.name));
        }
        out.push(format!("        return \\{}\\WPX\\Result::success();", root));
        out.push("    }".to_string());

        out.push(format!("    public function save(): \\{}\\WPX\\Result", root));
        out.push("    {".to_string());
        out.push("        global $wpdb;".to_string());
        if has_validate {
            out.push(format!("        $__wpx_bad = static::validateValues($this->toArray());\n        if ($__wpx_bad !== null) {{ return \\{}\\WPX\\Result::failure('validation_failed', $__wpx_bad . ' is invalid.'); }}", root));
        }
        let set_parts: Vec<String> = m.fields.iter().filter(|f| !f.primary).map(|f| format!("`{}` = {}", f.name, Self::ph_placeholder(&f.ty))).collect();
        let set_vals: Vec<String> = m.fields.iter().filter(|f| !f.primary).map(|f| format!("$this->{}", f.name)).collect();
        if set_parts.is_empty() {
            out.push(format!("        return \\{}\\WPX\\Result::success();", root));
        } else {
            out.push(format!("        $__wpx_ok = $wpdb->query($wpdb->prepare(\"UPDATE {{$wpdb->prefix}}{} SET {} WHERE `{}` = %d\", {}, $this->{}));", escape_sq(&table), set_parts.join(", "), pk_name, set_vals.join(", "), pk_name));
            out.push(format!("        return $__wpx_ok === false ? \\{}\\WPX\\Result::failure('db_error', 'Database write failed.') : \\{}\\WPX\\Result::success();", root, root));
        }
        out.push("    }".to_string());

        out.push(format!("    public static function create(array $__wpx_r): \\{}\\WPX\\Result", root));
        out.push("    {".to_string());
        out.push("        global $wpdb;".to_string());
        out.push("        $__wpx_v = [];".to_string());
        for f in &m.fields {
            if f.primary {
                continue;
            }
            out.push(format!("        if (\\array_key_exists('{}', $__wpx_r)) {{ $__wpx_v['{}'] = $__wpx_r['{}']; }}", escape_sq(&f.name), escape_sq(&f.name), escape_sq(&f.name)));
            if let Some(d) = &f.default {
                out.push(format!("        elseif (true) {{ $__wpx_v['{}'] = {}; }}", escape_sq(&f.name), lit_php(d)));
            } else if matches!(f.auto, Some(AutoKind::Now)) {
                out.push(format!("        elseif (true) {{ $__wpx_v['{}'] = \\gmdate('Y-m-d H:i:s'); }}", escape_sq(&f.name)));
            } else if matches!(f.auto, Some(AutoKind::Uuid)) {
                out.push(format!("        elseif (true) {{ $__wpx_v['{}'] = \\{}\\WPX\\Util::uuid(); }}", escape_sq(&f.name), root));
            } else if f.ty.is_nullable() {
                out.push(format!("        elseif (true) {{ $__wpx_v['{}'] = null; }}", escape_sq(&f.name)));
            }
        }
        if has_validate {
            out.push(format!("        $__wpx_bad = static::validateValues($__wpx_v);\n        if ($__wpx_bad !== null) {{ return \\{}\\WPX\\Result::failure('validation_failed', $__wpx_bad . ' is invalid.'); }}", root));
        }
        let ins_fields: Vec<&WModelField> = m.fields.iter().filter(|f| !f.primary).collect();
        let ins_cols: Vec<String> = ins_fields.iter().map(|f| format!("`{}`", f.name)).collect();
        let ins_ph: Vec<String> = ins_fields.iter().map(|f| Self::ph_placeholder(&f.ty).to_string()).collect();
        let ins_vals: Vec<String> = ins_fields.iter().map(|f| format!("$__wpx_v['{}']", escape_sq(&f.name))).collect();
        if ins_vals.is_empty() {
            out.push(format!("        $__wpx_ok = $wpdb->query($wpdb->prepare(\"INSERT INTO {{$wpdb->prefix}}{} () VALUES ()\"));", escape_sq(&table)));
        } else {
            out.push(format!("        $__wpx_ok = $wpdb->query($wpdb->prepare(\"INSERT INTO {{$wpdb->prefix}}{} ({}) VALUES ({})\", {}));", escape_sq(&table), ins_cols.join(", "), ins_ph.join(", "), ins_vals.join(", ")));
        }
        out.push(format!("        if ($__wpx_ok === false) {{ return \\{}\\WPX\\Result::failure('db_error', 'Database write failed.'); }}", root));
        out.push(format!("        $__wpx_v['{}'] = (int) $wpdb->insert_id;", pk_name));
        out.push(format!("        return \\{}\\WPX\\Result::success(static::fromRow($__wpx_v));", root));
        out.push("    }".to_string());

        out.push("    private static function buildWhere(\\{}\\WPX\\Query $q): array".to_string().replace("{}", &root));
        out.push("    {".to_string());
        out.push("        $conds = []; $params = [];".to_string());
        out.push("        foreach ($q->conditions as $c) { $conds[] = $c['sql']; foreach ($c['params'] as $p) { $params[] = $p; } }".to_string());
        out.push("        return [$conds ? ' WHERE ' . \\implode(' AND ', $conds) : '', $params];".to_string());
        out.push("    }".to_string());

        out.push("    public static function fetch(\\{}\\WPX\\Query $q): array".to_string().replace("{}", &root));
        out.push("    {".to_string());
        out.push("        global $wpdb;".to_string());
        out.push("        [$where, $params] = static::buildWhere($q);".to_string());
        out.push(format!("        $cols = $q->select !== null ? \\implode(', ', \\array_map(static fn($c) => '`' . $c . '`', $q->select)) : '{}';", cols_list));
        out.push(format!("        $sql = \"SELECT $cols FROM {{$wpdb->prefix}}{}\";", escape_sq(&table)));
        out.push("        $sql .= $where;".to_string());
        out.push("        $orderParts = [];".to_string());
        out.push("        foreach ($q->orders as $o) { $orderParts[] = '`' . $o['field'] . '` ' . $o['dir']; }".to_string());
        out.push(format!("        $orderParts[] = '`{}` ASC';", pk_name));
        out.push("        $sql .= ' ORDER BY ' . \\implode(', ', $orderParts);".to_string());
        out.push("        if ($q->limit !== null) { $sql .= ' LIMIT %d'; $params[] = $q->limit; if ($q->offset > 0) { $sql .= ' OFFSET %d'; $params[] = $q->offset; } }".to_string());
        out.push("        $rows = $wpdb->get_results($wpdb->prepare($sql, ...$params), ARRAY_A) ?: [];".to_string());
        out.push("        if ($q->select !== null) { return $rows; }".to_string());
        out.push("        return \\array_map(static fn($r) => static::fromRow($r), $rows);".to_string());
        out.push("    }".to_string());

        out.push("    public static function count(\\{}\\WPX\\Query $q): int".to_string().replace("{}", &root));
        out.push("    {".to_string());
        out.push("        global $wpdb;".to_string());
        out.push("        [$where, $params] = static::buildWhere($q);".to_string());
        out.push(format!("        $sql = \"SELECT COUNT(*) FROM {{$wpdb->prefix}}{}\" . $where;", escape_sq(&table)));
        out.push("        return (int) $wpdb->get_var($wpdb->prepare($sql, ...$params));".to_string());
        out.push("    }".to_string());
        out
    }

    fn gen_post_meta_ops(&self, m: &WModel, _ctx: &mut Ctx, has_validate: bool) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let slug = m.post_type.clone().unwrap_or_default();
        let root = self.root_ns.clone();
        let fields = &m.fields;

        out.push("    public static function find(int $id): ?static".to_string());
        out.push("    {".to_string());
        out.push("        $post = \\get_post($id);".to_string());
        out.push(format!("        if ($post === null || $post->post_type !== '{}') {{ return null; }}", escape_sq(&slug)));
        out.push("        $meta = \\get_post_meta($id);".to_string());
        out.push("        $o = (new \\ReflectionClass(static::class))->newInstanceWithoutConstructor();".to_string());
        out.push("        $o->id = (int) $id;".to_string());
        for f in fields {
            let raw = format!("($meta['{}'][0] ?? null)", escape_sq(&f.name));
            let assign = if f.ty.is_nullable() {
                format!("$o->{} = {};", f.name, self.cast_code(&f.ty, &raw))
            } else {
                let dflt = match &f.default {
                    Some(d) => lit_php(d),
                    None => Self::zero_lit(&f.ty),
                };
                format!("$o->{} = $meta['{}'] ?? {};", f.name, escape_sq(&f.name), self.cast_code(&f.ty, &raw).replacen(&format!("($meta['{}'][0] ?? null)", escape_sq(&f.name)), &format!("($meta['{}'][0] ?? {})", escape_sq(&f.name), dflt), 1))
            };
            out.push(format!("        {}", assign));
        }
        out.push("        return $o;".to_string());
        out.push("    }".to_string());

        out.push(format!("    public static function findOrFail(int $id): \\{}\\WPX\\Result", root));
        out.push("    {".to_string());
        out.push(format!("        $row = static::find($id);\n        return $row === null ? \\{}\\WPX\\Result::failure('not_found', '{} not found.') : \\{}\\WPX\\Result::success($row);", root, m.name, root));
        out.push("    }".to_string());

        out.push(format!("    public static function refreshById(int $id): \\{}\\WPX\\Result", root));
        out.push("    {".to_string());
        out.push(format!("        return static::find($id) === null ? \\{}\\WPX\\Result::failure('not_found', '{} not found.') : \\{}\\WPX\\Result::success();", root, m.name, root));
        out.push("    }".to_string());

        out.push(format!("    public function refresh(): \\{}\\WPX\\Result", root));
        out.push("    {".to_string());
        out.push(format!("        $fresh = static::find($this->id);\n        if ($fresh === null) {{ return \\{}\\WPX\\Result::failure('not_found', '{} not found.'); }}", root, m.name));
        out.push("        $this->id = $fresh->id;".to_string());
        for f in fields {
            out.push(format!("        $this->{} = $fresh->{};", f.name, f.name));
        }
        out.push(format!("        return \\{}\\WPX\\Result::success();", root));
        out.push("    }".to_string());

        out.push(format!("    public function save(): \\{}\\WPX\\Result", root));
        out.push("    {".to_string());
        if has_validate {
            out.push(format!("        $__wpx_bad = static::validateValues($this->toArray());\n        if ($__wpx_bad !== null) {{ return \\{}\\WPX\\Result::failure('validation_failed', $__wpx_bad . ' is invalid.'); }}", root));
        }
        for f in fields {
            if matches!(f.ty.strip_nullable().0, Ty::Bool) {
                out.push(format!("        \\update_post_meta($this->id, '{}', (int) $this->{});", escape_sq(&f.name), f.name));
            } else {
                out.push(format!("        \\update_post_meta($this->id, '{}', (string) $this->{});", escape_sq(&f.name), f.name));
            }
        }
        out.push(format!("        return \\{}\\WPX\\Result::success();", root));
        out.push("    }".to_string());

        out.push(format!("    public static function create(array $__wpx_r): \\{}\\WPX\\Result", root));
        out.push("    {".to_string());
        out.push("        $__wpx_v = [];".to_string());
        for f in fields {
            out.push(format!("        if (\\array_key_exists('{}', $__wpx_r)) {{ $__wpx_v['{}'] = $__wpx_r['{}']; }}", escape_sq(&f.name), escape_sq(&f.name), escape_sq(&f.name)));
            if let Some(d) = &f.default {
                out.push(format!("        elseif (true) {{ $__wpx_v['{}'] = {}; }}", escape_sq(&f.name), lit_php(d)));
            } else if matches!(f.auto, Some(AutoKind::Now)) {
                out.push(format!("        elseif (true) {{ $__wpx_v['{}'] = \\gmdate('Y-m-d H:i:s'); }}", escape_sq(&f.name)));
            } else if matches!(f.auto, Some(AutoKind::Uuid)) {
                out.push(format!("        elseif (true) {{ $__wpx_v['{}'] = \\{}\\WPX\\Util::uuid(); }}", escape_sq(&f.name), root));
            } else if f.ty.is_nullable() {
                out.push(format!("        elseif (true) {{ $__wpx_v['{}'] = null; }}", escape_sq(&f.name)));
            }
        }
        if has_validate {
            out.push(format!("        $__wpx_bad = static::validateValues($__wpx_v);\n        if ($__wpx_bad !== null) {{ return \\{}\\WPX\\Result::failure('validation_failed', $__wpx_bad . ' is invalid.'); }}", root));
        }
        out.push(format!("        $__wpx_post_id = \\wp_insert_post(['post_type' => '{}']);", escape_sq(&slug)));
        out.push(format!("        if (!$__wpx_post_id || \\is_wp_error($__wpx_post_id)) {{ return \\{}\\WPX\\Result::failure('db_error', 'Database write failed.'); }}", root));
        for f in fields {
            if matches!(f.ty.strip_nullable().0, Ty::Bool) {
                out.push(format!("        \\update_post_meta((int) $__wpx_post_id, '{}', (int) $__wpx_v['{}']);", escape_sq(&f.name), escape_sq(&f.name)));
            } else {
                out.push(format!("        \\update_post_meta((int) $__wpx_post_id, '{}', (string) $__wpx_v['{}']);", escape_sq(&f.name), escape_sq(&f.name)));
            }
        }
        out.push("        $o = (new \\ReflectionClass(static::class))->newInstanceWithoutConstructor();".to_string());
        out.push("        $o->id = (int) $__wpx_post_id;".to_string());
        for f in fields {
            out.push(format!("        $o->{} = $__wpx_v['{}'];", f.name, escape_sq(&f.name)));
        }
        out.push(format!("        return \\{}\\WPX\\Result::success($o);", root));
        out.push("    }".to_string());
        out
    }
}

trait FieldDefaultZero {
    fn fields_default_zero(&self) -> bool;
}

impl FieldDefaultZero for WModelField {
    fn fields_default_zero(&self) -> bool {
        true
    }
}

fn constraint_bounds(atom: &wpx_ast::ConstraintAtom) -> (Option<i64>, Option<i64>) {
    let val = |i: usize| -> Option<i64> {
        match atom.args.get(i) {
            Some(Expr::Lit { value: Literal::Int(v), .. }) => Some(*v),
            _ => None,
        }
    };
    (val(0), val(1))
}

impl Gen {
    fn gen_endpoint_fns(&self, e: &WEndpoint, idx: usize, ctx: &mut Ctx) -> Vec<String> {
        let (handler, perm) = endpoint_fn_names(e, idx);
        let mut out: Vec<String> = Vec::new();
        match &e.permission {
            Some(WPermission::Public) => {
                out.push(format!("function {}(): bool\n{{\n    return true;\n}}", php_ident(&perm)));
            }
            Some(WPermission::Capability(cap)) => {
                out.push(format!("function {}(): bool\n{{\n    return \\current_user_can('{}');\n}}", php_ident(&perm), escape_sq(cap)));
            }
            None => {
                out.push(format!("function {}(): bool\n{{\n    return true;\n}}", php_ident(&perm)));
            }
        }
        ctx.scopes = vec![std::collections::HashMap::new()];
        ctx.temps = 0;
        let saved_endpoint = ctx.in_endpoint;
        let saved_paginate = ctx.endpoint_paginate;
        let saved_rc = ctx.result_context;
        let saved_ret = std::mem::replace(&mut ctx.cur_return, Ty::Unknown);
        ctx.in_endpoint = true;
        ctx.endpoint_paginate = e.paginate.is_some();
        ctx.result_context = true;
        let mut lines: Vec<String> = Vec::new();
        lines.push(format!("function {}(\\WP_REST_Request $__wpx_request): mixed", php_ident(&handler)));
        lines.push("{".to_string());
        lines.push("    $__wpx_url = $__wpx_request->get_url_params();".to_string());
        for pp in &e.path_params {
            let var = format!("${}", pp);
            ctx.declare(pp, Ty::Str);
            lines.push(format!("    {} = (string) ($__wpx_url['{}'] ?? '');", var, escape_sq(pp)));
        }
        if let Some(csrf) = &e.csrf {
            let (nonce_key, action) = match csrf.kind.as_str() {
                "form" => ("_wpnonce", csrf.action.clone().unwrap_or_else(|| "wpx_csrf".to_string())),
                "ajax" => ("security", csrf.action.clone().unwrap_or_else(|| "wpx_csrf".to_string())),
                "custom" => ("nonce", csrf.action.clone().unwrap_or_else(|| "wpx_csrf".to_string())),
                _ => ("", String::new()),
            };
            if !nonce_key.is_empty() {
                lines.push("    // wpx: csrf check (side-effect-free verify)".to_string());
                lines.push(format!("    $__wpx_nonce = $__wpx_request->get_param('{}');", nonce_key));
                lines.push(format!("    if (!\\is_string($__wpx_nonce) || !\\wp_verify_nonce($__wpx_nonce, '{}')) {{ return new \\WP_Error('csrf_failed', 'CSRF check failed.', ['status' => 403]); }}", escape_sq(&action)));
            } else {
                lines.push("    // wpx: csrf core (comment only)".to_string());
            }
        }
        for p in &e.params {
            ctx.declare(&p.name, p.ty.clone());
            lines.extend(self.gen_param_binding(p, ctx));
        }
        if let Some((def, max)) = e.paginate {
            ctx.declare("page", Ty::Int);
            ctx.declare("per_page", Ty::Int);
            lines.push("    $__wpx_page_raw = $__wpx_request->get_param('page');".to_string());
            lines.push(format!("    if ($__wpx_page_raw === null) {{ $page = 1; }} elseif (\\filter_var($__wpx_page_raw, \\FILTER_VALIDATE_INT) === false) {{ return new \\WP_Error('invalid_param', 'Invalid parameter.', ['status' => 400]); }} else {{ $page = \\max(1, (int) $__wpx_page_raw); }}"));
            lines.push("    $__wpx_pp_raw = $__wpx_request->get_param('per_page');".to_string());
            lines.push(format!("    if ($__wpx_pp_raw === null) {{ $per_page = {}; }} elseif (\\filter_var($__wpx_pp_raw, \\FILTER_VALIDATE_INT) === false) {{ return new \\WP_Error('invalid_param', 'Invalid parameter.', ['status' => 400]); }} else {{ $per_page = \\min({}, \\max(1, (int) $__wpx_pp_raw)); }}", def, max));
        }
        let mut raw_fields: Vec<String> = Vec::new();
        for s in &e.sanitize {
            if !raw_fields.contains(&s.field) {
                raw_fields.push(s.field.clone());
            }
        }
        for v in &e.validate {
            if !raw_fields.contains(&v.field) {
                raw_fields.push(v.field.clone());
            }
        }
        if !raw_fields.is_empty() || !e.sanitize.is_empty() || !e.validate.is_empty() {
            lines.push("    $__wpx_raw = [];".to_string());
            for fname in &raw_fields {
                lines.push(format!("    $__wpx_raw['{}'] = \\is_scalar($__wpx_request->get_param('{}')) ? (string) $__wpx_request->get_param('{}') : '';", escape_sq(fname), escape_sq(fname), escape_sq(fname)));
            }
            for s in &e.sanitize {
                for stage in &s.stages {
                    let call = sanitize_stage_code(stage, &format!("$__wpx_raw['{}']", escape_sq(&s.field)));
                    lines.push(format!("    $__wpx_raw['{}'] = {};", escape_sq(&s.field), call));
                }
            }
            if !e.validate.is_empty() {
                lines.push("    $__wpx_errors = [];".to_string());
                for v in &e.validate {
                    for atom in &v.constraint.atoms {
                        match atom.name.as_str() {
                            "required" => lines.push(format!("    if ($__wpx_raw['{}'] === '') {{ $__wpx_errors['{}'][] = '{} is required.'; }}", escape_sq(&v.field), escape_sq(&v.field), v.field)),
                            "email" => lines.push(format!("    if (\\filter_var($__wpx_raw['{}'], \\FILTER_VALIDATE_EMAIL) === false) {{ $__wpx_errors['{}'][] = '{} must be a valid email address.'; }}", escape_sq(&v.field), escape_sq(&v.field), v.field)),
                            "string" | "length" => {
                                let (minv, maxv) = constraint_bounds(atom);
                                match (minv, maxv) {
                                    (Some(min), Some(max)) => lines.push(format!("    $__wpx_len = \\mb_strlen($__wpx_raw['{}']); if ($__wpx_len < {} || $__wpx_len > {}) {{ $__wpx_errors['{}'][] = '{} must be between {} and {} characters.'; }}", escape_sq(&v.field), min, max, escape_sq(&v.field), v.field, min, max)),
                                    _ => {}
                                }
                            }
                            _ => {}
                        }
                    }
                }
                lines.push("    if ($__wpx_errors) { return new \\WP_Error('validation_failed', 'Validation failed.', ['status' => 400, 'fields' => $__wpx_errors]); }".to_string());
                let validated_parts: Vec<String> = e.validate.iter().map(|v| format!("'{}' => $__wpx_raw['{}']", escape_sq(&v.field), escape_sq(&v.field))).collect();
                lines.push(format!("    $__wpx_validated = [{}];", validated_parts.join(", ")));
            }
        }
        lines.extend(self.gen_stmts(&e.body, ctx, "    "));
        lines.push("    return null;".to_string());
        lines.push("}".to_string());
        ctx.in_endpoint = saved_endpoint;
        ctx.endpoint_paginate = saved_paginate;
        ctx.result_context = saved_rc;
        ctx.cur_return = saved_ret;
        out.push(lines.join("\n"));
        out
    }

    fn gen_param_binding(&self, p: &WParam, ctx: &mut Ctx) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        let raw = ctx.fresh("raw");
        let var = format!("${}", p.name);
        let (inner, nullable) = p.ty.strip_nullable();
        let kind = match &inner {
            Ty::Int => "int",
            Ty::Decimal { .. } => "decimal",
            Ty::DateTime => "datetime",
            Ty::Email => "email",
            _ => "string",
        };
        let conv = gen_convert_code(kind, &raw, &self.root_ns);
        lines.push(format!("    {} = $__wpx_request->get_param('{}');", raw, escape_sq(&p.name)));
        if nullable {
            lines.push(format!("    {} = {} === null ? null : {};", var, raw, conv));
        } else if let Some(def) = &p.default {
            lines.push(format!("    {} = {} === null ? {} : {};", var, raw, lit_php(def), conv));
            lines.push(format!("    if ({} === null) {{ return new \\WP_Error('invalid_param', 'Invalid parameter.', ['status' => 400]); }}", var));
        } else {
            lines.push(format!("    {} = {} === null ? null : {};", var, raw, conv));
            lines.push(format!("    if ({} === null) {{ return new \\WP_Error('invalid_param', 'Invalid parameter.', ['status' => 400]); }}", var));
        }
        lines
    }

    fn gen_hook_wrapper(&self, h: &WHook, ctx: &mut Ctx) -> String {
        ctx.scopes = vec![std::collections::HashMap::new()];
        ctx.temps = 0;
        let mut lines: Vec<String> = Vec::new();
        lines.push(format!("function {}(...$__wpha_args): void", php_ident(&format!("__wpx_hook_{}", h.name))));
        lines.push("{".to_string());
        lines.push("    try {".to_string());
        for (i, (name, ty)) in h.params.iter().enumerate() {
            ctx.declare(name, ty.clone());
            lines.push(format!("        ${} = $__wpha_args[{}] ?? null;", name, i));
            lines.extend(self.gen_type_assert(&format!("${}", name), ty, "        "));
        }
        let saved = std::mem::replace(&mut ctx.cur_return, Ty::Void);
        let saved_rc = ctx.result_context;
        ctx.result_context = false;
        let saved_self = ctx.cur_self.take();
        lines.extend(self.gen_stmts(&h.body, ctx, "        "));
        ctx.cur_return = saved;
        ctx.result_context = saved_rc;
        ctx.cur_self = saved_self;
        lines.push("    } catch (\\Error $__wpx_e) {".to_string());
        lines.push("        \\error_log('WPX hook failed: ' . $__wpx_e->getMessage());".to_string());
        lines.push("    }".to_string());
        lines.push("}".to_string());
        lines.join("\n")
    }

    fn gen_filter_wrapper(&self, f: &WFilter, ctx: &mut Ctx) -> String {
        ctx.scopes = vec![std::collections::HashMap::new()];
        ctx.temps = 0;
        let mut lines: Vec<String> = Vec::new();
        lines.push(format!("function {}(...$__wpha_args): mixed", php_ident(&format!("__wpx_filter_{}", f.name))));
        lines.push("{".to_string());
        lines.push("    try {".to_string());
        for (i, (name, ty)) in f.params.iter().enumerate() {
            ctx.declare(name, ty.clone());
            lines.push(format!("        ${} = $__wpha_args[{}] ?? null;", name, i));
            lines.extend(self.gen_type_assert(&format!("${}", name), ty, "        "));
        }
        let saved = std::mem::replace(&mut ctx.cur_return, f.ret.clone());
        let saved_rc = ctx.result_context;
        ctx.result_context = matches!(f.ret, Ty::Result(_));
        lines.extend(self.gen_stmts(&f.body, ctx, "        "));
        ctx.cur_return = saved;
        ctx.result_context = saved_rc;
        lines.push("    } catch (\\Error $__wpx_e) {".to_string());
        lines.push("        \\error_log('WPX filter failed: ' . $__wpx_e->getMessage());".to_string());
        lines.push("        return $__wpha_args[0] ?? null;".to_string());
        lines.push("    }".to_string());
        lines.push("}".to_string());
        lines.join("\n")
    }

    fn gen_type_assert(&self, var_code: &str, ty: &Ty, indent: &str) -> Vec<String> {
        let (inner, nullable) = ty.strip_nullable();
        let check = match &inner {
            Ty::Int => format!("\\is_int({})", var_code),
            Ty::Bool => format!("\\is_bool({})", var_code),
            Ty::Str | Ty::Email | Ty::DateTime | Ty::Decimal { .. } => format!("\\is_string({})", var_code),
            Ty::List(_) | Ty::Map(..) | Ty::Record(_) => format!("\\is_array({})", var_code),
            Ty::Instance(n) => format!("{} instanceof {}", var_code, self.class_ref(n)),
            Ty::Result(_) => format!("{} instanceof \\{}\\WPX\\Result", var_code, self.root_ns),
            Ty::Query { .. } => format!("{} instanceof \\{}\\WPX\\Query", var_code, self.root_ns),
            Ty::Null => format!("{} === null", var_code),
            _ => return Vec::new(),
        };
        let cond = if nullable {
            format!("{} !== null && !{}", var_code, check)
        } else {
            format!("!{}", check)
        };
        vec![format!(
            "{}if ({}) {{ throw new \\TypeError('WPX boundary type mismatch'); }}",
            indent, cond
        )]
    }

    fn gen_admin_callback(&self, a: &WAdminPage, ctx: &mut Ctx) -> String {
        ctx.scopes = vec![std::collections::HashMap::new()];
        ctx.temps = 0;
        let mut lines: Vec<String> = Vec::new();
        lines.push(format!("function {}(): void", php_ident(&format!("__wpx_admin_{}", slugify_fn(&a.slug)))));
        lines.push("{".to_string());
        lines.push(format!("    if (!\\current_user_can('{}')) {{ \\wp_die('Forbidden', 403); }}", escape_sq(&capability_of(&a.permission))));
        if let Some(t) = &a.content {
            let (pre, var) = self.gen_template_with_pre(t, ctx, "    ");
            lines.extend(pre);
            lines.push(format!("    echo {};", var));
        }
        lines.push("}".to_string());
        lines.join("\n")
    }

    fn gen_block_render(&self, b: &WBlock, ctx: &mut Ctx) -> String {
        ctx.scopes = vec![std::collections::HashMap::new()];
        ctx.temps = 0;
        let mut lines: Vec<String> = Vec::new();
        lines.push(format!("function {}($__wpx_attributes, $__wpx_content = '', $__wpx_block = null): string", php_ident(&format!("__wpx_block_{}", slugify_fn(&b.name)))));
        lines.push("{".to_string());
        lines.push("    if (!\\is_array($__wpx_attributes)) { $__wpx_attributes = []; }".to_string());
        if let Some(WPermission::Capability(cap)) = &b.permission {
            lines.push(format!("    if (!\\current_user_can('{}')) {{ return \"\"; }}", escape_sq(cap)));
        }
        for at in &b.attributes {
            let check = match at.ty.strip_nullable().0 {
                Ty::Int => format!("\\is_int($__wpx_attributes['{}'] ?? null)", escape_sq(&at.name)),
                Ty::Bool => format!("\\is_bool($__wpx_attributes['{}'] ?? null)", escape_sq(&at.name)),
                Ty::List(_) | Ty::Map(..) | Ty::Record(_) => format!("\\is_array($__wpx_attributes['{}'] ?? null)", escape_sq(&at.name)),
                _ => format!("\\is_string($__wpx_attributes['{}'] ?? null)", escape_sq(&at.name)),
            };
            match &at.default {
                Some(d) => lines.push(format!("    if (!{}) {{ $__wpx_attributes['{}'] = {}; }}", check, escape_sq(&at.name), lit_php(d))),
                None => lines.push(format!("    if (!{}) {{ return \"\"; }}", check)),
            }
        }
        if let Some(r) = &b.render {
            let record_ty = Ty::Record(b.attributes.iter().map(|a| (a.name.clone(), a.ty.clone())).collect());
            ctx.declare(&r.param.clone(), record_ty);
            lines.push(format!("    ${} = $__wpx_attributes;", r.param));
            let saved = std::mem::replace(&mut ctx.cur_return, Ty::Str);
            let saved_rc = ctx.result_context;
            ctx.result_context = false;
            lines.extend(self.gen_stmts(&r.body, ctx, "    "));
            ctx.cur_return = saved;
            ctx.result_context = saved_rc;
        }
        lines.push("    return \"\";".to_string());
        lines.push("}".to_string());
        lines.join("\n")
    }

    fn gen_stmts(&self, stmts: &[WStmt], ctx: &mut Ctx, indent: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for s in stmts {
            out.extend(self.gen_stmt(s, ctx, indent));
        }
        out
    }

    fn gen_stmt(&self, s: &WStmt, ctx: &mut Ctx, indent: &str) -> Vec<String> {
        match &s.kind {
            WStmtKind::Let { name, ty, value } => {
                let (pre, code) = self.gen_expr_with_pre(value, ctx, indent);
                let mut lines = pre;
                let code = self.maybe_scale(&code, &value.ty, ty);
                if name == "_" {
                    lines.push(format!("{}{};", indent, code));
                } else {
                    lines.push(format!("{}{} = {};", indent, self.var_ref(name, ctx), code));
                    ctx.declare(name, ty.clone());
                }
                lines
            }
            WStmtKind::Const { name, ty, value } => {
                let (pre, code) = self.gen_expr_with_pre(value, ctx, indent);
                let mut lines = pre;
                let code = self.maybe_scale(&code, &value.ty, ty);
                lines.push(format!("{}{} = {};", indent, self.var_ref(name, ctx), code));
                ctx.declare(name, ty.clone());
                lines
            }
            WStmtKind::Assign { place, value } => {
                let (mut lines, place_code, place_ty) = self.gen_place_code(place, ctx, indent);
                let (pre2, code2) = self.gen_expr_with_pre(value, ctx, indent);
                lines.extend(pre2);
                let code2 = match &place_ty {
                    Some(pt) => self.maybe_scale(&code2, &value.ty, pt),
                    None => code2,
                };
                lines.push(format!("{}{} = {};", indent, place_code, code2));
                lines
            }
            WStmtKind::Return(v) => {
                let mut lines: Vec<String> = Vec::new();
                let code_opt: Option<String> = match v {
                    Some(e) => {
                        let (pre, code) = self.gen_expr_with_pre(e, ctx, indent);
                        lines.extend(pre);
                        Some(code)
                    }
                    None => None,
                };
                if ctx.in_txn > 0 {
                    match code_opt {
                        Some(c) => lines.push(format!("{}return ['rollback-value', {}];", indent, c)),
                        None => lines.push(format!("{}return ['rollback-value', null];", indent)),
                    }
                    return lines;
                }
                if ctx.in_endpoint {
                    match v {
                        Some(e) => {
                            let code = code_opt.unwrap();
                            lines.extend(self.gen_boundary_lines(code, &e.ty, ctx, indent));
                        }
                        None => lines.push(format!("{}return null;", indent)),
                    }
                    return lines;
                }
                match code_opt {
                    Some(c) => {
                        let vty = v.as_ref().unwrap();
                        let c2 = self.maybe_scale(&c, &vty.ty, &ctx.cur_return.clone());
                        lines.push(format!("{}return {};", indent, c2));
                    }
                    None => lines.push(format!("{}return;", indent)),
                }
                lines
            }
            WStmtKind::If { cond, then, else_ifs, else_ } => {
                let (pre, code) = self.gen_expr_with_pre(cond, ctx, indent);
                let mut lines = pre;
                lines.push(format!("{}if ({}) {{", indent, code));
                ctx.push_scope();
                lines.extend(self.gen_stmts(then, ctx, &format!("{}    ", indent)));
                ctx.pop_scope();
                for (c, b) in else_ifs {
                    let (pre2, code2) = self.gen_expr_with_pre(c, ctx, indent);
                    lines.extend(pre2);
                    lines.push(format!("{}}} elseif ({}) {{", indent, code2));
                    ctx.push_scope();
                    lines.extend(self.gen_stmts(b, ctx, &format!("{}    ", indent)));
                    ctx.pop_scope();
                }
                if let Some(b) = else_ {
                    lines.push(format!("{}}} else {{", indent));
                    ctx.push_scope();
                    lines.extend(self.gen_stmts(b, ctx, &format!("{}    ", indent)));
                    ctx.pop_scope();
                }
                lines.push(format!("{}}}", indent));
                lines
            }
            WStmtKind::While { cond, body } => {
                let (pre, code) = self.gen_expr_with_pre(cond, ctx, indent);
                let mut lines = pre;
                lines.push(format!("{}while ({}) {{", indent, code));
                ctx.push_scope();
                lines.extend(self.gen_stmts(body, ctx, &format!("{}    ", indent)));
                ctx.pop_scope();
                lines.push(format!("{}}}", indent));
                lines
            }
            WStmtKind::ForIn { var, iterable, body } => {
                let (pre, code, elem_ty) = self.gen_iterable(iterable, ctx, indent);
                let mut lines = pre;
                lines.push(format!("{}foreach ({} as ${}) {{", indent, code, var));
                ctx.push_scope();
                ctx.declare(var, elem_ty);
                lines.extend(self.gen_stmts(body, ctx, &format!("{}    ", indent)));
                ctx.pop_scope();
                lines.push(format!("{}}}", indent));
                lines
            }
            WStmtKind::Break => vec![format!("{}break;", indent)],
            WStmtKind::Continue => vec![format!("{}continue;", indent)],
            WStmtKind::Transaction { body, result_context } => self.gen_transaction(body, *result_context, ctx, indent, s.span),
            WStmtKind::UnsafePhp { raw } => {
                let mut lines: Vec<String> = Vec::new();
                lines.push(format!("{}// WPX-WARNING: unverified native code ({}:{})", indent, ctx.file_path, s.span.start_line_hint()));
                for raw_line in raw.lines() {
                    if raw_line.trim().is_empty() {
                        lines.push(String::new());
                    } else {
                        lines.push(format!("{}{}", indent, raw_line));
                    }
                }
                lines
            }
            WStmtKind::ExprStmt(e) => {
                if let WExprKind::MethodCall { receiver, method, args } = &e.kind {
                    if method == "push" {
                        if let Some(arg) = args.first() {
                            if let WExprKind::Ident(rname) = &receiver.kind {
                                let (pre, acode) = self.gen_expr_with_pre(arg, ctx, indent);
                                let mut lines = pre;
                                lines.push(format!("{}{}[] = {};", indent, self.var_ref(rname, ctx), acode));
                                return lines;
                            }
                        }
                    }
                }
                let (pre, code) = self.gen_expr_with_pre(e, ctx, indent);
                let mut lines = pre;
                lines.push(format!("{}{};", indent, code));
                lines
            }
        }
    }

    fn gen_iterable(&self, e: &WExpr, ctx: &mut Ctx, indent: &str) -> (Vec<String>, String, Ty) {
        let (pre, code) = self.gen_expr_with_pre(e, ctx, indent);
        let elem = match &e.ty {
            Ty::List(inner) => (**inner).clone(),
            Ty::Query { row, .. } => (**row).clone(),
            _ => Ty::Unknown,
        };
        if let WExprKind::QueryPlan(plan) = &e.kind {
            let model_ref = self.class_ref(&plan.model);
            return (pre, format!("{}::fetch({})", model_ref, code), elem);
        }
        (pre, code, elem)
    }

    fn gen_place_code(&self, p: &WPlace, ctx: &mut Ctx, indent: &str) -> (Vec<String>, String, Option<Ty>) {
        match p {
            WPlace::Local(name) => {
                let ty = ctx.lookup_ty(name);
                (Vec::new(), self.var_ref(name, ctx), ty)
            }
            WPlace::SelfField(field) => {
                let ty = ctx.cur_self.as_ref().and_then(|t| self.fields_by_type.get(t)).and_then(|fs| fs.iter().find(|(n, _, _)| n == field)).map(|(_, t, _)| t.clone());
                (Vec::new(), format!("$this->{}", php_ident(field)), ty)
            }
            WPlace::Field { receiver, field } => {
                let (pre, rcode) = self.gen_expr_with_pre(receiver, ctx, indent);
                let eff_ty = self.effective_ty(receiver, ctx);
                let ty = match &eff_ty {
                    Ty::Instance(type_name) => self.fields_by_type.get(type_name).and_then(|fs| fs.iter().find(|(n, _, _)| n == field)).map(|(_, t, _)| t.clone()),
                    Ty::Record(fields) => fields.iter().find(|(k, _)| k == field).map(|(_, t)| t.clone()),
                    _ => None,
                };
                let code = match &eff_ty {
                    Ty::Record(_) => format!("{}['{}']", rcode, escape_sq(field)),
                    _ => format!("{}->{}", rcode, php_ident(field)),
                };
                (pre, code, ty)
            }
            WPlace::Index { base, index } => {
                let (pre1, bcode) = self.gen_expr_with_pre(base, ctx, indent);
                let (pre2, icode) = self.gen_expr_with_pre(index, ctx, indent);
                let mut pre = pre1;
                pre.extend(pre2);
                let ty = match &base.ty {
                    Ty::Map(_, v) => Some((**v).clone()),
                    Ty::List(elem) => Some((**elem).clone()),
                    _ => None,
                };
                (pre, format!("{}[{}]", bcode, icode), ty)
            }
        }
    }

    fn gen_transaction(&self, body: &[WStmt], result_context: bool, ctx: &mut Ctx, indent: &str, span: Span) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        let outcome = ctx.fresh("outcome");
        let captures = ctx.capture_names();
        let use_list = captures.iter().map(|n| format!("${}", n)).collect::<Vec<_>>().join(", ");
        lines.push(format!("{}global $wpdb;", indent));
        lines.push(format!("{}$wpdb->query(\"START TRANSACTION\"); // wpx: {}", indent, span_str(span)));
        lines.push(format!("{}{} = (function () use ({}) {{", indent, outcome, use_list));
        lines.push(format!("{}    global $wpdb;", indent));
        lines.push(format!("{}    try {{", indent));
        ctx.push_scope();
        ctx.in_txn += 1;
        lines.extend(self.gen_stmts(body, ctx, &format!("{}        ", indent)));
        ctx.in_txn -= 1;
        ctx.pop_scope();
        lines.push(format!("{}        return ['commit', null];", indent));
        lines.push(format!("{}    }} catch (\\Error $__wpx_e) {{", indent));
        lines.push(format!("{}        return ['rollback-rethrow', $__wpx_e];", indent));
        lines.push(format!("{}    }} catch (\\Exception $__wpx_e) {{", indent));
        lines.push(format!("{}        \\error_log('WPX transaction failed: ' . $__wpx_e->getMessage());", indent));
        if result_context {
            lines.push(format!("{}        return ['rollback-result', \\{}\\WPX\\Result::failure('transaction_failed', 'The transaction could not be completed.')];", indent, self.root_ns));
        } else {
            lines.push(format!("{}        return ['rollback-rethrow', $__wpx_e];", indent));
        }
        lines.push(format!("{}    }}", indent));
        lines.push(format!("{}}})();", indent));
        lines.push(format!("{}if ({}[0] === 'commit') {{ $wpdb->query(\"COMMIT\"); }} else {{", indent, outcome));
        lines.push(format!("{}    $wpdb->query(\"ROLLBACK\");", indent));
        lines.push(format!("{}    if ({}[0] === 'rollback-rethrow') {{ throw {}[1]; }}", indent, outcome, outcome));
        if ctx.in_endpoint {
            lines.push(format!("{}    $__wpx_txn_r = {}[1];", indent, outcome));
            lines.push(format!("{}    if ($__wpx_txn_r instanceof \\{}\\WPX\\Result) {{ return $__wpx_txn_r->is_ok() ? \\{}\\WPX\\Util::serialize($__wpx_txn_r->value()) : {}; }}", indent, self.root_ns, self.root_ns, result_to_wp_error("$__wpx_txn_r")));
            lines.push(format!("{}    return \\{}\\WPX\\Util::serialize($__wpx_txn_r);", indent, self.root_ns));
        } else {
            lines.push(format!("{}    return {}[1];", indent, outcome));
        }
        lines.push(format!("{}}}", indent));
        lines
    }

    fn gen_boundary_lines(&self, code: String, ty: &Ty, ctx: &mut Ctx, indent: &str) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        match ty {
            Ty::Result(_) => {
                let t = ctx.fresh("br");
                lines.push(format!("{}{} = {};", indent, t, code));
                lines.push(format!("{}return {}->is_ok() ? \\{}\\WPX\\Util::serialize({}->value()) : {};", indent, t, self.root_ns, t, result_to_wp_error(&t)));
            }
            Ty::Query { model, .. } => {
                let q = ctx.fresh("q");
                let model_ref = self.class_ref(model);
                lines.push(format!("{}{} = {};", indent, q, code));
                if ctx.endpoint_paginate {
                    lines.push(format!("{}return ['items' => \\{}\\WPX\\Util::serialize({}::fetch({})), 'page' => $page, 'per_page' => $per_page, 'total' => {}::count({}->withoutPagination())];", indent, self.root_ns, model_ref, q, model_ref, q));
                } else {
                    lines.push(format!("{}return \\{}\\WPX\\Util::serialize({}::fetch({}));", indent, self.root_ns, model_ref, q));
                }
            }
            Ty::FieldRef { .. } | Ty::Predicate(_) | Ty::Direction => {
                lines.push(format!("{}return \\{}\\WPX\\Util::serialize({});", indent, self.root_ns, code));
            }
            _ => {
                lines.push(format!("{}return \\{}\\WPX\\Util::serialize({});", indent, self.root_ns, code));
            }
        }
        lines
    }

    fn maybe_scale(&self, code: &str, from: &Ty, to: &Ty) -> String {
        if let Ty::Decimal { scale: Some(s) } = to {
            match from {
                Ty::Decimal { scale: Some(fs) } if fs == s => return code.to_string(),
                Ty::Decimal { .. } => return format!("\\{}\\WPX\\Decimal::round({}, {})", self.root_ns, code, s),
                Ty::Int => return format!("\\{}\\WPX\\Decimal::round((string)({}), {})", self.root_ns, code, s),
                _ => {}
            }
        }
        code.to_string()
    }
}

trait SpanLineHint {
    fn start_line_hint(&self) -> u32;
}

impl SpanLineHint for Span {
    fn start_line_hint(&self) -> u32 {
        self.start
    }
}

fn result_to_wp_error(temp: &str) -> String {
    format!(
        "(function ($__wpx_r) {{ $__wpx_code = $__wpx_r->code() ?? 'error'; $__wpx_status = match ($__wpx_code) {{ 'validation_failed' => 400, 'not_found' => 404, 'db_error' => 500, 'transaction_failed' => 500, default => 400 }}; return new \\WP_Error($__wpx_code, $__wpx_r->message() ?? '', ['status' => $__wpx_status]); }})({})",
        temp
    )
}

fn sanitize_stage_code(stage: &str, value_code: &str) -> String {
    match stage {
        "trim" => format!("\\trim({})", value_code),
        "strip_tags" => format!("\\strip_tags({})", value_code),
        "lower" => format!("\\mb_strtolower({})", value_code),
        "upper" => format!("\\mb_strtoupper({})", value_code),
        "text" => format!("\\sanitize_text_field({})", value_code),
        other => format!("\\{}({})", other, value_code),
    }
}

pub fn gen_convert_code(kind: &str, code: &str, root: &str) -> String {
    match kind {
        "int" => format!("(\\filter_var({}, \\FILTER_VALIDATE_INT) === false ? null : (int) {})", code, code),
        "decimal" => format!("\\{}\\WPX\\Decimal::parse((string) {})", root, code),
        "datetime" => format!("(function ($__wpx_v) {{ try {{ return (new \\DateTimeImmutable((string) $__wpx_v))->setTimezone(new \\DateTimeZone('UTC'))->format('Y-m-d H:i:s'); }} catch (\\Throwable $__wpx_e) {{ return null; }} }})({})", code),
        "email" => format!("(\\filter_var({}, \\FILTER_VALIDATE_EMAIL) === false ? null : {})", code, code),
        _ => format!("(\\is_scalar({}) ? (string) {} : null)", code, code),
    }
}

impl Gen {
    fn gen_expr_with_pre(&self, e: &WExpr, ctx: &mut Ctx, indent: &str) -> (Vec<String>, String) {
        match &e.kind {
            WExprKind::EarlyExit { value } => {
                let (mut pre, vcode) = self.gen_expr_with_pre(value, ctx, indent);
                let t = ctx.fresh("r");
                pre.push(format!("{}{} = {};", indent, t, vcode));
                if ctx.in_txn > 0 {
                    pre.push(format!("{}if (!{}->is_ok()) {{ return ['rollback-result', {}]; }}", indent, t, t));
                } else if ctx.in_endpoint {
                    pre.push(format!("{}if (!{}->is_ok()) {{ return {}; }}", indent, t, result_to_wp_error(&t)));
                } else {
                    pre.push(format!("{}if (!{}->is_ok()) {{ return {}; }}", indent, t, t));
                }
                (pre, format!("{}->value()", t))
            }
            WExprKind::Convert { kind, arg, fallible } => {
                let (mut pre, acode) = self.gen_expr_with_pre(arg, ctx, indent);
                let t = ctx.fresh("c");
                pre.push(format!("{}{} = {};", indent, t, acode));
                let code = self.convert_render(*kind, *fallible, &t, &arg.ty);
                (pre, code)
            }
            WExprKind::Template(t) => self.gen_template_with_pre(t, ctx, indent),
            WExprKind::Match { subject, arms } => self.gen_match_with_pre(subject, arms, e, ctx, indent),
            WExprKind::Block(stmts) => {
                ctx.push_scope();
                let temp = ctx.fresh("b");
                let mut lines: Vec<String> = vec![format!("{}{} = null;", indent, temp)];
                let n = stmts.len();
                for (i, s) in stmts.iter().enumerate() {
                    if i == n - 1 {
                        if let WStmtKind::ExprStmt(ex) = &s.kind {
                            let (pre, code) = self.gen_expr_with_pre(ex, ctx, indent);
                            lines.extend(pre);
                            lines.push(format!("{}{} = {};", indent, temp, code));
                            continue;
                        }
                    }
                    lines.extend(self.gen_stmt(s, ctx, indent));
                }
                ctx.pop_scope();
                (lines, temp)
            }
            _ => (Vec::new(), self.gen_expr_core(e, ctx)),
        }
    }

    fn convert_render(&self, kind: ConvertKind, fallible: bool, temp: &str, arg_ty: &Ty) -> String {
        if !fallible {
            return match kind {
                ConvertKind::Int => temp.to_string(),
                ConvertKind::Decimal => {
                    if matches!(arg_ty, Ty::Int) {
                        format!("\\{}\\WPX\\Decimal::from_int({})", self.root_ns, temp)
                    } else {
                        temp.to_string()
                    }
                }
                ConvertKind::Str => format!("(string)({})", temp),
                ConvertKind::DateTime | ConvertKind::Email => temp.to_string(),
            };
        }
        let k = match kind {
            ConvertKind::Int => "int",
            ConvertKind::Decimal => "decimal",
            ConvertKind::Str => "string",
            ConvertKind::DateTime => "datetime",
            ConvertKind::Email => "email",
        };
        gen_convert_code(k, temp, &self.root_ns)
    }

    fn gen_child(&self, e: &WExpr, ctx: &mut Ctx) -> String {
        let (pre, code) = self.gen_expr_with_pre(e, ctx, "    ");
        if pre.is_empty() {
            return code;
        }
        let mut uses: Vec<String> = ctx.capture_names().iter().map(|n| format!("${}", n)).collect();
        if ctx.in_txn > 0 && !uses.iter().any(|u| u == "$wpdb") {
            uses.push("$wpdb".to_string());
        }
        let use_list = uses.join(", ");
        let mut body = String::new();
        for l in &pre {
            body.push_str(l);
            body.push('\n');
        }
        format!("(function () use ({}) {{\n{}    return {};\n}})()", use_list, body, code)
    }

    fn gen_match_with_pre(&self, subject: &WExpr, arms: &[(WPattern, WExpr)], whole: &WExpr, ctx: &mut Ctx, indent: &str) -> (Vec<String>, String) {
        let (mut pre, scode) = self.gen_expr_with_pre(subject, ctx, indent);
        let t = ctx.fresh("m");
        pre.push(format!("{}{} = {};", indent, t, scode));
        let subj_ty = subject.ty.clone();
        let mut code = format!("match (true) {{\n");
        for (pat, val) in arms {
            let (guard, bind): (String, Option<(String, Ty)>) = match pat {
                WPattern::Literal(v) => (format!("\\{}\\WPX\\Util::same({}, {})", self.root_ns, t, lit_php(v)), None),
                WPattern::Wildcard => ("default".to_string(), None),
                WPattern::Success(b) => (format!("{}->is_ok()", t), b.as_ref().map(|n| {
                    let inner = match &subj_ty {
                        Ty::Result(inner) => (**inner).clone(),
                        _ => Ty::Unknown,
                    };
                    (n.clone(), inner)
                })),
                WPattern::Failure(b) => (format!("!{}->is_ok()", t), b.as_ref().map(|n| {
                    (n.clone(), Ty::Record(vec![("code".to_string(), Ty::Str), ("message".to_string(), Ty::Str)]))
                })),
            };
            ctx.push_scope();
            let acode: String = if let Some((bname, bty)) = &bind {
                ctx.declare(bname, bty.clone());
                let bind_assign = match pat {
                    WPattern::Success(_) => format!("${} = {}->value();", bname, t),
                    _ => format!("${} = ['code' => {}->error()?->get_error_code(), 'message' => {}->error()?->get_error_message()];", bname, t, t),
                };
                let (apre, avcode) = self.gen_expr_with_pre(val, ctx, "        ");
                let mut uses: Vec<String> = ctx.capture_names().iter().map(|n| format!("${}", n)).collect();
                if !uses.iter().any(|u| u == &t) {
                    uses.push(t.clone());
                }
                let mut body = format!("        {}\n", bind_assign);
                for l in &apre {
                    body.push_str(l);
                    body.push('\n');
                }
                body.push_str(&format!("        return {};", avcode));
                format!("(function () use ({}) {{\n{}}})()", uses.join(", "), body)
            } else {
                self.gen_child(val, ctx)
            };
            ctx.pop_scope();
            code.push_str(&format!("{}    {} => {},\n", indent, guard, acode));
        }
        code.push_str(&format!("{}}}", indent));
        let _ = whole;
        (pre, code)
    }

    fn gen_expr_core(&self, e: &WExpr, ctx: &mut Ctx) -> String {
        match &e.kind {
            WExprKind::Lit(v) => lit_php(v),
            WExprKind::Ident(name) => self.var_ref(name, ctx),
            WExprKind::Self_ => "$this".to_string(),
            WExprKind::Unary { expr, .. } => format!("(!{})", self.gen_child(expr, ctx)),
            WExprKind::Binary { op, lhs, rhs } => self.gen_binary(e, *op, lhs, rhs, ctx),
            WExprKind::Coalesce { lhs, rhs } => format!("({} ?? {})", self.gen_child(lhs, ctx), self.gen_child(rhs, ctx)),
            WExprKind::Call { callee, args } => {
                let arg_codes: Vec<String> = args.iter().enumerate().map(|(i, a)| {
                    let code = self.gen_child(a, ctx);
                    let expected: Option<Ty> = match callee {
                        Callee::UserFn(name) => self.fn_params.get(name).and_then(|ps| ps.get(i).cloned()),
                        Callee::Constructor(type_name) => self.fields_by_type.get(type_name).and_then(|fs| fs.get(i)).map(|(_, t, _)| t.clone()),
                        _ => None,
                    };
                    match expected {
                        Some(et) => self.maybe_scale(&code, &a.ty, &et),
                        None => code,
                    }
                }).collect();
                match callee {
                    Callee::UserFn(name) => {
                        let fname = if self.symbol_pkg.get(name) == Some(&ctx.pkg) {
                            php_ident(name)
                        } else {
                            format!("\\{}\\{}", self.ns_of_symbol(name), php_ident(name))
                        };
                        format!("{}({})", fname, arg_codes.join(", "))
                    }
                    Callee::Constructor(type_name) => format!("new {}({})", self.class_ref(type_name), arg_codes.join(", ")),
                    Callee::Native { symbol, .. } => format!("\\{}({})", symbol, arg_codes.join(", ")),
                }
            }
            WExprKind::MethodCall { receiver, method, args } => self.gen_method_call(receiver, method, args, ctx),
            WExprKind::FieldGet { receiver, field } => {
                let rcode = self.gen_child(receiver, ctx);
                let eff_ty = self.effective_ty(receiver, ctx);
                match &eff_ty {
                    Ty::Record(_) => format!("{}['{}']", rcode, escape_sq(field)),
                    _ => format!("{}->{}", rcode, php_ident(field)),
                }
            }
            WExprKind::FieldRef { .. } => "null".to_string(),
            WExprKind::Index { base, index } => format!("({}[{}] ?? null)", self.gen_child(base, ctx), self.gen_child(index, ctx)),
            WExprKind::ListLit(items) => format!("[{}]", items.iter().map(|x| self.gen_child(x, ctx)).collect::<Vec<_>>().join(", ")),
            WExprKind::RecordLit(entries) => {
                let parts: Vec<String> = entries.iter().map(|(k, v)| format!("'{}' => {}", escape_sq(k), self.gen_child(v, ctx))).collect();
                format!("[{}]", parts.join(", "))
            }
            WExprKind::Success { value } => match value {
                Some(v) => format!("\\{}\\WPX\\Result::success({})", self.root_ns, self.gen_child(v, ctx)),
                None => format!("\\{}\\WPX\\Result::success()", self.root_ns),
            },
            WExprKind::Failure { code, message } => format!(
                "\\{}\\WPX\\Result::failure({}, {})",
                self.root_ns,
                self.gen_child(code, ctx),
                self.gen_child(message, ctx)
            ),
            WExprKind::Validated => "$__wpx_validated".to_string(),
            WExprKind::Input { arg } => format!(
                "(function ($__wpx_v) {{ return \\is_scalar($__wpx_v) ? (string) $__wpx_v : null; }})($__wpx_request->get_param({}))",
                self.gen_child(arg, ctx)
            ),
            WExprKind::Persistence(op) => self.gen_persistence(op, ctx),
            WExprKind::QueryPlan(plan) => self.gen_query_plan(plan, ctx),
            WExprKind::Template(_) | WExprKind::Match { .. } | WExprKind::Block(_) | WExprKind::EarlyExit { .. } | WExprKind::Convert { .. } => {
                let (pre, code) = self.gen_expr_with_pre(e, ctx, "    ");
                if pre.is_empty() {
                    code
                } else {
                    let uses: Vec<String> = ctx.capture_names().iter().map(|n| format!("${}", n)).collect();
                    let mut body = String::new();
                    for l in &pre {
                        body.push_str(l);
                        body.push('\n');
                    }
                    format!("(function () use ({}) {{\n{}    return {};\n}})()", uses.join(", "), body, code)
                }
            }
        }
    }

    fn dec_arg(&self, code: String, ty: &Ty) -> String {
        if matches!(ty, Ty::Int) {
            format!("(string)({})", code)
        } else {
            code
        }
    }

    fn gen_binary(&self, e: &WExpr, op: BinOp, lhs: &WExpr, rhs: &WExpr, ctx: &mut Ctx) -> String {
        let lc = self.gen_child(lhs, ctx);
        let rc = self.gen_child(rhs, ctx);
        let root = self.root_ns.clone();
        let scale_arg = match &e.scale {
            Some(ScaleFact::Known(n)) => n.to_string(),
            _ => "null".to_string(),
        };
        let is_decimal = matches!(e.ty, Ty::Decimal { .. })
            || matches!(lhs.ty, Ty::Decimal { .. })
            || matches!(rhs.ty, Ty::Decimal { .. });
        match op {
            BinOp::Add => {
                if matches!(e.ty, Ty::Str) {
                    format!("({} . {})", lc, rc)
                } else if is_decimal {
                    format!("\\{}\\WPX\\Decimal::add({}, {}, {})", root, self.dec_arg(lc, &lhs.ty), self.dec_arg(rc, &rhs.ty), scale_arg)
                } else {
                    format!("({} + {})", lc, rc)
                }
            }
            BinOp::Sub => {
                if is_decimal {
                    format!("\\{}\\WPX\\Decimal::sub({}, {}, {})", root, self.dec_arg(lc, &lhs.ty), self.dec_arg(rc, &rhs.ty), scale_arg)
                } else {
                    format!("({} - {})", lc, rc)
                }
            }
            BinOp::Mul => {
                if is_decimal {
                    format!("\\{}\\WPX\\Decimal::mul({}, {}, {})", root, self.dec_arg(lc, &lhs.ty), self.dec_arg(rc, &rhs.ty), scale_arg)
                } else {
                    format!("({} * {})", lc, rc)
                }
            }
            BinOp::Div => {
                if is_decimal {
                    format!("\\{}\\WPX\\Decimal::div({}, {}, {})", root, self.dec_arg(lc, &lhs.ty), self.dec_arg(rc, &rhs.ty), scale_arg)
                } else if matches!(e.ty, Ty::Int) {
                    let uses: Vec<String> = ctx.capture_names().iter().map(|n| format!("${}", n)).collect();
                    format!(
                        "(function () use ({}) {{ $__wpx_a = {}; $__wpx_b = {}; return $__wpx_b === 0 ? throw new \\DivisionByZeroError('WPX236: division by zero') : \\intdiv($__wpx_a, $__wpx_b); }})()",
                        uses.join(", "),
                        lc,
                        rc
                    )
                } else {
                    format!("({} / {})", lc, rc)
                }
            }
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                if is_decimal {
                    let m = match op {
                        BinOp::Lt => "lt",
                        BinOp::Le => "lte",
                        BinOp::Gt => "gt",
                        _ => "gte",
                    };
                    format!("\\{}\\WPX\\Decimal::{}({}, {})", root, m, self.dec_arg(lc, &lhs.ty), self.dec_arg(rc, &rhs.ty))
                } else {
                    format!("({} {} {})", lc, binop_str(op), rc)
                }
            }
            BinOp::Eq | BinOp::Ne => {
                let neg = matches!(op, BinOp::Ne);
                if is_decimal {
                    let m = if neg { "neq" } else { "eq" };
                    format!("\\{}\\WPX\\Decimal::{}({}, {})", root, m, self.dec_arg(lc, &lhs.ty), self.dec_arg(rc, &rhs.ty))
                } else if matches!(lhs.ty, Ty::List(_) | Ty::Map(..) | Ty::Record(_)) || matches!(rhs.ty, Ty::List(_) | Ty::Map(..) | Ty::Record(_)) {
                    if neg {
                        format!("!\\{}\\WPX\\Util::same({}, {})", root, lc, rc)
                    } else {
                        format!("\\{}\\WPX\\Util::same({}, {})", root, lc, rc)
                    }
                } else if neg {
                    format!("({} !== {})", lc, rc)
                } else {
                    format!("({} === {})", lc, rc)
                }
            }
            BinOp::And => format!("({} && {})", lc, rc),
            BinOp::Or => format!("({} || {})", lc, rc),
        }
    }

    fn gen_method_call(&self, receiver: &WExpr, method: &str, args: &[WExpr], ctx: &mut Ctx) -> String {
        let rc = self.gen_child(receiver, ctx);
        let arg = |i: usize, c: &mut Ctx| -> String {
            args.get(i).map(|a| self.gen_child(a, c)).unwrap_or_else(|| "null".to_string())
        };
        let scaled_arg = |i: usize, c: &mut Ctx| -> String {
            match args.get(i) {
                Some(a) => {
                    let code = self.gen_child(a, c);
                    let expected: Option<Ty> = match &receiver.ty {
                        Ty::Instance(type_name) => self.method_params.get(&(type_name.clone(), method.to_string())).and_then(|ps| ps.get(i).cloned()),
                        _ => None,
                    };
                    match expected {
                        Some(et) => self.maybe_scale(&code, &a.ty, &et),
                        None => code,
                    }
                }
                None => "null".to_string(),
            }
        };
        match &receiver.ty {
            Ty::Str | Ty::Email => match method {
                "length" => format!("\\mb_strlen({})", rc),
                "slice" => format!("\\{}\\WPX\\Util::slice({}, {}, {})", self.root_ns, rc, arg(0, ctx), arg(1, ctx)),
                "trim" => format!("\\trim({})", rc),
                "lower" => format!("\\mb_strtolower({})", rc),
                "upper" => format!("\\mb_strtoupper({})", rc),
                "contains" => format!("\\str_contains({}, {})", rc, arg(0, ctx)),
                "starts_with" => format!("\\str_starts_with({}, {})", rc, arg(0, ctx)),
                "split" => format!("\\explode({}, {})", arg(0, ctx), rc),
                _ => format!("{}->{}({})", rc, php_ident(method), args.iter().map(|a| self.gen_child(a, ctx)).collect::<Vec<_>>().join(", ")),
            },
            Ty::List(_) => match method {
                "length" => format!("\\count({})", rc),
                "get" => format!("({}[{}] ?? null)", rc, arg(0, ctx)),
                "contains" => format!("\\{}\\WPX\\Util::contains({}, {})", self.root_ns, arg(0, ctx), rc),
                "push" => {
                    let a = arg(0, ctx);
                    format!("(function () use (&{}) {{ {}[] = {}; }})()", rc, rc, a)
                }
                _ => format!("{}->{}({})", rc, php_ident(method), args.iter().map(|x| self.gen_child(x, ctx)).collect::<Vec<_>>().join(", ")),
            },
            Ty::Map(..) => match method {
                "get" => format!("({}[{}] ?? null)", rc, arg(0, ctx)),
                "has" => format!("\\array_key_exists({}, {})", arg(0, ctx), rc),
                "keys" => format!("\\array_keys({})", rc),
                "values" => format!("\\array_values({})", rc),
                _ => format!("{}->{}({})", rc, php_ident(method), args.iter().map(|x| self.gen_child(x, ctx)).collect::<Vec<_>>().join(", ")),
            },
            Ty::Int => {
                if method == "to_string" {
                    format!("(string)({})", rc)
                } else {
                    format!("{}->{}({})", rc, php_ident(method), args.iter().map(|x| self.gen_child(x, ctx)).collect::<Vec<_>>().join(", "))
                }
            }
            _ => {
                let arg_codes: Vec<String> = args.iter().enumerate().map(|(i, a)| {
                    let code = self.gen_child(a, ctx);
                    let expected: Option<Ty> = match &receiver.ty {
                        Ty::Instance(type_name) => self.method_params.get(&(type_name.clone(), method.to_string())).and_then(|ps| ps.get(i).cloned()),
                        _ => None,
                    };
                    match expected {
                        Some(et) => self.maybe_scale(&code, &a.ty, &et),
                        None => code,
                    }
                }).collect();
                let _ = scaled_arg;
                format!("{}->{}({})", rc, php_ident(method), arg_codes.join(", "))
            }
        }
    }

    fn gen_persistence(&self, op: &PersistenceOp, ctx: &mut Ctx) -> String {
        match op {
            PersistenceOp::Find { model, id } => format!("{}::find({})", self.class_ref(model), self.gen_child(id, ctx)),
            PersistenceOp::FindOrFail { model, id } => format!("{}::findOrFail({})", self.class_ref(model), self.gen_child(id, ctx)),
            PersistenceOp::Lock { model, id } => format!("{}::lock({})", self.class_ref(model), self.gen_child(id, ctx)),
            PersistenceOp::RefreshType { model, id } => format!("{}::refreshById({})", self.class_ref(model), self.gen_child(id, ctx)),
            PersistenceOp::Create { model, record, .. } => format!("{}::create({})", self.class_ref(model), self.gen_child(record, ctx)),
            PersistenceOp::Save { receiver, .. } => format!("{}->save()", self.gen_child(receiver, ctx)),
            PersistenceOp::RefreshInstance { receiver } => format!("{}->refresh()", self.gen_child(receiver, ctx)),
        }
    }

    fn gen_query_plan(&self, plan: &WQueryPlan, ctx: &mut Ctx) -> String {
        let mut code = format!("\\{}\\WPX\\Query::make({}::class)", self.root_ns, self.class_ref(&plan.model));
        for pred in &plan.predicates {
            let (sql, params) = self.predicate_sql(pred, &plan.model, ctx);
            code.push_str(&format!("->where(\"{}\", [{}])", sql.replace('\\', "\\\\").replace('"', "\\\""), params.join(", ")));
        }
        if let Some(sel) = &plan.select {
            let cols: Vec<String> = sel.iter().map(|c| format!("'{}'", escape_sq(c))).collect();
            code.push_str(&format!("->select([{}])", cols.join(", ")));
        }
        for (field, dir) in &plan.orders {
            code.push_str(&format!("->order('{}', '{}')", escape_sq(field), escape_sq(dir)));
        }
        if let Some((p, n)) = &plan.page {
            code.push_str(&format!("->page({}, {})", self.gen_child(p, ctx), self.gen_child(n, ctx)));
        }
        if let Some(l) = &plan.limit {
            code.push_str(&format!("->limit({})", self.gen_child(l, ctx)));
        }
        code
    }

    fn predicate_sql(&self, p: &WPredicate, model: &str, ctx: &mut Ctx) -> (String, Vec<String>) {
        match p {
            WPredicate::Compare { field, op, value } => {
                let sql_op = match op {
                    BinOp::Eq => "=",
                    BinOp::Ne => "<>",
                    BinOp::Lt => "<",
                    BinOp::Le => "<=",
                    BinOp::Gt => ">",
                    _ => ">=",
                };
                let ph = self.fields_by_type.get(model).and_then(|fs| fs.iter().find(|(n, _, _)| n == field)).map(|(_, t, _)| Self::ph_placeholder(t)).unwrap_or("%s");
                (format!("`{}` {} {}", field, sql_op, ph), vec![self.gen_child(value, ctx)])
            }
            WPredicate::IsNull { field, negated } => {
                if *negated {
                    (format!("`{}` IS NOT NULL", field), vec![])
                } else {
                    (format!("`{}` IS NULL", field), vec![])
                }
            }
            WPredicate::And(xs) => {
                let mut sqls: Vec<String> = Vec::new();
                let mut params: Vec<String> = Vec::new();
                for x in xs {
                    let (s, ps) = self.predicate_sql(x, model, ctx);
                    sqls.push(s);
                    params.extend(ps);
                }
                (format!("({})", sqls.join(" AND ")), params)
            }
            WPredicate::Or(xs) => {
                let mut sqls: Vec<String> = Vec::new();
                let mut params: Vec<String> = Vec::new();
                for x in xs {
                    let (s, ps) = self.predicate_sql(x, model, ctx);
                    sqls.push(s);
                    params.extend(ps);
                }
                (format!("({})", sqls.join(" OR ")), params)
            }
            WPredicate::Expr(e) => (self.gen_child(e, ctx), vec![]),
        }
    }

    fn gen_template_with_pre(&self, t: &WTemplate, ctx: &mut Ctx, indent: &str) -> (Vec<String>, String) {
        let var = ctx.fresh("out");
        let mut lines: Vec<String> = vec![format!("{}{} = '';", indent, var)];
        self.gen_template_items(&t.items, ctx, indent, &var, &mut lines);
        (lines, var)
    }

    fn gen_template_items(&self, items: &[WTemplateItem], ctx: &mut Ctx, indent: &str, var: &str, lines: &mut Vec<String>) {
        for item in items {
            match item {
                WTemplateItem::Output { expr, context } => {
                    let (pre, code) = self.gen_expr_with_pre(expr, ctx, indent);
                    lines.extend(pre);
                    let esc = self.escape_for(*context, &code, &expr.ty);
                    lines.push(format!("{}{} .= {};", indent, var, esc));
                }
                WTemplateItem::Element { tag, attrs, children } => {
                    lines.push(format!("{}{} .= '<{}';", indent, var, tag));
                    for (aname, aval, actx) in attrs {
                        let (pre, code) = self.gen_expr_with_pre(aval, ctx, indent);
                        lines.extend(pre);
                        let esc = self.escape_for(*actx, &code, &aval.ty);
                        lines.push(format!("{}{} .= ' {}=\"' . {} . '\"';", indent, var, aname, esc));
                    }
                    lines.push(format!("{}{} .= '>';", indent, var));
                    self.gen_template_items(children, ctx, indent, var, lines);
                    if !is_void_element(tag) {
                        lines.push(format!("{}{} .= '</{}>';", indent, var, tag));
                    }
                }
                WTemplateItem::Table { source, row_var, body } => {
                    let (pre, code) = self.gen_expr_with_pre(source, ctx, indent);
                    lines.extend(pre);
                    let fetch_code = match &source.kind {
                        WExprKind::QueryPlan(plan) => format!("{}::fetch({})", self.class_ref(&plan.model), code),
                        _ => code,
                    };
                    let row_name = row_var.clone().unwrap_or_else(|| ctx.fresh("row").trim_start_matches('$').to_string());
                    ctx.push_scope();
                    let row_ty = match &source.ty {
                        Ty::Query { row, .. } => (**row).clone(),
                        Ty::List(e) => (**e).clone(),
                        _ => Ty::Unknown,
                    };
                    if row_var.is_some() {
                        ctx.declare(&row_name, row_ty);
                    }
                    lines.push(format!("{}foreach ({} as ${}) {{", indent, fetch_code, row_name));
                    self.gen_template_items(body, ctx, &format!("{}    ", indent), var, lines);
                    lines.push(format!("{}}}", indent));
                    ctx.pop_scope();
                }
                WTemplateItem::Unsafe { raw } => {
                    lines.push(format!("{}// WPX-WARNING: unverified native code ({})", indent, ctx.file_path));
                    for rl in raw.lines() {
                        if rl.trim().is_empty() {
                            lines.push(String::new());
                        } else {
                            lines.push(format!("{}{}", indent, rl));
                        }
                    }
                }
                WTemplateItem::Return { value } => {
                    if let Some(v) = value {
                        let (pre, code) = self.gen_expr_with_pre(v, ctx, indent);
                        lines.extend(pre);
                        lines.push(format!("{}return {};", indent, code));
                    }
                }
            }
        }
    }

    fn escape_for(&self, context: OutCtx, code: &str, ty: &Ty) -> String {
        let stringified = match ty {
            Ty::Str | Ty::Email => format!("({} ?? '')", code),
            _ => format!("(string)({} ?? '')", code),
        };
        match context {
            OutCtx::Text => format!("\\esc_html({})", stringified),
            OutCtx::Attr => format!("\\esc_attr({})", stringified),
            OutCtx::UrlAttr => format!("\\esc_attr(\\esc_url({}))", stringified),
            OutCtx::LinkUrl => format!("\\esc_url({})", stringified),
            OutCtx::Raw => code.to_string(),
        }
    }
}

fn is_void_element(tag: &str) -> bool {
    matches!(
        tag,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta" | "param" | "source" | "track" | "wbr"
    )
}

fn span_str(s: Span) -> String {
    format!("f{}:{}-{}", s.file_id, s.start, s.end)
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
