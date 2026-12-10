//! WordPress project loading: manifest, source discovery, WPX dependencies,
//! and `wpx.lock` (2.4 §§3.1–3.5, 4.3 §5 steps 1–2).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use wpx_ast::{CompilationUnit, HeaderEntry, Span};
use wpx_diagnostics::{Diagnostic, Phase, Severity};
use wpx_resolve::{PackageInput, PackageKind, SourceFile};

use crate::hash::{hash_tree, sha256_tag};
use crate::manifest::{DepSource, Manifest, ManifestError};

/// Directories that never contain project sources.
const SKIP_DIRS: &[&str] = &[
    "dist",
    "build",
    "target",
    ".git",
    ".wpx-cache",
    ".wpx-deps",
    "node_modules",
    "vendor",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockDependency {
    pub id: String,
    /// Canonical source descriptor, e.g. `path:libs/student-core` or
    /// `git:https://…@v1.2.3`.
    pub source: String,
    pub integrity: String,
    pub commit: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct LockFile {
    pub dependencies: Vec<LockDependency>,
    pub composer_lock: Option<String>,
}

#[derive(Debug)]
pub struct Project {
    pub root: PathBuf,
    pub manifest: Manifest,
    pub app_package_id: String,
    pub packages: Vec<PackageInput>,
    /// Lockfile from disk, if present (used for verification).
    pub disk_lock: Option<LockFile>,
    /// Dependencies as resolved by this load (what the lock should record).
    pub resolved_dependencies: Vec<LockDependency>,
    pub composer_lock_sha: Option<String>,
    pub diagnostics: Vec<Diagnostic>,
    /// Library manifests, keyed by import id (for E-WPX252).
    pub library_manifests: Vec<(String, Manifest)>,
}

fn load_diag(code: &str, message: impl Into<String>, hint: Option<String>) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        code: code.to_string(),
        message: message.into(),
        spans: vec![Span::new(0, 0, 0)],
        hint,
        phase: Phase::Load,
    }
}

fn manifest_diag(err: ManifestError) -> Diagnostic {
    load_diag("E-WPX244", err.message, err.hint)
}

impl Project {
    /// Load a project rooted at `root`. Returns diagnostics instead of a
    /// project when the manifest, sources, or dependency graph are invalid.
    pub fn load(root: &Path) -> Result<Project, Vec<Diagnostic>> {
        Self::load_with(root, true)
    }

    /// Load a project, optionally skipping lock verification (used by
    /// `--update-lock`, which is the only path that may rewrite the lock).
    pub fn load_with(root: &Path, verify_lock: bool) -> Result<Project, Vec<Diagnostic>> {
        let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        let manifest_path = root.join("wpx.toml");
        if !manifest_path.is_file() {
            return Err(vec![load_diag(
                "E-WPX244",
                format!("no wpx.toml found in {}", root.display()),
                Some("create wpx.toml at the project root".to_string()),
            )]);
        }
        let manifest = Manifest::load(&manifest_path).map_err(|e| vec![manifest_diag(e)])?;
        if manifest.kind != PackageKind::App {
            return Err(vec![load_diag(
                "E-WPX244",
                "the project root wpx.toml must declare kind = \"app\"",
                Some("library roots are loaded through an app's [dependencies]".to_string()),
            )]);
        }

        let mut diagnostics = Vec::new();
        let mut packages: Vec<PackageInput> = Vec::new();
        let mut resolved: Vec<LockDependency> = Vec::new();
        let mut library_manifests: Vec<(String, Manifest)> = Vec::new();
        let mut dep_dirs: HashSet<PathBuf> = HashSet::new();
        let mut seen: HashMap<String, String> = HashMap::new();
        let mut dir_owner: HashMap<PathBuf, String> = HashMap::new();

        for asset in &manifest.assets {
            if !root.join(&asset.file).is_file() {
                let kind = if asset.is_script { "script" } else { "style" };
                diagnostics.push(load_diag(
                    "E-WPX244",
                    format!("[assets] {kind} \"{}\" file `{}` not found under {}", asset.handle, asset.file, root.display()),
                    Some("create the asset file or fix the [assets] entry".to_string()),
                ));
            }
        }

        // Composer deps must be installed before build (10.3 audit fix):
        // never ship an artifact whose declared vendor code is missing.
        if !manifest.composer_dependencies().is_empty() && !root.join("vendor/autoload.php").is_file() {
            diagnostics.push(load_diag(
                "E-WPX244",
                "composer dependencies are declared but vendor/autoload.php was not found".to_string(),
                Some("run `composer install` in the project root, then rebuild".to_string()),
            ));
        }

        let app_files = discover_sources(&root, &dep_dirs, &manifest.output, &mut diagnostics);
        if !app_files
            .iter()
            .any(|f| normalize_rel(&f.path) == normalize_rel(&manifest.entry))
        {
            return Err(vec![load_diag(
                "E-WPX244",
                format!("entry file `{}` not found under {}", manifest.entry, root.display()),
                Some("check [package] entry in wpx.toml".to_string()),
            )]);
        }
        let app_id = manifest.slug.clone();
        packages.push(PackageInput {
            id: app_id.clone(),
            slug: manifest.slug.clone(),
            kind: PackageKind::App,
            entry: normalize_rel(&manifest.entry),
            files: app_files,
            strict_capabilities: manifest.strict_capabilities,
        });

        let mut to_visit: Vec<(String, DepSource, PathBuf)> = manifest
            .dependencies
            .iter()
            .filter(|d| !matches!(d.source, DepSource::Composer { .. }))
            .map(|d| (d.id.clone(), d.source.clone(), root.clone()))
            .collect();
        to_visit.sort_by(|a, b| a.0.cmp(&b.0));

        while let Some((id, source, from_dir)) = to_visit.pop() {
            let (dir, dep_manifest, lock_source, commit) = match &source {
                DepSource::Path(rel) => {
                    let dir = normalize_path(&from_dir.join(rel));
                    if !dir.is_dir() {
                        diagnostics.push(load_diag(
                            "E-WPX244",
                            format!("dependency `{id}` path `{}` does not exist", dir.display()),
                            None,
                        ));
                        continue;
                    }
                    let m = match Manifest::load(&dir.join("wpx.toml")) {
                        Ok(m) => m,
                        Err(e) => {
                            diagnostics.push(manifest_diag(e));
                            continue;
                        }
                    };
                    let rel_to_root = dir
                        .strip_prefix(&root)
                        .map(|p| p.to_string_lossy().replace('\\', "/"))
                        .unwrap_or_else(|_| dir.to_string_lossy().replace('\\', "/"));
                    (dir, m, format!("path:{rel_to_root}"), None)
                }
                DepSource::Git { url, tag } => match fetch_git(&root, &id, url, tag) {
                    Ok((dir, commit)) => {
                        let m = match Manifest::load(&dir.join("wpx.toml")) {
                            Ok(m) => m,
                            Err(e) => {
                                diagnostics.push(manifest_diag(e));
                                continue;
                            }
                        };
                        (dir, m, format!("git:{url}@{tag}"), Some(commit))
                    }
                    Err(e) => {
                        diagnostics.push(load_diag(
                            "E-WPX243",
                            format!("cannot fetch dependency `{id}`: {e}"),
                            None,
                        ));
                        continue;
                    }
                },
                DepSource::Composer { .. } => continue,
            };

            if dep_manifest.kind != PackageKind::Library {
                diagnostics.push(load_diag(
                    "E-WPX244",
                    format!("dependency `{id}` must be a library package (kind = \"library\")"),
                    None,
                ));
                continue;
            }
            if let Some(previous) = seen.get(&id) {
                if previous != &lock_source {
                    diagnostics.push(load_diag(
                        "E-WPX243",
                        format!("dependency `{id}` is declared with two different sources"),
                        Some("remove one declaration".to_string()),
                    ));
                }
                continue;
            }
            seen.insert(id.clone(), lock_source.clone());
            if let Some(owner) = dir_owner.get(&dir) {
                if owner != &id {
                    diagnostics.push(load_diag(
                        "E-WPX240",
                        format!("dependency cycle: `{id}` and `{owner}` resolve to the same directory"),
                        None,
                    ));
                }
                continue;
            }
            dir_owner.insert(dir.clone(), id.clone());
            dep_dirs.insert(dir.clone());

            let files = discover_sources(&dir, &dep_dirs, &dep_manifest.output, &mut diagnostics);
            if !files
                .iter()
                .any(|f| normalize_rel(&f.path) == normalize_rel(&dep_manifest.entry))
            {
                diagnostics.push(load_diag(
                    "E-WPX244",
                    format!("dependency `{id}` entry file `{}` not found", dep_manifest.entry),
                    None,
                ));
                continue;
            }
            let integrity = hash_tree(
                files
                    .iter()
                    .map(|f| (f.path.clone(), f.source.clone().into_bytes())),
            );
            resolved.push(LockDependency {
                id: id.clone(),
                source: lock_source,
                integrity,
                commit,
            });
            library_manifests.push((id.clone(), dep_manifest.clone()));
            packages.push(PackageInput {
                id: id.clone(),
                slug: dep_manifest.slug.clone(),
                kind: PackageKind::Library,
                entry: normalize_rel(&dep_manifest.entry),
                files,
                strict_capabilities: false,
            });

            for dep in dep_manifest.dependencies.iter().rev() {
                if !matches!(dep.source, DepSource::Composer { .. }) {
                    to_visit.push((dep.id.clone(), dep.source.clone(), dir.clone()));
                }
            }
        }

        // The app walk excluded dependency directories discovered so far; redo
        // it now that the full set is known.
        if let Some(app) = packages.first_mut() {
            app.files = discover_sources(&root, &dep_dirs, &manifest.output, &mut diagnostics);
        }

        resolved.sort_by(|a, b| a.id.cmp(&b.id));
        library_manifests.sort_by(|a, b| a.0.cmp(&b.0));
        diagnostics.extend(check_namespace_collisions(&packages));

        let disk_lock = read_lock(&root).map_err(|e| vec![load_diag("E-WPX243", e, None)])?;
        let composer_lock_sha = read_composer_lock_sha(&root);
        if verify_lock {
            diagnostics.extend(check_lock(&disk_lock, &resolved, &composer_lock_sha));
        }
        diagnostics.extend(check_native_requires(&manifest, &library_manifests));

        if diagnostics.iter().any(|d| d.severity == Severity::Error) {
            return Err(diagnostics);
        }
        Ok(Project {
            root,
            manifest,
            app_package_id: app_id,
            packages,
            disk_lock,
            resolved_dependencies: resolved,
            composer_lock_sha,
            diagnostics,
            library_manifests,
        })
    }

    /// Whether a lockfile should be (re)written: absent, or explicitly requested.
    pub fn lock_needs_write(&self, update_lock: bool) -> bool {
        update_lock || self.disk_lock.is_none()
    }

    pub fn render_lock(&self) -> String {
        let mut out = String::new();
        out.push_str("# Generated by wpx. Commit this file (2.4 §3.4).\n");
        out.push_str("version = 1\n\n");
        for dep in &self.resolved_dependencies {
            out.push_str("[[dependency]]\n");
            out.push_str(&format!("id = \"{}\"\n", escape_toml(&dep.id)));
            out.push_str(&format!("source = \"{}\"\n", escape_toml(&dep.source)));
            out.push_str(&format!("integrity = \"{}\"\n", escape_toml(&dep.integrity)));
            if let Some(commit) = &dep.commit {
                out.push_str(&format!("commit = \"{}\"\n", escape_toml(commit)));
            }
            out.push('\n');
        }
        if let Some(composer) = &self.composer_lock_sha {
            out.push_str("[composer]\n");
            out.push_str(&format!("lock = \"{}\"\n", escape_toml(composer)));
        }
        out
    }
}

/// Emit E-WPX244 when the app header's slug/version disagree with `wpx.toml`.
pub fn header_manifest_diags(
    resolved: &wpx_resolve::ResolvedProject,
    manifest: &Manifest,
) -> Vec<Diagnostic> {
    for f in &resolved.files {
        let CompilationUnit::App(app) = &f.unit else { continue };
        let mut header_slug: Option<&str> = None;
        let mut header_version: Option<&str> = None;
        let mut slug_span = None;
        let mut version_span = None;
        for e in &app.plugin.header.entries {
            match e {
                HeaderEntry::Slug { value, span } => {
                    header_slug = Some(value);
                    slug_span = Some(*span);
                }
                HeaderEntry::Version { value, span } => {
                    header_version = Some(value);
                    version_span = Some(*span);
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        match (header_slug, slug_span) {
            (Some(slug), Some(span)) if slug != manifest.slug => out.push(load_diag_at(
                "E-WPX244",
                format!(
                    "header slug \"{slug}\" does not match wpx.toml slug \"{}\"",
                    manifest.slug
                ),
                span,
            )),
            (None, _) => out.push(load_diag_at(
                "E-WPX244",
                "header is missing slug; it must match wpx.toml",
                app.span,
            )),
            _ => {}
        }
        match (header_version, version_span) {
            (Some(version), Some(span)) if version != manifest.version => out.push(load_diag_at(
                "E-WPX244",
                format!(
                    "header version \"{version}\" does not match wpx.toml version \"{}\"",
                    manifest.version
                ),
                span,
            )),
            (None, _) => out.push(load_diag_at(
                "E-WPX244",
                "header is missing version; it must match wpx.toml",
                app.span,
            )),
            _ => {}
        }
        return out;
    }
    Vec::new()
}

fn load_diag_at(code: &str, message: impl Into<String>, span: Span) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        code: code.to_string(),
        message: message.into(),
        spans: vec![span],
        hint: None,
        phase: Phase::Load,
    }
}

fn check_namespace_collisions(packages: &[PackageInput]) -> Vec<Diagnostic> {
    let mut by_ns: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for p in packages {
        by_ns
            .entry(wpx_gen_php::gen::slug_normalize(&p.slug))
            .or_default()
            .push(&p.id);
    }
    let mut out = Vec::new();
    for (ns, ids) in by_ns {
        if ids.len() > 1 {
            out.push(load_diag(
                "E-WPX241",
                format!(
                    "packages {} normalize to the same PHP namespace `{ns}`",
                    ids.iter()
                        .map(|id| format!("`{id}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                Some("give one package a different slug".to_string()),
            ));
        }
    }
    out
}

fn check_lock(
    disk: &Option<LockFile>,
    resolved: &[LockDependency],
    composer_sha: &Option<String>,
) -> Vec<Diagnostic> {
    let Some(lock) = disk else { return Vec::new() };
    let mut out = Vec::new();
    let by_id: HashMap<&str, &LockDependency> =
        lock.dependencies.iter().map(|d| (d.id.as_str(), d)).collect();
    for dep in resolved {
        match by_id.get(dep.id.as_str()) {
            None => out.push(load_diag(
                "E-WPX243",
                format!("dependency `{}` is missing from wpx.lock", dep.id),
                Some("rerun with --update-lock".to_string()),
            )),
            Some(locked) => {
                if locked.source != dep.source {
                    out.push(load_diag(
                        "E-WPX243",
                        format!(
                            "dependency `{}` source changed: lock has `{}`, manifest resolves `{}`",
                            dep.id, locked.source, dep.source
                        ),
                        Some("rerun with --update-lock".to_string()),
                    ));
                } else if locked.integrity != dep.integrity {
                    out.push(load_diag(
                        "E-WPX243",
                        format!("dependency `{}` content changed since it was locked", dep.id),
                        Some("rerun with --update-lock after reviewing the change".to_string()),
                    ));
                } else if let (Some(a), Some(b)) = (&locked.commit, &dep.commit) {
                    if a != b {
                        out.push(load_diag(
                            "E-WPX243",
                            format!(
                                "dependency `{}` commit changed: lock has {a}, resolved {b}",
                                dep.id
                            ),
                            Some("rerun with --update-lock".to_string()),
                        ));
                    }
                }
            }
        }
    }
    for locked in &lock.dependencies {
        if !resolved.iter().any(|d| d.id == locked.id) {
            out.push(load_diag(
                "E-WPX243",
                format!(
                    "wpx.lock lists `{}`, which the manifest no longer declares",
                    locked.id
                ),
                Some("rerun with --update-lock".to_string()),
            ));
        }
    }
    if let (Some(locked), Some(current)) = (&lock.composer_lock, composer_sha) {
        if locked != current {
            out.push(load_diag(
                "E-WPX243",
                "composer.lock changed since it was recorded in wpx.lock",
                Some("commit the lockfile change and rerun with --update-lock".to_string()),
            ));
        }
    }
    out
}

fn check_native_requires(
    root: &Manifest,
    libraries: &[(String, Manifest)],
) -> Vec<Diagnostic> {
    let composer: HashSet<&str> = root.composer_dependencies().into_iter().collect();
    let mut out = Vec::new();
    for (pkg_id, manifest) in libraries {
        for (dep, _constraint) in &manifest.native_requires {
            if !composer.contains(dep.as_str()) {
                out.push(load_diag(
                    "E-WPX252",
                    format!(
                        "library `{pkg_id}` requires native package `{dep}`, which the root app does not declare"
                    ),
                    Some(format!(
                        "add \"{dep}\" to the root [dependencies] with a {{ version = … }} spec"
                    )),
                ));
            }
        }
    }
    out
}

fn read_lock(root: &Path) -> Result<Option<LockFile>, String> {
    let path = root.join("wpx.lock");
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path).map_err(|e| format!("cannot read wpx.lock: {e}"))?;
    let value: toml::Value =
        toml::from_str(&text).map_err(|e| format!("malformed wpx.lock: {e}"))?;
    let root_table = value.as_table().ok_or_else(|| "malformed wpx.lock".to_string())?;
    let mut dependencies = Vec::new();
    if let Some(deps) = root_table.get("dependency") {
        let arr = deps
            .as_array()
            .ok_or_else(|| "wpx.lock [[dependency]] must be an array".to_string())?;
        for dep in arr {
            let t = dep
                .as_table()
                .ok_or_else(|| "malformed [[dependency]]".to_string())?;
            dependencies.push(LockDependency {
                id: req_str(t, "id")?,
                source: req_str(t, "source")?,
                integrity: req_str(t, "integrity")?,
                commit: t.get("commit").and_then(|v| v.as_str()).map(|s| s.to_string()),
            });
        }
    }
    let composer_lock = root_table
        .get("composer")
        .and_then(|v| v.as_table())
        .and_then(|t| t.get("lock"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    Ok(Some(LockFile { dependencies, composer_lock }))
}

fn req_str(t: &toml::Table, key: &str) -> Result<String, String> {
    t.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("wpx.lock entry missing string `{key}`"))
}

fn read_composer_lock_sha(root: &Path) -> Option<String> {
    let path = root.join("composer.lock");
    std::fs::read(path).ok().map(|bytes| sha256_tag(&bytes))
}

fn fetch_git(root: &Path, id: &str, url: &str, tag: &str) -> Result<(PathBuf, String), String> {
    let cache = root.join(".wpx-deps").join(safe_cache_name(id, tag));
    if !cache.join("wpx.toml").is_file() {
        let _ = std::fs::create_dir_all(root.join(".wpx-deps"));
        if cache.exists() {
            let _ = std::fs::remove_dir_all(&cache);
        }
        let status = Command::new("git")
            .args(["clone", "--quiet", "--depth", "1", "--branch", tag, url])
            .arg(&cache)
            .status()
            .map_err(|e| format!("git is not runnable: {e}"))?;
        if !status.success() {
            return Err(format!("git clone of {url} at tag {tag} failed"));
        }
    }
    let output = Command::new("git")
        .arg("-C")
        .arg(&cache)
        .args(["rev-parse", "HEAD"])
        .output()
        .map_err(|e| format!("git rev-parse failed: {e}"))?;
    if !output.status.success() {
        return Err(format!("cannot read commit for {url}"));
    }
    let commit = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok((cache, commit))
}

fn safe_cache_name(id: &str, tag: &str) -> String {
    let raw = format!("{id}-{tag}");
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '.' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

fn discover_sources(
    root: &Path,
    dep_dirs: &HashSet<PathBuf>,
    output_dir: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<SourceFile> {
    let mut paths = Vec::new();
    walk(root, dep_dirs, output_dir, &mut paths);
    paths.sort();
    let mut out = Vec::with_capacity(paths.len());
    for path in paths {
        match std::fs::read(&path) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(source) => {
                    let rel = path
                        .strip_prefix(root)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.push(SourceFile { path: rel, source });
                }
                Err(_) => diagnostics.push(load_diag(
                    "E-WPX100",
                    format!("source file {} is not valid UTF-8", path.display()),
                    None,
                )),
            },
            Err(e) => diagnostics.push(load_diag(
                "E-WPX100",
                format!("cannot read {}: {e}", path.display()),
                None,
            )),
        }
    }
    out
}

fn walk(dir: &Path, dep_dirs: &HashSet<PathBuf>, output_dir: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if SKIP_DIRS.contains(&name.as_str()) || name == output_dir {
                continue;
            }
            let canon = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if dep_dirs.contains(&canon) || dep_dirs.contains(&path) {
                continue;
            }
            walk(&path, dep_dirs, output_dir, out);
        } else if path.extension().map(|x| x == "wpx").unwrap_or(false) {
            out.push(path);
        }
    }
}

fn normalize_rel(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches("./").to_string()
}

fn normalize_path(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn escape_toml(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
