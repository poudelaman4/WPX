//! Source-map materialization (Phase 9.5): turns the generation-time
//! line maps (`GeneratedArtifact.line_maps`, decl granularity) into
//! - `wpx/sourcemap.json` — the WPX index consumed by `wpx map`;
//! - per-file standard v3 source maps (`<file>.php.map`, VLQ mappings +
//!   `sourcesContent`) for debuggers with source-map support.

use std::collections::BTreeMap;
use std::path::{Component, Path};

use wpx_ast::CompilationUnit;
use wpx_gen_php::{GeneratedArtifact, GenFile};
use wpx_resolve::{PackageInput, ResolvedProject};

use crate::json::{render_json, Json};
use crate::lsp::offset_to_line_col;

fn vlq_encode(value: i32) -> String {
    const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut v = (value.unsigned_abs() << 1) | u32::from(value < 0);
    let mut out = String::new();
    loop {
        let mut digit = (v & 0x1f) as u8;
        v >>= 5;
        if v > 0 {
            digit |= 0x20;
        }
        out.push(B64[digit as usize] as char);
        if v == 0 {
            break;
        }
    }
    out
}

/// Relative path from `from_dir` (project-relative components) to `to`
/// (project-relative components), using `/` separators.
fn rel_components(from_dir: &[String], to: &[String]) -> String {
    let mut common = 0;
    while common < from_dir.len() && common < to.len() && from_dir[common] == to[common] {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in common..from_dir.len() {
        parts.push("..".to_string());
    }
    parts.extend(to[common..].iter().cloned());
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

fn path_components(p: &Path) -> Vec<String> {
    p.components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().to_string()),
            _ => None,
        })
        .collect()
}

/// Append `wpx/sourcemap.json` and per-file `.php.map` artifacts.
/// `output` is the manifest output dir name (default `dist`).
pub fn build_maps(artifact: &mut GeneratedArtifact, resolved: &ResolvedProject, packages: &[PackageInput], output: &str) {
    if artifact.line_maps.is_empty() && artifact.js_line_maps.is_empty() {
        return;
    }
    // file_id -> (display path, source text)
    let mut by_id: BTreeMap<u32, (String, String)> = BTreeMap::new();
    for f in &resolved.files {
        let file_id = match &f.unit {
            CompilationUnit::App(a) => a.span.file_id,
            CompilationUnit::Module(m) => m.span.file_id,
        };
        let source = packages
            .iter()
            .find(|p| p.id == f.package_id)
            .and_then(|p| p.files.iter().find(|sf| sf.path == f.path))
            .map(|sf| sf.source.clone())
            .unwrap_or_default();
        by_id.insert(file_id, (f.path.clone(), source));
    }

    // Index JSON: {version:1, files:{genpath:[{line,file,start,end,decl}]}}
    let mut index_files: Vec<(String, Json)> = Vec::new();
    let mut gen_paths: Vec<String> = artifact
        .line_maps
        .keys()
        .chain(artifact.js_line_maps.keys())
        .cloned()
        .collect();
    gen_paths.sort();
    for gen_path in &gen_paths {
        let entries = artifact
            .line_maps
            .get(gen_path)
            .or_else(|| artifact.js_line_maps.get(gen_path))
            .unwrap();
        let mut items: Vec<Json> = Vec::new();
        for e in entries {
            let (file, _) = by_id.get(&e.file_id).cloned().unwrap_or_default();
            items.push(Json::Obj(vec![
                ("line".to_string(), Json::Num(e.gen_line as f64)),
                ("file".to_string(), Json::Str(file)),
                ("start".to_string(), Json::Num(e.start as f64)),
                ("end".to_string(), Json::Num(e.end as f64)),
                ("decl".to_string(), Json::Str(e.decl.clone())),
            ]));
        }
        index_files.push((gen_path.clone(), Json::Arr(items)));
    }
    let index = Json::Obj(vec![
        ("version".to_string(), Json::Num(1.0)),
        ("files".to_string(), Json::Obj(index_files)),
    ]);
    artifact.files.push(GenFile {
        path: "wpx/sourcemap.json".to_string(),
        contents: render_json(&index),
    });

    // Standard v3 maps per generated file (PHP and JS).
    for gen_path in &gen_paths {
        let entries = artifact
            .line_maps
            .get(gen_path)
            .or_else(|| artifact.js_line_maps.get(gen_path))
            .unwrap();
        // Distinct sources in first-use order.
        let mut sources: Vec<(u32, String, String)> = Vec::new(); // (file_id, rel display path, source)
        let mut src_index: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
        for e in entries {
            if !src_index.contains_key(&e.file_id) {
                let (disp, text) = by_id.get(&e.file_id).cloned().unwrap_or_default();
                src_index.insert(e.file_id, sources.len());
                sources.push((e.file_id, disp, text));
            }
        }
        let slug_dir = artifact.slug.clone();
        let php_dir_components: Vec<String> = {
            let mut v: Vec<String> = vec![output.to_string(), slug_dir.clone()];
            let parent = Path::new(gen_path).parent();
            if let Some(p) = parent {
                v.extend(path_components(p));
            }
            v
        };
        let source_paths: Vec<String> = sources
            .iter()
            .map(|(_, disp, _)| {
                rel_components(&php_dir_components, &path_components(Path::new(disp)))
            })
            .collect();

        // Build mappings: one segment per mapped generated line at column 0.
        let max_line = entries.iter().map(|e| e.gen_line).max().unwrap_or(0);
        let mut by_line: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (i, e) in entries.iter().enumerate() {
            by_line.entry(e.gen_line).or_default().push(i);
        }
        let mut prev_src = 0i64;
        let mut prev_src_line = 0i64;
        let mut prev_src_col = 0i64;
        let mut lines: Vec<String> = Vec::new();
        for line_no in 1..=max_line {
            match by_line.get(&line_no) {
                Some(idxs) => {
                    let mut segs = String::new();
                    for (n, ei) in idxs.iter().enumerate() {
                        let e = &entries[*ei];
                        let sidx = src_index[&e.file_id] as i64;
                        let (_, text) = by_id.get(&e.file_id).cloned().unwrap_or_default();
                        let (sl, sc) = offset_to_line_col(&text, e.start as usize);
                        if n > 0 {
                            segs.push(',');
                        }
                        segs.push_str(&vlq_encode(0)); // genCol delta (from line start each line)
                        segs.push_str(&vlq_encode((sidx - prev_src) as i32));
                        segs.push_str(&vlq_encode((sl as i64 - prev_src_line) as i32));
                        segs.push_str(&vlq_encode((sc as i64 - prev_src_col) as i32));
                        prev_src = sidx;
                        prev_src_line = sl as i64;
                        prev_src_col = sc as i64;
                    }
                    lines.push(segs);
                }
                None => lines.push(String::new()),
            }
        }
        let map_obj = Json::Obj(vec![
            ("version".to_string(), Json::Num(3.0)),
            ("file".to_string(), Json::Str(Path::new(gen_path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default())),
            ("sources".to_string(), Json::Arr(source_paths.iter().map(|s| Json::Str(s.clone())).collect())),
            ("sourcesContent".to_string(), Json::Arr(sources.iter().map(|(_, _, t)| Json::Str(t.clone())).collect())),
            ("names".to_string(), Json::Arr(vec![])),
            ("mappings".to_string(), Json::Str(lines.join(";"))),
        ]);
        artifact.files.push(GenFile {
            path: format!("{gen_path}.map"),
            contents: render_json(&map_obj),
        });
    }
}

/// Look up a generated-file line in `wpx/sourcemap.json` (already parsed).
/// Returns `(source_file, line_1based, col_1based, decl)` for the exact
/// line or the nearest preceding mapped line.
pub fn lookup(index: &Json, gen_rel_path: &str, gen_line: u32) -> Option<(String, u32, u32, String)> {
    let files = index.get("files")?;
    let entries = files.get(gen_rel_path)?;
    let Json::Arr(items) = entries else { return None };
    let mut best: Option<&Json> = None;
    let mut best_line = 0u32;
    for it in items {
        let line = it.get("line")?.as_f64()? as u32;
        if line <= gen_line && line >= best_line {
            best = Some(it);
            best_line = line;
        }
    }
    let it = best?;
    let file = it.get("file")?.as_str()?.to_string();
    let start = it.get("start")?.as_f64()? as u32;
    let decl = it.get("decl").and_then(|d| d.as_str()).unwrap_or("").to_string();
    Some((file, start, best_line, decl))
}


fn find_index(php_file: &Path, project_root: Option<&Path>) -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    // (dist_root, index_path): walk up from the php file looking for wpx/sourcemap.json.
    let abs = if php_file.is_absolute() {
        php_file.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(php_file)
    };
    let mut dir = abs.parent().map(|p| p.to_path_buf());
    while let Some(d) = dir {
        let cand = d.join("wpx/sourcemap.json");
        if cand.is_file() {
            return Some((d, cand));
        }
        dir = d.parent().map(|p| p.to_path_buf());
    }
    if let Some(root) = project_root {
        for base in [root.join("dist"), root.to_path_buf()] {
            if let Ok(rd) = std::fs::read_dir(&base) {
                for e in rd.flatten() {
                    let cand = e.path().join("wpx/sourcemap.json");
                    if cand.is_file() {
                        return Some((e.path(), cand));
                    }
                }
            }
            let cand = base.join("wpx/sourcemap.json");
            if cand.is_file() {
                let parent = base.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| base.clone());
                return Some((parent, cand));
            }
        }
    }
    None
}

/// `wpx map <generated.php> <line>`: resolve a generated line to its WPX
/// source location using the artifact's `wpx/sourcemap.json`.
pub fn lookup_command(project_root: Option<&Path>, php_file: &Path, gen_line: u32) -> Result<String, String> {
    let (dist_root, index_path) = find_index(php_file, project_root)
        .ok_or_else(|| "no wpx/sourcemap.json found near the generated file (build the project first)".to_string())?;
    let text = std::fs::read_to_string(&index_path)
        .map_err(|e| format!("cannot read {}: {e}", index_path.display()))?;
    let index = crate::json::parse_json(&text).ok_or_else(|| "invalid wpx/sourcemap.json".to_string())?;

    let abs_php = if php_file.is_absolute() {
        php_file.to_path_buf()
    } else {
        std::env::current_dir().map_err(|e| e.to_string())?.join(php_file)
    };
    let rel = abs_php
        .strip_prefix(&dist_root)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| {
            abs_php
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        });
    let (file, start, _, decl) = lookup(&index, &rel, gen_line)
        .ok_or_else(|| format!("no mapping for {rel}:{gen_line}"))?;

    // Resolve line:col from the project source when readable.
    let mut location = file.clone();
    if let Some(root) = project_root {
        if let Ok(source) = std::fs::read_to_string(root.join(&file)) {
            let (line, col) = crate::lsp::offset_to_line_col(&source, start as usize);
            location = format!("{}:{}:{}", file, line + 1, col + 1);
        }
    }
    Ok(format!("{} ({})", location, decl))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vlq_known_values() {
        assert_eq!(vlq_encode(0), "A");
        assert_eq!(vlq_encode(1), "C");
        assert_eq!(vlq_encode(-1), "D");
        assert_eq!(vlq_encode(3), "G");
        assert_eq!(vlq_encode(-3), "H");
        assert_eq!(vlq_encode(16), "gB"); // continuation bit exercised
    }

    #[test]
    fn rel_paths() {
        let from = vec!["dist".to_string(), "app".to_string(), "src".to_string()];
        assert_eq!(rel_components(&from, &["src".to_string(), "main.wpx".to_string()]), "../../../src/main.wpx");
        assert_eq!(rel_components(&["a".to_string()], &["a".to_string(), "b.wpx".to_string()]), "b.wpx");
    }

    #[test]
    fn lookup_exact_and_preceding() {
        let index = crate::json::parse_json(
            r#"{"version":1,"files":{"src/A.php":[{"line":10,"file":"a.wpx","start":100,"end":200,"decl":"fn f"}]}}"#,
        )
        .unwrap();
        let (file, start, line, decl) = lookup(&index, "src/A.php", 15).unwrap();
        assert_eq!(file, "a.wpx");
        assert_eq!(start, 100);
        assert_eq!(line, 10);
        assert_eq!(decl, "fn f");
        assert!(lookup(&index, "src/A.php", 5).is_none());
        assert!(lookup(&index, "src/Missing.php", 15).is_none());
    }
}
