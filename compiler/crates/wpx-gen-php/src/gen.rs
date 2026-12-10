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
    /// Generated-line -> WPX span mapping (9.5), by generated file path.
    pub line_maps: std::collections::HashMap<String, Vec<LineMapEntry>>,
    /// JS generated-line mappings by generated file path (filled by the
    /// driver when merging wpx-gen-js output).
    pub js_line_maps: std::collections::HashMap<String, Vec<LineMapEntry>>,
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

/// Build-time options that do not live in WPX source, currently the manifest's
/// `[requires.plugins]` runtime gates (05 §3.6).
#[derive(Clone, Debug, Default)]
pub struct GenOptions {
    /// plugin slug (or `dir/file.php`) → version constraint, sorted by key.
    pub requires_plugins: Vec<(String, String)>,
    /// `[assets]` enqueue declarations (8.5/D-187), in manifest order.
    pub assets: Vec<GenAsset>,
    /// Declare composer dependencies: require vendor/autoload.php when present.
    pub vendor_autoload: bool,
    /// `[admin] footer_text`: replacement admin footer credit (Some("") hides it).
    pub admin_footer_text: Option<String>,
    /// `[admin] footer_version`: replacement footer version segment.
    pub admin_footer_version: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenAssetContext {
    Frontend,
    Admin,
    Editor,
}

#[derive(Clone, Debug)]
pub struct GenAsset {
    pub is_script: bool,
    pub handle: String,
    pub file: String,
    pub context: GenAssetContext,
    pub deps: Vec<String>,
}

pub struct Gen {
    root_ns: String,
    slug: String,
    api: String,
    plugin_name: String,
    version: String,
    php_req: String,
    wp_req: String,
    requires_plugins: Vec<(String, String)>,
    assets: Vec<GenAsset>,
    vendor_autoload: bool,
    admin_footer_text: Option<String>,
    admin_footer_version: Option<String>,
    drop_on_uninstall: bool,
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
    generate_with_options(project, program, &GenOptions::default())
}

pub fn generate_with_options(
    project: &ResolvedProject,
    program: &WpirProgram,
    options: &GenOptions,
) -> GeneratedArtifact {
    let mut gen = Gen::new(project, program);
    gen.requires_plugins = options.requires_plugins.clone();
    gen.assets = options.assets.clone();
    gen.vendor_autoload = options.vendor_autoload;
    gen.admin_footer_text = options.admin_footer_text.clone();
    gen.admin_footer_version = options.admin_footer_version.clone();
    let mut files: Vec<GenFile> = Vec::new();
    for (path, contents) in helpers::helper_files(&gen.root_ns) {
        files.push(GenFile { path, contents });
    }
    let mut line_maps: std::collections::HashMap<String, Vec<LineMapEntry>> = std::collections::HashMap::new();
    for m in &program.modules {
        let (contents, entries) = gen.gen_module(m);
        let path = format!("src/{}/{}.php", gen.pkg_ns.get(&m.package_id).cloned().unwrap_or_else(|| gen.root_ns.clone()), sanitize_path(&m.path));
        if !entries.is_empty() {
            line_maps.insert(path.clone(), entries);
        }
        files.push(GenFile { path, contents });
    }
    for m in &program.modules {
        for d in &m.decls {
            if let WDecl::Block(b) = d {
                files.push(GenFile {
                    path: format!("assets/blocks/{}/block.json", block_asset_stem(&b.name)),
                    contents: gen.gen_block_json(b),
                });
            }
        }
    }
    files.push(GenFile { path: format!("{}.php", gen.slug), contents: gen.gen_bootstrap(program) });
    files.push(GenFile { path: "wpx/autoload.php".to_string(), contents: gen.gen_autoload(program) });
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let slug = gen.slug.clone();
    let _ = &mut gen;
    GeneratedArtifact { files, slug, line_maps, js_line_maps: std::collections::HashMap::new() }
}

fn sanitize_path(p: &str) -> String {
    p.strip_suffix(".wpx").unwrap_or(p).to_string()
}

/// Lowercase `[a-z0-9]` segments joined by single hyphens (2.4 §3.1).
pub fn slug_is_valid(slug: &str) -> bool {
    if slug.is_empty() {
        return false;
    }
    let mut seg_nonempty = false;
    for c in slug.chars() {
        match c {
            '-' => {
                if !seg_nonempty {
                    return false;
                }
                seg_nonempty = false;
            }
            'a'..='z' | '0'..='9' => seg_nonempty = true,
            _ => return false,
        }
    }
    seg_nonempty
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
        let mut drop_on_uninstall = false;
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
                        HeaderEntry::DropOnUninstall { value, .. } => drop_on_uninstall = *value,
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
                let slug = project
                    .package_slugs
                    .get(&m.package_id)
                    .cloned()
                    .unwrap_or_else(|| m.package_id.rsplit('/').next().unwrap_or(&m.package_id).to_string());
                slug_normalize(&slug)
            };
            pkg_ns.insert(m.package_id.clone(), ns.clone());
            for d in &m.decls {
                match d {
                    WDecl::Fn(f) => {
                        symbol_pkg.insert(f.name.clone(), m.package_id.clone());
                        fn_params.insert(f.name.clone(), f.params.iter().map(|p| p.ty.clone()).collect());
                    }
                    WDecl::Component(c) => {
                        let mangled = wpx_wpir::wpir::component_fn_name(&c.name);
                        symbol_pkg.insert(mangled.clone(), m.package_id.clone());
                        fn_params.insert(mangled, c.params.iter().map(|p| p.ty.clone()).collect());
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
            requires_plugins: Vec::new(),
            assets: Vec::new(),
            vendor_autoload: false,
            admin_footer_text: None,
            admin_footer_version: None,
            drop_on_uninstall,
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

    fn gen_module(&self, m: &WpirModule) -> (String, Vec<LineMapEntry>) {
        let mut ctx = Ctx::new(self, m.package_id.clone());
        ctx.file_path = m.path.clone();
        let mut out = String::new();
        out.push_str("<?php\ndeclare(strict_types=1);\n\n");
        out.push_str(&format!("namespace {};\n\n", ctx.ns));
        let mut entries: Vec<LineMapEntry> = Vec::new();
        for (idx, d) in m.decls.iter().enumerate() {
            out.push_str(&format!("// wpx: {} decl {}\n", m.path, idx));
            let (label, span) = decl_label_and_span(d);
            let mut cursor = out.matches('\n').count() as u32 + 1;
            for line in self.gen_decl(d, idx, &mut ctx) {
                let physical = line.matches('\n').count() as u32 + 1;
                for _ in 0..physical {
                    entries.push(LineMapEntry {
                        gen_line: cursor,
                        file_id: span.file_id,
                        start: span.start,
                        end: span.end,
                        decl: label.clone(),
                    });
                    cursor += 1;
                }
                out.push_str(&line);
                out.push('\n');
            }
            out.push('\n');
        }
        (out, entries)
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

    /// PHP helpers for the manifest's runtime gates (05 §3.6). Emitted only
    /// when the project declares required plugins.
    fn gen_requirement_helpers(&self) -> String {
        if self.requires_plugins.is_empty() {
            return String::new();
        }
        let mut out = String::new();
        out.push_str("function __wpx_find_plugin(string $slug, array $installed): ?string\n{\n");
        out.push_str("    foreach (\\array_keys($installed) as $file) {\n");
        out.push_str("        if ($file === $slug || \\dirname($file) === $slug) {\n");
        out.push_str("            return $file;\n");
        out.push_str("        }\n    }\n    return null;\n}\n\n");
        out.push_str("function __wpx_version_satisfies(string $version, string $constraint): bool\n{\n");
        out.push_str("    $constraint = \\trim($constraint);\n");
        out.push_str("    if ($constraint === '' || $constraint === '*') {\n        return true;\n    }\n");
        out.push_str("    foreach (\\explode(',', $constraint) as $part) {\n");
        out.push_str("        $part = \\trim($part);\n");
        out.push_str("        if ($part === '') {\n            continue;\n        }\n");
        out.push_str("        if (\\preg_match('/^(>=|<=|>|<|==|=|\\^|~)?\\s*v?([0-9][0-9A-Za-z.+\\-]*)$/', $part, $m) !== 1) {\n");
        out.push_str("            return false;\n        }\n");
        out.push_str("        $op = $m[1] === '' ? '=' : $m[1];\n");
        out.push_str("        $target = $m[2];\n");
        out.push_str("        if ($op === '^' || $op === '~') {\n");
        out.push_str("            $clean = \\preg_replace('/[^0-9.].*$/', '', $target);\n");
        out.push_str("            $nums = \\array_map('intval', \\explode('.', $clean));\n");
        out.push_str("            $major = $nums[0] ?? 0;\n");
        out.push_str("            $minor = $nums[1] ?? null;\n");
        out.push_str("            if (\\version_compare($version, $target, '<')) {\n                return false;\n            }\n");
        out.push_str("            if ($op === '^') {\n");
        out.push_str("                if ($major > 0) {\n");
        out.push_str("                    $upper = ($major + 1) . '.0.0';\n");
        out.push_str("                } elseif ($minor !== null) {\n");
        out.push_str("                    $upper = '0.' . ($minor + 1) . '.0';\n");
        out.push_str("                } else {\n                    $upper = '1.0.0';\n                }\n");
        out.push_str("            } elseif ($minor !== null) {\n");
        out.push_str("                $upper = $major . '.' . ($minor + 1) . '.0';\n");
        out.push_str("            } else {\n                $upper = ($major + 1) . '.0.0';\n            }\n");
        out.push_str("            if (\\version_compare($version, $upper, '>=')) {\n                return false;\n            }\n");
        out.push_str("            continue;\n        }\n");
        out.push_str("        if (!\\version_compare($version, $target, $op)) {\n            return false;\n        }\n");
        out.push_str("    }\n    return true;\n}\n\n");
        out
    }

    fn gen_block_json(&self, b: &WBlock) -> String {
        fn esc(s: &str) -> String {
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
        fn lit_json(v: &LitVal) -> String {
            match v {
                LitVal::Int(i) => i.to_string(),
                LitVal::Str(s) => esc(s),
                LitVal::Bool(b) => b.to_string(),
                LitVal::Null => "null".to_string(),
            }
        }
        let mut out = String::new();
        out.push_str("{\n");
        out.push_str("  \"apiVersion\": 3,\n");
        out.push_str(&format!("  \"name\": {},\n", esc(&b.name)));
        out.push_str(&format!("  \"title\": {},\n", esc(b.title.as_deref().unwrap_or(&b.name))));
        if let Some(c) = &b.category {
            out.push_str(&format!("  \"category\": {},\n", esc(c)));
        }
        out.push_str("  \"attributes\": {");
        if b.attributes.is_empty() {
            out.push_str("},\n");
        } else {
            out.push('\n');
            for (i, a) in b.attributes.iter().enumerate() {
                out.push_str(&format!("    {}: {{ \"type\": {}", esc(&a.name), esc(block_attr_type(&a.ty))));
                if let Some(def) = &a.default {
                    out.push_str(&format!(", \"default\": {}", lit_json(def)));
                }
                out.push_str(" }");
                if i + 1 < b.attributes.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str("  },\n");
        }
        if b.edit.is_some() {
            out.push_str(&format!("  \"editorScript\": \"file:./{}.js\",\n", block_asset_stem(&b.name)));
        }
        out.push_str(&format!("  \"textdomain\": {}\n", esc(&self.slug)));
        out.push_str("}\n");
        out
    }

    fn gen_bootstrap(&self, program: &WpirProgram) -> String {
        let mut out = String::new();
        out.push_str("<?php\n/*\n");
        out.push_str(&format!("Plugin Name: {}\n", self.plugin_name));
        out.push_str(&format!("Version: {}\n", self.version));
        out.push_str(&format!("Requires PHP: {}\n", self.php_req));
        out.push_str(&format!("Requires at least: {}\n", self.wp_req));
        let header_slugs: Vec<&str> = self
            .requires_plugins
            .iter()
            .map(|(slug, _)| slug.as_str())
            .filter(|slug| !slug.contains('/') && slug_is_valid(slug))
            .collect();
        if !header_slugs.is_empty() {
            out.push_str(&format!("Requires Plugins: {}\n", header_slugs.join(", ")));
        }
        out.push_str("*/\ndeclare(strict_types=1);\n\n");
        out.push_str("require_once __DIR__ . '/wpx/vendor/Result.php';\n");
        out.push_str("require_once __DIR__ . '/wpx/vendor/Decimal.php';\n");
        out.push_str("require_once __DIR__ . '/wpx/vendor/Util.php';\n");
        out.push_str("require_once __DIR__ . '/wpx/vendor/Query.php';\n");
        if let Some(text) = &self.admin_footer_text {
            out.push_str(&format!("\\add_filter('admin_footer_text', static fn(): string => '{}');\n", escape_sq(text)));
        }
        if let Some(version) = &self.admin_footer_version {
            out.push_str(&format!("\\add_filter('update_footer', static fn(): string => '{}');\n", escape_sq(version)));
        }
        if self.vendor_autoload {
            out.push_str("if (\\file_exists(__DIR__ . '/vendor/autoload.php')) { require_once __DIR__ . '/vendor/autoload.php'; }\n");
        }
        for m in &program.modules {
            let ns = self.ns_of_package(&m.package_id);
            out.push_str(&format!("require_once __DIR__ . '/src/{}/{}.php';\n", ns, sanitize_path(&m.path)));
        }
        out.push('\n');
        out.push_str(&self.gen_requirement_helpers());
        out.push_str("function __wpx_requirement_missing(): string\n{\n");
        if self.requires_plugins.is_empty() {
            out.push_str("    return '';\n");
        } else {
            out.push_str("    if (!\\function_exists('get_plugins')) {\n");
            out.push_str("        require_once ABSPATH . 'wp-admin/includes/plugin.php';\n");
            out.push_str("    }\n");
            out.push_str("    $active = \\array_merge(\n");
            out.push_str("        (array) \\get_option('active_plugins', []),\n");
            out.push_str("        \\array_keys((array) \\get_option('active_sitewide_plugins', []))\n");
            out.push_str("    );\n");
            out.push_str("    $installed = \\get_plugins();\n");
            out.push_str("    $required = [\n");
            for (slug, constraint) in &self.requires_plugins {
                out.push_str(&format!("        '{}' => '{}',\n", escape_sq(slug), escape_sq(constraint)));
            }
            out.push_str("    ];\n");
            out.push_str("    foreach ($required as $slug => $constraint) {\n");
            out.push_str("        $file = __wpx_find_plugin($slug, $installed);\n");
            out.push_str("        if ($file === null) {\n");
            out.push_str("            return \\sprintf('Required plugin \"%s\" (%s) is not installed.', $slug, $constraint);\n");
            out.push_str("        }\n");
            out.push_str("        if (!\\in_array($file, $active, true)) {\n");
            out.push_str("            return \\sprintf('Required plugin \"%s\" (%s) is inactive.', $slug, $constraint);\n");
            out.push_str("        }\n");
            out.push_str("        $version = (string) ($installed[$file]['Version'] ?? '');\n");
            out.push_str("        if (!__wpx_version_satisfies($version, $constraint)) {\n");
            out.push_str("            return \\sprintf('Required plugin \"%s\" version %s does not satisfy %s.', $slug, $version === '' ? 'unknown' : $version, $constraint);\n");
            out.push_str("        }\n");
            out.push_str("    }\n");
            out.push_str("    return '';\n");
        }
        out.push_str("}\n\n");
        out.push_str("function __wpx_load_registrations(): void\n{\n");
        out.push_str("    $missing = __wpx_requirement_missing();\n");
        out.push_str("    if ($missing !== '') {\n");
        out.push_str("        \\add_action('admin_notices', static function () use ($missing): void {\n");
        out.push_str("            echo '<div class=\"notice notice-warning\"><p>' . \\esc_html($missing) . '</p></div>';\n");
        out.push_str("        });\n        return;\n    }\n");
        for m in &program.modules {
            let ns = self.ns_of_package(&m.package_id);
            for d in &m.decls {
                match d {
                    WDecl::Hook(h) => {
                        let priority = h.priority.unwrap_or(10);
                        out.push_str(&format!("    \\add_action('{}', '\\\\{}\\{}', {}, {});\n", h.name, ns, php_ident(&format!("__wpx_hook_{}", h.name)), priority, h.params.len()));
                    }
                    WDecl::Filter(f) => {
                        let priority = f.priority.unwrap_or(10);
                        out.push_str(&format!("    \\add_filter('{}', '\\\\{}\\{}', {}, {});\n", f.name, ns, php_ident(&format!("__wpx_filter_{}", f.name)), priority, f.params.len()));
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
            for d in &m.decls {
                if let WDecl::Taxonomy(t) = d {
                    let targets: Vec<String> = t.post_types.iter().map(|p| format!("'{}'", escape_sq(p))).collect();
                    out.push_str(&format!("    \\register_taxonomy('{}', [{}], [", escape_sq(&t.slug), targets.join(", ")));
                    if let Some(v) = &t.label { out.push_str(&format!("'label' => '{}', ", escape_sq(v))); }
                    if let Some(v) = t.public_flag { out.push_str(&format!("'public' => {}, ", php_bool(v))); }
                    if let Some(v) = t.hierarchical { out.push_str(&format!("'hierarchical' => {}, ", php_bool(v))); }
                    if let Some(v) = t.show_ui { out.push_str(&format!("'show_ui' => {}, ", php_bool(v))); }
                    if let Some(v) = t.show_in_rest { out.push_str(&format!("'show_in_rest' => {}, ", php_bool(v))); }
                    if let Some(v) = &t.rest_base { out.push_str(&format!("'rest_base' => '{}', ", escape_sq(v))); }
                    out.push_str("]);\n");
                }
            }
        }
        for m in &program.modules {
            let ns = self.ns_of_package(&m.package_id);
            for d in &m.decls {
                if let WDecl::Block(b) = d {
                    let render_fn = format!("__wpx_block_{}", slugify_fn(&b.name));
                    out.push_str(&format!("    \\register_block_type(__DIR__ . '/assets/blocks/{}', [\n", block_asset_stem(&b.name)));
                    out.push_str(&format!("        'render_callback' => '\\{}\\{}',\n", ns, php_ident(&render_fn)));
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
        out.push_str("    $missing = __wpx_requirement_missing();\n");
        out.push_str("    if ($missing !== '') {\n");
        out.push_str("        \\deactivate_plugins(\\plugin_basename(__FILE__));\n");
        out.push_str("        \\wp_die(\\esc_html($missing), 'Plugin activation failed', ['back_link' => true]);\n");
        out.push_str("    }\n");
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
        out.push_str("}\n\n");

        // Uninstall lifecycle (05 §3/§10.2, D-164): the root header's
        // `drop_on_uninstall` governs table models build-wide (D-48);
        // post_meta content is WordPress content and is never deleted.
        out.push_str("\\register_uninstall_hook(__FILE__, '__wpx_uninstall');\n\n");
        out.push_str("function __wpx_uninstall(): void\n{\n");
        if self.drop_on_uninstall {
            out.push_str("    global $wpdb;\n");
            for m in &program.modules {
                for d in &m.decls {
                    if let WDecl::Model(mm) = d {
                        if mm.storage == StorageKind::Table {
                            if let Some(table) = &mm.table {
                                out.push_str(&format!("    $wpdb->query(\"DROP TABLE IF EXISTS {{$wpdb->prefix}}{}\");\n", escape_sq(table)));
                            }
                        }
                    }
                }
            }
        } else {
            out.push_str("    // wpx: drop_on_uninstall is false; tables are retained.\n");
        }
        if program.modules.iter().flat_map(|m| &m.decls).any(|d| matches!(d, WDecl::Model(mm) if mm.storage == StorageKind::PostMeta)) {
            out.push_str("    // wpx: post_meta posts/meta are retained on uninstall (D-164).\n");
        }
        out.push_str("}\n");

        // Asset enqueues (8.5/D-188): one hook per used context.
        for (ctx_name, hook) in [
            (GenAssetContext::Frontend, "wp_enqueue_scripts"),
            (GenAssetContext::Admin, "admin_enqueue_scripts"),
            (GenAssetContext::Editor, "enqueue_block_editor_assets"),
        ] {
            let ctx_assets: Vec<&GenAsset> = self.assets.iter().filter(|a| a.context == ctx_name).collect();
            if ctx_assets.is_empty() {
                continue;
            }
            let fname = match ctx_name {
                GenAssetContext::Frontend => "__wpx_enqueue_frontend",
                GenAssetContext::Admin => "__wpx_enqueue_admin",
                GenAssetContext::Editor => "__wpx_enqueue_editor",
            };
            out.push_str(&format!("function {}(): void\n{{\n", fname));
            for a in &ctx_assets {
                let deps = a.deps.iter().map(|d| format!("'{}'", escape_sq(d))).collect::<Vec<_>>().join(", ");
                if a.is_script {
                    out.push_str(&format!("    \\wp_enqueue_script('{}', \\plugins_url('{}', __FILE__), [{}], '{}', true);\n", escape_sq(&a.handle), escape_sq(&a.file), deps, escape_sq(&self.version)));
                } else {
                    out.push_str(&format!("    \\wp_enqueue_style('{}', \\plugins_url('{}', __FILE__), [{}], '{}');\n", escape_sq(&a.handle), escape_sq(&a.file), deps, escape_sq(&self.version)));
                }
            }
            out.push_str("}\n\n");
            out.push_str(&format!("\\add_action('{}', '{}');\n\n", hook, fname));
        }
        let key = slug_key(&self.slug);
        let mut out = out;
        for fname in ["__wpx_requirement_missing", "__wpx_find_plugin", "__wpx_version_satisfies", "__wpx_load_registrations", "__wpx_register_rest", "__wpx_register_init", "__wpx_register_admin", "__wpx_activate", "__wpx_dbdelta", "__wpx_uninstall", "__wpx_enqueue_frontend", "__wpx_enqueue_admin", "__wpx_enqueue_editor"] {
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
            WDecl::Taxonomy(t) => vec![format!("// wpx: taxonomy {} registered in bootstrap (span {})", t.slug, span_line(t.span))],
            WDecl::Endpoint(e) => self.gen_endpoint_fns(e, idx, ctx),
            WDecl::Hook(h) => vec![self.gen_hook_wrapper(h, ctx)],
            WDecl::Filter(f) => vec![self.gen_filter_wrapper(f, ctx)],
            WDecl::AdminPage(a) => vec![self.gen_admin_callback(a, ctx)],
            WDecl::Block(b) => vec![self.gen_block_render(b, ctx)],
            WDecl::Component(c) => {
                let as_fn = WFn {
                    name: wpx_wpir::wpir::component_fn_name(&c.name),
                    public: false,
                    params: c.params.clone(),
                    ret: Ty::Str,
                    body: c.body.clone(),
                    span: c.span,
                };
                vec![self.gen_function(&as_fn, ctx)]
            }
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

/// Filesystem stem for a block's JS asset. Keep in sync with
/// `wpx_gen_js::block_asset_stem` (D-179).
fn block_script_handle(plugin_slug: &str, block_name: &str) -> String {
    format!("{}-block-{}", plugin_slug, block_asset_stem(block_name))
}

fn block_asset_stem(block_name: &str) -> String {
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

fn decl_label_and_span(d: &WDecl) -> (String, wpx_ast::Span) {
    match d {
        WDecl::Fn(f) => (format!("fn {}", f.name), f.span),
        WDecl::Class(c) => (format!("class {}", c.name), c.span),
        WDecl::Model(m) => (format!("model {}", m.name), m.span),
        WDecl::PostType(p) => (format!("postType {}", p.name), p.span),
        WDecl::Taxonomy(t) => (format!("taxonomy {}", t.slug), t.span),
        WDecl::Endpoint(e) => (format!("endpoint {} {}", e.method, e.path), e.span),
        WDecl::Hook(h) => (format!("hook {}", h.name), h.span),
        WDecl::Filter(f) => (format!("filter {}", f.name), f.span),
        WDecl::AdminPage(a) => (format!("admin_page {}", a.slug), a.span),
        WDecl::Block(b) => (format!("block {}", b.name), b.span),
        WDecl::Component(c) => (format!("component {}", c.name), c.span),
        WDecl::Binding(b) => (format!("binding {}", b.name), b.span),
    }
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
        let (base_ty, nullable) = f.ty.strip_nullable();
        let col_type = match &base_ty {
            Ty::Int => {
                if f.primary {
                    pk = Some(f.name.clone());
                    "bigint(20) unsigned NOT NULL AUTO_INCREMENT".to_string()
                } else if nullable {
                    "bigint(20) NULL".to_string()
                } else {
                    "bigint(20) NOT NULL".to_string()
                }
            }
            Ty::Str | Ty::Email => if nullable { "longtext NULL".to_string() } else { "longtext NOT NULL".to_string() },
            Ty::Bool => if nullable { "tinyint(1) NULL".to_string() } else { "tinyint(1) NOT NULL".to_string() },
            Ty::DateTime => if nullable { "datetime NULL".to_string() } else { "datetime NOT NULL".to_string() },
            Ty::Decimal { scale } => {
                let inner_type = match scale {
                    Some(sv) => format!("decimal(20,{})", sv),
                    None => "decimal(20,6)".to_string(),
                };
                if nullable { format!("{} NULL", inner_type) } else { format!("{} NOT NULL", inner_type) }
            }
            _ => {
                if nullable { "longtext NULL".to_string() } else { "longtext NOT NULL".to_string() }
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
    let table = m.table.clone().unwrap_or_default();
    for f in &m.fields {
        if (f.index || f.unique) && !f.primary {
            let key_kind = if f.unique { "UNIQUE KEY" } else { "KEY" };
            let name = index_name(if f.unique { "uniq" } else { "idx" }, &table, &f.name);
            let stringy = matches!(&f.ty.strip_nullable().0, Ty::Str | Ty::Email);
            let target = if stringy && !f.unique { format!("`{}`(191)", f.name) } else { format!("`{}`", f.name) };
            sql.push_str(&format!(", {} `{}` ({})", key_kind, name, target));
        }
    }
    sql
}

fn index_name(prefix: &str, table: &str, field: &str) -> String {
    let base = format!("{}_{}_{}", prefix, table, field);
    if base.len() <= 64 {
        return base;
    }
    let digest = sha256_hex(base.as_bytes());
    format!("{}_{}", &base[..55], &digest[..8])
}

const SHA256_INIT: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = SHA256_INIT;
    let bit_len = (bytes.len() as u64).wrapping_mul(8);
    let mut data = bytes.to_vec();
    data.push(0x80);
    while data.len() % 64 != 56 {
        data.push(0);
    }
    data.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in data.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(SHA256_K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1);
            d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e); h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g); h[7] = h[7].wrapping_add(hh);
    }
    let mut out = String::with_capacity(64);
    for word in h { out.push_str(&format!("{:08x}", word)); }
    out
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
            // (cast ?? null) never triggers: (int)(null) === 0 in PHP.
            format!("({} === null ? null : {})", expr_code, cast)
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
        let set_fields: Vec<&WModelField> = m.fields.iter().filter(|f| !f.primary).collect();
        if set_fields.is_empty() {
            out.push(format!("        return \\{}\\WPX\\Result::success();", root));
        } else if set_fields.iter().any(|f| f.ty.is_nullable()) {
            // Dynamic SET list (10.1 L3 fix): wpdb binds null as 0/'', so
            // nullable fields are assigned NULL explicitly when null.
            out.push("        $__wpx_sets = []; $__wpx_params = [];".to_string());
            for f in &set_fields {
                if f.ty.is_nullable() {
                    out.push(format!("        if ($this->{} !== null) {{ $__wpx_sets[] = '`{}` = {}'; $__wpx_params[] = $this->{}; }} else {{ $__wpx_sets[] = '`{}` = NULL'; }}", f.name, f.name, Self::ph_placeholder(&f.ty), f.name, f.name));
                } else {
                    out.push(format!("        $__wpx_sets[] = '`{}` = {}'; $__wpx_params[] = $this->{};", f.name, Self::ph_placeholder(&f.ty), f.name));
                }
            }
            out.push(format!("        $__wpx_params[] = $this->{};", pk_name));
            out.push(format!("        $__wpx_ok = $wpdb->query($wpdb->prepare(\"UPDATE {{$wpdb->prefix}}{} SET \" . \\implode(', ', $__wpx_sets) . \" WHERE `{}` = %d\", ...$__wpx_params));", escape_sq(&table), pk_name));
            out.push(format!("        return $__wpx_ok === false ? \\{}\\WPX\\Result::failure('db_error', 'Database write failed.') : \\{}\\WPX\\Result::success();", root, root));
        } else {
            let set_parts: Vec<String> = set_fields.iter().map(|f| format!("`{}` = {}", f.name, Self::ph_placeholder(&f.ty))).collect();
            let set_vals: Vec<String> = set_fields.iter().map(|f| format!("$this->{}", f.name)).collect();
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
        if ins_fields.iter().any(|f| f.ty.is_nullable()) {
            // Dynamic column list (10.1 L3 fix): null-valued nullable
            // fields are omitted so the DB default (NULL) applies; wpdb
            // would otherwise bind null as 0/'' via placeholders.
            out.push("        $__wpx_cols = []; $__wpx_ph = []; $__wpx_params = [];".to_string());
            for f in &ins_fields {
                if f.ty.is_nullable() {
                    out.push(format!("        if ($__wpx_v['{}'] !== null) {{ $__wpx_cols[] = '`{}`'; $__wpx_ph[] = '{}'; $__wpx_params[] = $__wpx_v['{}']; }}", escape_sq(&f.name), f.name, Self::ph_placeholder(&f.ty), escape_sq(&f.name)));
                } else {
                    out.push(format!("        $__wpx_cols[] = '`{}`'; $__wpx_ph[] = '{}'; $__wpx_params[] = $__wpx_v['{}'];", f.name, Self::ph_placeholder(&f.ty), escape_sq(&f.name)));
                }
            }
            out.push(format!("        $__wpx_sql = \\implode(', ', $__wpx_cols) === '' ? \"INSERT INTO {{$wpdb->prefix}}{} () VALUES ()\" : \"INSERT INTO {{$wpdb->prefix}}{} (\" . \\implode(', ', $__wpx_cols) . \") VALUES (\" . \\implode(', ', $__wpx_ph) . \")\";", escape_sq(&table), escape_sq(&table)));
            out.push("        $__wpx_ok = $wpdb->query($wpdb->prepare($__wpx_sql, ...$__wpx_params));".to_string());
        } else if ins_fields.is_empty() {
            out.push(format!("        $__wpx_ok = $wpdb->query($wpdb->prepare(\"INSERT INTO {{$wpdb->prefix}}{} () VALUES ()\"));", escape_sq(&table)));
        } else {
            let ins_cols: Vec<String> = ins_fields.iter().map(|f| format!("`{}`", f.name)).collect();
            let ins_ph: Vec<String> = ins_fields.iter().map(|f| Self::ph_placeholder(&f.ty).to_string()).collect();
            let ins_vals: Vec<String> = ins_fields.iter().map(|f| format!("$__wpx_v['{}']", escape_sq(&f.name))).collect();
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
        // Select-projection rows bypass hydration; apply the same field
        // casts fromRow uses so typed values stay typed (10.1 L3 fix).
        {
            let cast_parts: Vec<String> = m
                .fields
                .iter()
                .map(|f| format!("'{}' => static fn($v) => {}", escape_sq(&f.name), self.cast_code(&f.ty, "$v")))
                .collect();
            out.push(format!("        $__wpx_casts = [{}];", cast_parts.join(", ")));
        }
        out.push("        if ($q->select !== null) { foreach ($rows as &$__wpx_r) { foreach ($__wpx_r as $__wpx_k => $__wpx_v) { if (isset($__wpx_casts[$__wpx_k])) { $__wpx_r[$__wpx_k] = $__wpx_casts[$__wpx_k]($__wpx_v); } } } unset($__wpx_r); return $rows; }".to_string());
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
            // 3.4 §5 nonce sources: request param(s), then the X-WP-Nonce
            // header. `form` without an action verifies against WP's default
            // action -1. Verification is side-effect-free (never check_*_referer).
            let (param_keys, action_code): (&[&str], String) = match csrf.kind.as_str() {
                "form" => (
                    &["_wpnonce"],
                    csrf.action.as_ref().map(|a| format!("'{}'", escape_sq(a))).unwrap_or_else(|| "-1".to_string()),
                ),
                "ajax" => (
                    &["_ajax_nonce", "_wpnonce"],
                    csrf.action.as_ref().map(|a| format!("'{}'", escape_sq(a))).unwrap_or_else(|| "-1".to_string()),
                ),
                "custom" => (
                    &["nonce"],
                    csrf.action.as_ref().map(|a| format!("'{}'", escape_sq(a))).unwrap_or_else(|| "-1".to_string()),
                ),
                _ => (&[], String::new()),
            };
            if !param_keys.is_empty() {
                lines.push("    // wpx: csrf check (side-effect-free verify)".to_string());
                lines.push(format!("    $__wpx_nonce = $__wpx_request->get_param('{}');", param_keys[0]));
                for extra in &param_keys[1..] {
                    lines.push(format!("    if (!\\is_string($__wpx_nonce)) {{ $__wpx_nonce = $__wpx_request->get_param('{}'); }}", extra));
                }
                lines.push("    if (!\\is_string($__wpx_nonce)) { $__wpx_nonce = $__wpx_request->get_header('X-WP-Nonce'); }".to_string());
                lines.push(format!("    if (!\\is_string($__wpx_nonce) || !\\wp_verify_nonce($__wpx_nonce, {})) {{ return new \\WP_Error('csrf_failed', 'CSRF check failed.', ['status' => 403]); }}", action_code));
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
        if let Some(def) = &p.default {
            lines.push(format!("    {} = {} === null ? {} : {};", var, raw, lit_php(def), conv));
            if !nullable {
                lines.push(format!("    if ({} === null) {{ return new \\WP_Error('invalid_param', 'Invalid parameter.', ['status' => 400]); }}", var));
            }
        } else if nullable {
            lines.push(format!("    {} = {} === null ? null : {};", var, raw, conv));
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
            WExprKind::RoundDecimal { arg, places } => {
                let (mut pre, acode) = self.gen_expr_with_pre(arg, ctx, indent);
                let (pre2, pcode) = self.gen_expr_with_pre(places, ctx, indent);
                pre.extend(pre2);
                (pre, format!("\\{}\\WPX\\Decimal::round({}, {})", self.root_ns, acode, pcode))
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
            WExprKind::Template(_) | WExprKind::Match { .. } | WExprKind::Block(_) | WExprKind::EarlyExit { .. } | WExprKind::Convert { .. } | WExprKind::RoundDecimal { .. } => {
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
            let (sql_code, params_code) = self.predicate_sql(pred, &plan.model, ctx);
            code.push_str(&format!("->where({}, {})", sql_code, params_code));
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

    /// Returns (SQL-fragment PHP code, bound-params PHP code).
    /// Static fragments are quoted literals with literal param arrays;
    /// nullable-value comparisons (Eq/Ne on a nullable field with a
    /// nullable-typed value) emit a runtime ternary choosing
    /// IS [NOT] NULL vs the placeholder form, with the params expression
    /// matching the chosen branch (wpdb would otherwise shift bindings).
    fn predicate_sql(&self, p: &WPredicate, model: &str, ctx: &mut Ctx) -> (String, String) {
        fn quoted(sql: &str) -> String {
            format!("\"{}\"", sql.replace('\\', "\\\\").replace('"', "\\\""))
        }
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
                let field_ty = self
                    .fields_by_type
                    .get(model)
                    .and_then(|fs| fs.iter().find(|(n, _, _)| n == field))
                    .map(|(_, t, _)| t.clone());
                let ph = field_ty
                    .as_ref()
                    .map(|t| Self::ph_placeholder(t))
                    .unwrap_or("%s");
                let vcode = self.gen_child(value, ctx);
                let field_nullable = field_ty.as_ref().is_some_and(|t| t.is_nullable());
                if field_nullable && value.ty.is_nullable() && matches!(op, BinOp::Eq | BinOp::Ne) {
                    let t = ctx.fresh("pv");
                    let null_sql = if *op == BinOp::Eq {
                        format!("`{field}` IS NULL")
                    } else {
                        format!("`{field}` IS NOT NULL")
                    };
                    let cmp_sql = format!("`{field}` {sql_op} {ph}");
                    let expr = format!(
                        "(({} = {}) === null ? {} : {})",
                        t, vcode, quoted(&null_sql), quoted(&cmp_sql)
                    );
                    let params = format!("({} === null ? [] : [{}])", t, t);
                    return (expr, params);
                }
                (quoted(&format!("`{}` {} {}", field, sql_op, ph)), format!("[{}]", vcode))
            }
            WPredicate::IsNull { field, negated } => {
                if *negated {
                    (quoted(&format!("`{}` IS NOT NULL", field)), "[]".to_string())
                } else {
                    (quoted(&format!("`{}` IS NULL", field)), "[]".to_string())
                }
            }
            WPredicate::And(xs) => {
                let mut sqls: Vec<String> = Vec::new();
                let mut param_codes: Vec<String> = Vec::new();
                for x in xs {
                    let (sc, pc) = self.predicate_sql(x, model, ctx);
                    sqls.push(sc);
                    param_codes.push(pc);
                }
                let params = if param_codes.len() == 1 {
                    param_codes.join(", ")
                } else {
                    format!("\\array_merge({})", param_codes.join(", "))
                };
                (format!("({})", sqls.join(" . \" AND \" . ")), params)
            }
            WPredicate::Or(xs) => {
                let mut sqls: Vec<String> = Vec::new();
                let mut param_codes: Vec<String> = Vec::new();
                for x in xs {
                    let (sc, pc) = self.predicate_sql(x, model, ctx);
                    sqls.push(sc);
                    param_codes.push(pc);
                }
                let params = if param_codes.len() == 1 {
                    param_codes.join(", ")
                } else {
                    format!("\\array_merge({})", param_codes.join(", "))
                };
                (format!("({})", sqls.join(" . \" OR \" . ")), params)
            }
            WPredicate::Expr(e) => (self.gen_child(e, ctx), "[]".to_string()),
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
                    lines.push(format!("{}{} .= '<table><tbody>';", indent, var));
                    lines.push(format!("{}foreach ({} as ${}) {{", indent, fetch_code, row_name));
                    lines.push(format!("{}    {} .= '<tr>';", indent, var));
                    self.gen_template_items(body, ctx, &format!("{}    ", indent), var, lines);
                    lines.push(format!("{}    {} .= '</tr>';", indent, var));
                    lines.push(format!("{}}}", indent));
                    lines.push(format!("{}{} .= '</tbody></table>';", indent, var));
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
