//! Package ecosystem tooling (Phase 10.7): `wpx pack` (library source
//! bundles) and `wpx add` (dependency insertion).

use std::path::{Path, PathBuf};

use crate::manifest::Manifest;
use crate::project::Project;
use crate::zip::build_zip;

/// Pack a library project into `dist/<slug>-<version>.zip`: manifest,
/// all `.wpx` sources, and README when present. Deterministic output
/// (the shared zip writer's sorted/fixed-timestamp guarantees).
pub fn pack_library(root: &Path) -> Result<PathBuf, String> {
    let root = std::fs::canonicalize(root).map_err(|e| format!("cannot access {}: {e}", root.display()))?;
    let manifest = Manifest::load(&root.join("wpx.toml"))
        .map_err(|e| format!("cannot load {}: {e}", root.join("wpx.toml").display()))?;
    if manifest.kind != wpx_resolve::PackageKind::Library {
        return Err("`wpx pack` is for library packages; use `wpx package` for apps".to_string());
    }

    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if name == "dist" || name == ".wpx-deps" || name == "target" || name == ".git" {
                continue;
            }
            if p.is_dir() {
                walk(&p, base, out);
            } else if p.extension().map(|e| e == "wpx").unwrap_or(false) && p.is_file() {
                if let Ok(bytes) = std::fs::read(&p) {
                    if let Ok(rel) = p.strip_prefix(base) {
                        out.push((rel.to_string_lossy().replace('\\', "/"), bytes));
                    }
                }
            }
        }
    }
    walk(&root, &root, &mut entries);
    let manifest_bytes = std::fs::read(root.join("wpx.toml")).map_err(|e| e.to_string())?;
    entries.push(("wpx.toml".to_string(), manifest_bytes));
    let readme = root.join("README.md");
    if readme.is_file() {
        if let Ok(bytes) = std::fs::read(&readme) {
            entries.push(("README.md".to_string(), bytes));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).map_err(|e| format!("cannot create {}: {e}", dist.display()))?;
    let out_path = dist.join(format!("{}-{}.zip", manifest.slug, manifest.version));
    let bytes = build_zip(&entries);
    std::fs::write(&out_path, &bytes).map_err(|e| format!("cannot write {}: {e}", out_path.display()))?;
    Ok(out_path)
}

/// Insert a dependency into the project's `[dependencies]` table.
/// `source` is a filesystem path (stored relative) or a git URL (with
/// `tag`). Returns the dependency id inserted. The manifest edit is
/// textual (comments and layout preserved): the line is inserted
/// directly under `[dependencies]`, or a new section is appended.
pub fn add_dependency(project_root: &Path, source: &str, tag: Option<&str>) -> Result<String, String> {
    let manifest_path = project_root.join("wpx.toml");
    let manifest = Manifest::load(&manifest_path)
        .map_err(|e| format!("cannot load {}: {e}", manifest_path.display()))?;

    let (id, dep_line) = if source.starts_with("http://") || source.starts_with("https://") || source.starts_with("git@") {
        let tag = tag.ok_or_else(|| "git dependencies require --tag <version> (pinned, no semver registry in 1.0)".to_string())?;
        let base = source.rsplit('/').next().unwrap_or("dep").trim_end_matches(".git");
        let id = base.to_string();
        (id.clone(), format!("\"{id}\" = {{ git = \"{source}\", tag = \"{tag}\" }}"))
    } else {
        // Resolve relative sources against the cwd first, then the project.
        let mut src_dir = PathBuf::from(source);
        if !src_dir.join("wpx.toml").is_file() {
            let alt = project_root.join(source);
            if alt.join("wpx.toml").is_file() {
                src_dir = alt;
            }
        }
        let src_dir = std::fs::canonicalize(&src_dir).map_err(|e| format!("cannot access {source}: {e}"))?;
        let project_root = std::fs::canonicalize(project_root).map_err(|e| e.to_string())?;
        let src_manifest = src_dir.join("wpx.toml");
        let dep_manifest = Manifest::load(&src_manifest)
            .map_err(|e| format!("cannot load dependency manifest {}: {e}", src_manifest.display()))?;
        let id = dep_manifest.slug.clone();
        // Store a project-relative path when the source is inside the tree.
        let rel = pathdiff_relative(&project_root, &src_dir);
        (id.clone(), format!("\"{id}\" = {{ path = \"{rel}\" }}"))
    };

    if manifest.dependencies.iter().any(|d| d.id == id) {
        return Err(format!("dependency \"{id}\" already exists in wpx.toml"));
    }

    let text = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("cannot read {}: {e}", manifest_path.display()))?;
    let new_text = insert_dep_line(&text, &dep_line);
    std::fs::write(&manifest_path, &new_text)
        .map_err(|e| format!("cannot write {}: {e}", manifest_path.display()))?;

    // Refresh the lockfile so the new dep resolves immediately.
    match Project::load_with(project_root, false) {
        Ok(project) => {
            if project.lock_needs_write(true) {
                let lock_path = project_root.join("wpx.lock");
                std::fs::write(&lock_path, project.render_lock())
                    .map_err(|e| format!("cannot write {}: {e}", lock_path.display()))?;
            }
        }
        Err(diags) => {
            return Err(format!(
                "dependency added but project no longer loads: {}",
                diags.first().map(|d| format!("{}: {}", d.code, d.message)).unwrap_or_default()
            ));
        }
    }
    Ok(id)
}

fn insert_dep_line(text: &str, dep_line: &str) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    if let Some(pos) = lines.iter().position(|l| l.trim() == "[dependencies]") {
        lines.insert(pos + 1, dep_line);
        format!("{}\n", lines.join("\n"))
    } else {
        let mut out = text.trim_end().to_string();
        out.push_str(&format!("\n\n[dependencies]\n{dep_line}\n"));
        out
    }
}

fn pathdiff_relative(from: &Path, to: &Path) -> String {
    let from_c: Vec<String> = from
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => Some(s.to_string_lossy().to_string()),
            _ => None,
        })
        .collect();
    let to_c: Vec<String> = to
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => Some(s.to_string_lossy().to_string()),
            _ => None,
        })
        .collect();
    let mut common = 0;
    while common < from_c.len() && common < to_c.len() && from_c[common] == to_c[common] {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in common..from_c.len() {
        parts.push("..".to_string());
    }
    parts.extend(to_c[common..].iter().cloned());
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dep_line_insertion() {
        let text = "[package]\nname = \"x\"\n\n[dependencies]\n\"a/b\" = { path = \"libs/b\" }\n";
        let out = insert_dep_line(text, "\"c/d\" = { path = \"libs/d\" }");
        assert!(out.contains("[dependencies]\n\"c/d\" = { path = \"libs/d\" }\n\"a/b\""));
        let text2 = "[package]\nname = \"x\"\n";
        let out2 = insert_dep_line(text2, "\"c/d\" = { path = \"libs/d\" }");
        assert!(out2.ends_with("[dependencies]\n\"c/d\" = { path = \"libs/d\" }\n"), "{out2}");
    }

    #[test]
    fn rel_paths() {
        let from = Path::new("/proj");
        assert_eq!(pathdiff_relative(from, Path::new("/proj/libs/foo")), "libs/foo");
        assert_eq!(pathdiff_relative(Path::new("/proj/app"), Path::new("/proj/libs/foo")), "../libs/foo");
    }
}
