//! Language server (`wpx lsp`, Phase 9.4): diagnostics + completion over
//! stdio JSON-RPC. Dependency-free (hand-rolled JSON), matching the
//! project's no-crypto/no-zlib dependency posture.
//!
//! Diagnostics run the real pipeline (load → resolve → typed check) with
//! open-buffer contents overlaid on disk sources. Completion is
//! heuristic v1: keywords/declarations by default, lifecycle/type lists
//! after `:`, and model statics / `Order` / `escape` members after `.`.
//! Full-sync documents; file_id mapping on the resolve-error path is by
//! flattened package-file order (documented approximation).

use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use wpx_check::check_resolved_with_types;
use wpx_diagnostics::{Diagnostic, Severity};
use wpx_resolve::{resolve_project, PackageInput};

use crate::json::{parse_json, render_json, Json};

// ---------------------------------------------------------------------------
// Minimal JSON value + parser + serializer.



// ---------------------------------------------------------------------------
// Position conversion (byte offset <-> LSP line/UTF-16 character).

pub(crate) fn offset_to_line_col(source: &str, offset: usize) -> (u32, u32) {
    let upto = offset.min(source.len());
    let mut line = 0u32;
    let mut col16 = 0u32;
    for (idx, ch) in source.char_indices() {
        if idx >= upto {
            break;
        }
        if ch == '\n' {
            line += 1;
            col16 = 0;
        } else {
            col16 += ch.len_utf16() as u32;
        }
    }
    (line, col16)
}

fn line_col_to_offset(source: &str, line: u32, col16: u32) -> usize {
    let mut cur_line = 0u32;
    let mut col = 0u32;
    for (idx, ch) in source.char_indices() {
        if cur_line == line && col >= col16 {
            return idx;
        }
        if ch == '\n' {
            cur_line += 1;
            col = 0;
            if cur_line > line {
                return source.len();
            }
        } else {
            col += ch.len_utf16() as u32;
        }
        if cur_line == line && col >= col16 {
            // char_indices yields the *next* char start on the next iteration;
            // approximate by continuing until the condition above triggers.
            continue;
        }
    }
    source.len()
}

fn uri_to_path(uri: &str) -> PathBuf {
    let rest = uri.strip_prefix("file://").unwrap_or(uri);
    let decoded = rest.replace("%20", " ");
    PathBuf::from(decoded)
}

fn path_to_uri(path: &Path) -> String {
    format!("file://{}", path.display())
}

// ---------------------------------------------------------------------------
// Symbols for completion (scan-based, deterministic).

#[derive(Default, Clone)]
struct Symbols {
    models: HashMap<String, Vec<String>>, // model -> field names
    model_methods: HashMap<String, Vec<String>>, // model -> method names
    fns: Vec<String>,
    components: Vec<String>,
    types: Vec<String>,
}

fn scan_symbols(sources: &[String]) -> Symbols {
    let mut syms = Symbols::default();
    for src in sources {
        for line in src.lines() {
            let t = line.trim_start();
            let words: Vec<&str> = t.split_whitespace().collect();
            if words.len() >= 2 {
                match words[0] {
                    "model" if words[1].chars().next().is_some_and(|c| c.is_ascii_uppercase()) => {
                        syms.models.entry(words[1].to_string()).or_default();
                        if !syms.types.contains(&words[1].to_string()) {
                            syms.types.push(words[1].to_string());
                        }
                    }
                    "fn" | "pub" if words[0] == "fn" || words.get(1) == Some(&"fn") => {
                        let name = if words[0] == "fn" { words[1] } else { words[2] };
                        let name = name.trim_end_matches('(');
                        if !syms.fns.contains(&name.to_string()) {
                            syms.fns.push(name.to_string());
                        }
                    }
                    "component" => {
                        let name = words[1].trim_end_matches('(');
                        if !syms.components.contains(&name.to_string()) {
                            syms.components.push(name.to_string());
                        }
                    }
                    "class" if words[1].chars().next().is_some_and(|c| c.is_ascii_uppercase()) => {
                        if !syms.types.contains(&words[1].to_string()) {
                            syms.types.push(words[1].to_string());
                        }
                    }
                    _ => {}
                }
            }
            // Model fields: indented `name: Type` lines inside model blocks
            // are collected coarsely (any `ident:` line whose ident is not a
            // keyword is a candidate field of the most recent model).
            let _ = t;
        }
        // Field collection: track current model by scanning lines again.
        let mut current: Option<String> = None;
        for line in src.lines() {
            let t = line.trim_start();
            if let Some(rest) = t.strip_prefix("model ") {
                current = rest.split_whitespace().next().map(|s| s.to_string());
                continue;
            }
            if t == "}" {
                current = None;
                continue;
            }
            if let Some(model) = &current {
                if let Some(rest) = t.strip_prefix("fn ") {
                    let mname = rest.split('(').next().unwrap_or("").trim();
                    if !mname.is_empty() {
                        let methods = syms.model_methods.entry(model.clone()).or_default();
                        if !methods.contains(&mname.to_string()) {
                            methods.push(mname.to_string());
                        }
                    }
                }
                if let Some((name, _)) = t.split_once(':') {
                    let name = name.trim();
                    if !name.is_empty()
                        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                        && !matches!(name, "storage" | "table" | "post_type")
                    {
                        let fields = syms.models.entry(model.clone()).or_default();
                        if !fields.contains(&name.to_string()) {
                            fields.push(name.to_string());
                        }
                    }
                }
            }
        }
    }
    syms
}

const MODEL_STATICS: &[&str] = &["all", "find", "find_or_fail", "create", "lock"];
const KEYWORDS: &[&str] = &[
    "let", "const", "if", "else", "for", "in", "while", "break", "continue", "return", "match",
    "template", "unsafe", "transaction", "pub", "fn", "class", "model", "endpoint", "plugin",
    "header", "import", "as",
];
const DECL_STARTERS: &[&str] = &[
    "hook", "filter", "block", "component", "admin_page", "postType", "taxonomy",
];
const INTRINSICS: &[&str] = &[
    "input", "validated", "string", "int", "decimal", "datetime", "email", "success", "failure",
    "capability", "raw", "link", "use_state",
];
const PRIMITIVES: &[&str] = &["string", "int", "bool", "decimal", "datetime", "email", "void"];

fn completion_items(source: &str, offset: usize, syms: &Symbols, types: &std::collections::HashMap<wpx_ast::Span, wpx_check::Ty>) -> Vec<(String, u32)> {
    let upto = &source[..offset.min(source.len())];
    let line_start = upto.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line_prefix = &upto[line_start..];
    let mut items: Vec<(String, u32)> = Vec::new();
    let mut push = |label: &str, kind: u32, items: &mut Vec<(String, u32)>| {
        if !items.iter().any(|(l, _)| l == label) {
            items.push((label.to_string(), kind));
        }
    };

    // permission: -> public / capability
    if line_prefix.trim_end().ends_with(':') && line_prefix.contains("permission") {
        push("public", 14, &mut items);
        push("capability(\"\")", 3, &mut items);
        return items;
    }

    // Member access: word before trailing '.'
    if let Some(dot) = line_prefix.rfind('.') {
        let head = line_prefix[..dot].trim_end();
        let word: String = head.chars().rev().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>().chars().rev().collect();
        match word.as_str() {
            "Order" => {
                push("asc", 14, &mut items);
                push("desc", 14, &mut items);
                return items;
            }
            "escape" => {
                push("html", 3, &mut items);
                push("url", 3, &mut items);
                push("html_post", 3, &mut items);
                return items;
            }
            other if syms.models.contains_key(other) => {
                for s in MODEL_STATICS {
                    push(s, 3, &mut items);
                }
                return items;
            }
            _ => {
                // Instance member completion via checker types: find the
                // ident expr ending exactly at the dot.
                let dot_offset = line_start + dot;
                for (span, ty) in types.iter() {
                    if span.end as usize == dot_offset {
                        if let wpx_check::Ty::Instance(type_name) = ty {
                            if let Some(fields) = syms.models.get(type_name) {
                                for f in fields {
                                    push(f, 5, &mut items);
                                }
                            }
                            if let Some(methods) = syms.model_methods.get(type_name) {
                                for mname in methods {
                                    push(mname, 3, &mut items);
                                }
                            }
                            if !items.is_empty() {
                                return items;
                            }
                        }
                    }
                }
            }
        }
    }

    // Type position heuristic: ':' followed by partial word at cursor.
    let after_colon = line_prefix.rfind(':').map(|i| &line_prefix[i + 1..]);
    if let Some(rest) = after_colon {
        let rest = rest.trim_start();
        if rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !rest.is_empty() {
            // Only offer types when the partial doesn't look like a value
            // expression start (contains no space after the colon word).
            let looks_like_type = rest.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                || PRIMITIVES.iter().any(|p| p.starts_with(rest));
            if looks_like_type {
                for p in PRIMITIVES {
                    push(p, 25, &mut items);
                }
                for t in &syms.types {
                    push(t, 25, &mut items);
                }
                return items;
            }
        }
    }

    for kw in KEYWORDS {
        push(kw, 14, &mut items);
    }
    for kw in DECL_STARTERS {
        push(kw, 14, &mut items);
    }
    for f in INTRINSICS {
        push(f, 3, &mut items);
    }
    for f in &syms.fns {
        push(f, 3, &mut items);
    }
    for c in &syms.components {
        push(c, 3, &mut items);
    }
    for m in syms.models.keys() {
        push(m, 7, &mut items);
    }
    items
}

// ---------------------------------------------------------------------------

struct Server {
    docs: HashMap<String, String>,
    root: Option<PathBuf>,
    shutdown: bool,
    reported: HashSet<String>,
    symbols: Symbols,
    /// Types from the last recompute (span -> Ty), for member completion.
    last_types: std::collections::HashMap<wpx_ast::Span, wpx_check::Ty>,
}

impl Server {
    fn new() -> Self {
        Server {
            docs: HashMap::new(),
            root: None,
            shutdown: false,
            reported: HashSet::new(),
            symbols: Symbols::default(),
            last_types: std::collections::HashMap::new(),
        }
    }

    fn project_packages(&mut self, root: &Path) -> Option<(String, Vec<PackageInput>, Vec<Diagnostic>)> {
        let project = match crate::project::Project::load_with(root, true) {
            Ok(p) => p,
            Err(diags) => return Some((String::new(), Vec::new(), diags)),
        };
        let mut packages = project.packages.clone();
        // Overlay open buffers by matching file paths under root.
        for pkg in &mut packages {
            for file in &mut pkg.files {
                let disk_path = root.join(&file.path);
                let uri = path_to_uri(&disk_path);
                if let Some(text) = self.docs.get(&uri) {
                    file.source = text.clone();
                }
            }
        }
        // Refresh symbols from (possibly overlaid) sources.
        let sources: Vec<String> = packages.iter().flat_map(|p| p.files.iter().map(|f| f.source.clone())).collect();
        self.symbols = scan_symbols(&sources);
        let diags = project.diagnostics.clone();
        Some((project.app_package_id.clone(), packages, diags))
    }

    fn recompute(&mut self, out: &mut dyn Write) {
        let root = self.root.clone().or_else(|| {
            self.docs.keys().next().map(|uri| uri_to_path(uri).parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("/")))
        });
        let Some(root) = root else { return };

        let mut by_uri: HashMap<String, Vec<Json>> = HashMap::new();
        let mut push_diag = |by_uri: &mut HashMap<String, Vec<Json>>, uri: String, item: Json| {
            by_uri.entry(uri).or_default().push(item);
        };

        let has_manifest = root.join("wpx.toml").is_file();
        let (mut resolved_files, diagnostics) = if has_manifest {
            match self.project_packages(&root) {
                Some((app_id, packages, load_diags)) => {
                    if packages.is_empty() {
                        // Load failed; attribute diagnostics to the first open doc.
                        let files: Vec<(String, String)> = self.docs.iter().map(|(u, t)| (u.clone(), t.clone())).collect();
                        (files, load_diags)
                    } else {
                        match resolve_project(&app_id, &packages) {
                            Ok(resolved) => {
                                let files: Vec<(String, String)> = resolved
                                    .files
                                    .iter()
                                    .map(|f| {
                                        let text = packages
                                            .iter()
                                            .flat_map(|p| p.files.iter())
                                            .find(|sf| sf.path == f.path)
                                            .map(|sf| sf.source.clone())
                                            .unwrap_or_default();
                                        (path_to_uri(&root.join(&f.path)), text)
                                    })
                                    .collect();
                                let (mut ds, types) = check_resolved_with_types(&resolved);
                                self.last_types = types;
                                ds.extend(load_diags);
                                (files, ds)
                            }
                            Err(ds) => {
                                // Resolve failed: approximate file_id mapping by
                                // flattened package-file order (documented v1 limit).
                                let files: Vec<(String, String)> = packages
                                    .iter()
                                    .flat_map(|p| {
                                        p.files.iter().map(|f| {
                                            (path_to_uri(&root.join(&f.path)), f.source.clone())
                                        })
                                    })
                                    .collect();
                                (files, ds)
                            }
                        }
                    }
                }
                None => (Vec::new(), Vec::new()),
            }
        } else {
            // Single-file mode: each open doc checked on its own.
            let mut all = Vec::new();
            let mut files = Vec::new();
            for (uri, text) in &self.docs {
                let name = uri_to_path(uri).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "main.wpx".to_string());
                let pkgs = vec![PackageInput {
                    id: "app".to_string(),
                    slug: "app".to_string(),
                    kind: wpx_resolve::PackageKind::App,
                    entry: name.clone(),
                    files: vec![wpx_resolve::SourceFile { path: name, source: text.clone() }],
                    strict_capabilities: false,
                }];
                files.push((uri.clone(), text.clone()));
                match resolve_project("app", &pkgs) {
                    Ok(resolved) => {
                        let (ds, types) = check_resolved_with_types(&resolved);
                        self.last_types = types;
                        all.extend(ds);
                    }
                    Err(ds) => all.extend(ds),
                }
            }
            // Refresh symbols from open docs.
            let sources: Vec<String> = self.docs.values().cloned().collect();
            self.symbols = scan_symbols(&sources);
            (files, all)
        };

        for d in &diagnostics {
            let Some(span) = d.spans.first().copied() else { continue };
            let idx = span.file_id as usize;
            let Some((uri, source)) = resolved_files.get(idx).or_else(|| resolved_files.first()) else { continue };
            let (sl, sc) = offset_to_line_col(source, span.start as usize);
            let (el, ec) = offset_to_line_col(source, span.end.max(span.start) as usize);
            let severity = match d.severity {
                Severity::Error => 1,
                Severity::Warning => 2,
            };
            let item = Json::Obj(vec![
                ("range".to_string(), Json::Obj(vec![
                    ("start".to_string(), Json::Obj(vec![("line".to_string(), Json::Num(sl as f64)), ("character".to_string(), Json::Num(sc as f64))])),
                    ("end".to_string(), Json::Obj(vec![("line".to_string(), Json::Num(el as f64)), ("character".to_string(), Json::Num(ec as f64))])),
                ])),
                ("severity".to_string(), Json::Num(severity as f64)),
                ("code".to_string(), Json::Str(d.code.clone())),
                ("source".to_string(), Json::Str("wpx".to_string())),
                ("message".to_string(), Json::Str(d.message.clone())),
            ]);
            push_diag(&mut by_uri, uri.clone(), item);
        }

        // Publish for affected uris + clear previously reported clean ones.
        let mut all_uris: HashSet<String> = self.reported.iter().cloned().collect();
        all_uris.extend(by_uri.keys().cloned());
        for uri in all_uris {
            let items = by_uri.remove(&uri).unwrap_or_default();
            self.reported.insert(uri.clone());
            let msg = Json::Obj(vec![
                ("jsonrpc".to_string(), Json::Str("2.0".to_string())),
                ("method".to_string(), Json::Str("textDocument/publishDiagnostics".to_string())),
                ("params".to_string(), Json::Obj(vec![
                    ("uri".to_string(), Json::Str(uri)),
                    ("diagnostics".to_string(), Json::Arr(items)),
                ])),
            ]);
            send(out, &msg);
        }
    }

    fn handle(&mut self, msg: &Json, out: &mut dyn Write) -> Option<i32> {
        let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("").to_string();
        let id = msg.get("id").cloned();
        let params = msg.get("params").cloned().unwrap_or(Json::Obj(vec![]));
        let respond = |out: &mut dyn Write, id: &Json, result: Json| {
            send(out, &Json::Obj(vec![
                ("jsonrpc".to_string(), Json::Str("2.0".to_string())),
                ("id".to_string(), id.clone()),
                ("result".to_string(), result),
            ]));
        };
        let respond_err = |out: &mut dyn Write, id: &Json, code: i32, message: &str| {
            send(out, &Json::Obj(vec![
                ("jsonrpc".to_string(), Json::Str("2.0".to_string())),
                ("id".to_string(), id.clone()),
                ("error".to_string(), Json::Obj(vec![
                    ("code".to_string(), Json::Num(code as f64)),
                    ("message".to_string(), Json::Str(message.to_string())),
                ])),
            ]));
        };

        match method.as_str() {
            "initialize" => {
                if let Some(root_uri) = params.get("rootUri").and_then(|r| r.as_str()) {
                    self.root = Some(uri_to_path(root_uri));
                } else if let Some(folders) = params.get("workspaceFolders") {
                    if let Json::Arr(items) = folders {
                        if let Some(first) = items.first().and_then(|f| f.get("uri")).and_then(|u| u.as_str()) {
                            self.root = Some(uri_to_path(first));
                        }
                    }
                }
                if let Some(id) = &id {
                    respond(out, id, Json::Obj(vec![
                        ("capabilities".to_string(), Json::Obj(vec![
                            ("textDocumentSync".to_string(), Json::Num(1.0)),
                            ("completionProvider".to_string(), Json::Obj(vec![
                                ("triggerCharacters".to_string(), Json::Arr(vec![
                                    Json::Str(".".to_string()),
                                    Json::Str(":".to_string()),
                                ])),
                            ])),
                        ])),
                        ("serverInfo".to_string(), Json::Obj(vec![
                            ("name".to_string(), Json::Str("wpx-lsp".to_string())),
                            ("version".to_string(), Json::Str(env!("CARGO_PKG_VERSION").to_string())),
                        ])),
                    ]));
                }
            }
            "initialized" => {}
            "shutdown" => {
                self.shutdown = true;
                if let Some(id) = &id {
                    respond(out, id, Json::Null);
                }
            }
            "exit" => return Some(if self.shutdown { 0 } else { 1 }),
            "textDocument/didOpen" => {
                if let Some(doc) = params.get("textDocument") {
                    if let (Some(uri), Some(text)) = (doc.get("uri").and_then(|u| u.as_str()), doc.get("text").and_then(|t| t.as_str())) {
                        self.docs.insert(uri.to_string(), text.to_string());
                    }
                }
                self.recompute(out);
            }
            "textDocument/didChange" => {
                if let Some(td) = params.get("textDocument") {
                    if let Some(uri) = td.get("uri").and_then(|u| u.as_str()) {
                        if let Some(Json::Arr(changes)) = params.get("contentChanges") {
                            if let Some(last) = changes.last() {
                                if let Some(text) = last.get("text").and_then(|t| t.as_str()) {
                                    self.docs.insert(uri.to_string(), text.to_string());
                                }
                            }
                        }
                    }
                }
                self.recompute(out);
            }
            "textDocument/didClose" => {
                if let Some(td) = params.get("textDocument") {
                    if let Some(uri) = td.get("uri").and_then(|u| u.as_str()) {
                        self.docs.remove(uri);
                        self.reported.remove(uri);
                        send(out, &Json::Obj(vec![
                            ("jsonrpc".to_string(), Json::Str("2.0".to_string())),
                            ("method".to_string(), Json::Str("textDocument/publishDiagnostics".to_string())),
                            ("params".to_string(), Json::Obj(vec![
                                ("uri".to_string(), Json::Str(uri.to_string())),
                                ("diagnostics".to_string(), Json::Arr(vec![])),
                            ])),
                        ]));
                    }
                }
                self.recompute(out);
            }
            "textDocument/completion" => {
                let Some(id) = &id else { return None };
                let uri = params.get("textDocument").and_then(|t| t.get("uri")).and_then(|u| u.as_str()).unwrap_or("").to_string();
                let pos = params.get("position");
                let (line, character) = match pos {
                    Some(p) => (
                        p.get("line").and_then(|v| v.as_f64()).unwrap_or(0.0) as u32,
                        p.get("character").and_then(|v| v.as_f64()).unwrap_or(0.0) as u32,
                    ),
                    None => (0, 0),
                };
                let (items, is_incomplete) = match self.docs.get(&uri) {
                    Some(source) => {
                        let offset = line_col_to_offset(source, line, character);
                        // Refresh symbols from current docs if needed.
                        if self.symbols.models.is_empty() && self.symbols.fns.is_empty() {
                            let sources: Vec<String> = self.docs.values().cloned().collect();
                            self.symbols = scan_symbols(&sources);
                        }
                        let raw = completion_items(source, offset, &self.symbols, &self.last_types);
                        let items: Vec<Json> = raw
                            .iter()
                            .map(|(label, kind)| {
                                Json::Obj(vec![
                                    ("label".to_string(), Json::Str(label.clone())),
                                    ("kind".to_string(), Json::Num(*kind as f64)),
                                ])
                            })
                            .collect();
                        (items, false)
                    }
                    None => (Vec::new(), false),
                };
                respond(out, id, Json::Obj(vec![
                    ("isIncomplete".to_string(), Json::Bool(is_incomplete)),
                    ("items".to_string(), Json::Arr(items)),
                ]));
            }
            other => {
                if let Some(id) = &id {
                    respond_err(out, id, -32601, &format!("method not found: {other}"));
                }
            }
        }
        None
    }
}

fn send(out: &mut dyn Write, msg: &Json) {
    let body = render_json(msg);
    let _ = write!(out, "Content-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = out.flush();
}

fn read_message(reader: &mut impl BufRead) -> Option<String> {
    let mut content_length: usize = 0;
    let mut saw_header = false;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).ok()?;
        if n == 0 {
            return None;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if saw_header {
                break;
            }
            continue;
        }
        saw_header = true;
        if let Some(rest) = trimmed.to_ascii_lowercase().strip_prefix("content-length:") {
            content_length = rest.trim().parse().ok()?;
        }
    }
    if content_length == 0 {
        return None;
    }
    let mut buf = vec![0u8; content_length];
    reader.read_exact(&mut buf).ok()?;
    String::from_utf8(buf).ok()
}

/// Run the LSP server over stdio until `exit`. Returns the process exit code.
pub fn run_stdio() -> i32 {
    let mut server = Server::new();
    let stdin = io::stdin();
    let mut reader = BufReader::new(stdin.lock());
    let mut stdout = io::stdout().lock();
    while let Some(text) = read_message(&mut reader) {
        let Some(msg) = parse_json(&text) else { continue };
        if let Some(code) = server.handle(&msg, &mut stdout) {
            return code;
        }
    }
    if server.shutdown { 0 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_round_trip() {
        let v = parse_json(r#"{"a":[1,2.5,true,null,"x\n"],"b":{"c":"d"}}"#).unwrap();
        assert_eq!(v.get("b").unwrap().get("c").unwrap().as_str(), Some("d"));
        let rendered = render_json(&v);
        let again = parse_json(&rendered).unwrap();
        assert_eq!(v, again);
    }

    #[test]
    fn line_col_conversion() {
        let src = "ab\ncdef\ngh";
        assert_eq!(offset_to_line_col(src, 0), (0, 0));
        assert_eq!(offset_to_line_col(src, 4), (1, 1));
        assert_eq!(offset_to_line_col(src, 8), (2, 0));
        assert_eq!(line_col_to_offset(src, 1, 2), 5);
        assert_eq!(line_col_to_offset(src, 0, 1), 1);
    }

    #[test]
    fn completion_contexts() {
        let syms = Symbols {
            models: [("Student".to_string(), vec!["name".to_string()])].into_iter().collect(),
            model_methods: HashMap::new(),
            fns: vec!["helper".to_string()],
            components: vec!["badge".to_string()],
            types: vec!["Student".to_string()],
        };
        // permission: context
        let src = "endpoint GET \"/x\" {\n    permission: ";
        let items = completion_items(src, src.len(), &syms, &std::collections::HashMap::new());
        assert!(items.iter().any(|(l, _)| l == "public"), "{items:?}");
        // Model. context
        let src = "let x = Student.";
        let items = completion_items(src, src.len(), &syms, &std::collections::HashMap::new());
        assert!(items.iter().any(|(l, _)| l == "find_or_fail"), "{items:?}");
        // Order. context
        let src = "Order.";
        let items = completion_items(src, src.len(), &syms, &std::collections::HashMap::new());
        assert!(items.iter().any(|(l, _)| l == "desc"), "{items:?}");
        // Instance member completion via checker types.
        let mut types = std::collections::HashMap::new();
        types.insert(
            wpx_ast::Span::new(0, 8, 15),
            wpx_check::Ty::Instance("Student".to_string()),
        );
        let mut syms2 = syms.clone();
        syms2
            .model_methods
            .insert("Student".to_string(), vec!["greet".to_string()]);
        let src = "let y = student.";
        let items = completion_items(src, src.len(), &syms2, &types);
        assert!(items.iter().any(|(l, _)| l == "name"), "field completion: {items:?}");
        assert!(items.iter().any(|(l, _)| l == "greet"), "method completion: {items:?}");
        // Default: keywords + fns
        let src = "fn f() { let x = ";
        let items = completion_items(src, src.len(), &syms, &std::collections::HashMap::new());
        assert!(items.iter().any(|(l, _)| l == "helper"), "{items:?}");
        assert!(items.iter().any(|(l, _)| l == "return"), "{items:?}");
    }
}
