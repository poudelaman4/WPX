//! Project build/assembly: load → compile → write `dist/<slug>/` + `wpx.lock`
//! (4.3 §5, 3.5 §3, 05 §3.5).

use std::path::{Path, PathBuf};

use wpx_diagnostics::{has_errors, Diagnostic};
use wpx_gen_php::GeneratedArtifact;

use crate::driver::{compile_with_manifest, CompileOutcome};
use crate::project::Project;
use crate::zip::build_zip;

#[derive(Clone, Copy, Debug, Default)]
pub struct BuildOptions {
    /// Rewrite `wpx.lock` even if it exists and matches.
    pub update_lock: bool,
    /// Write the artifact and lockfile. `false` is a `wpx check`.
    pub write: bool,
}

pub struct BuildOutcome {
    pub project: Option<Project>,
    pub artifact: Option<GeneratedArtifact>,
    pub diagnostics: Vec<Diagnostic>,
    pub exit_code: i32,
    pub output_dir: Option<PathBuf>,
    pub written: Vec<PathBuf>,
    pub lock_written: bool,
    pub optimizations: usize,
}

impl BuildOutcome {
    fn failed(diagnostics: Vec<Diagnostic>) -> Self {
        let exit = if has_errors(&diagnostics) { 1 } else { 2 };
        Self {
            project: None,
            artifact: None,
            diagnostics,
            exit_code: exit,
            output_dir: None,
            written: Vec::new(),
            lock_written: false,
            optimizations: 0,
        }
    }
}

/// Load and compile the project at `root`; optionally write the artifact.
pub fn build_project(root: &Path, options: BuildOptions) -> BuildOutcome {
    let project = match Project::load_with(root, !options.update_lock) {
        Ok(p) => p,
        Err(diagnostics) => return BuildOutcome::failed(diagnostics),
    };
    let mut diagnostics = project.diagnostics.clone();
    let CompileOutcome { artifact, diagnostics: compile_diags, exit_code, optimizations } =
        compile_with_manifest(&project.app_package_id, &project.packages, Some(&project.manifest));
    diagnostics.extend(compile_diags);
    if has_errors(&diagnostics) || exit_code != 0 {
        let mut outcome = BuildOutcome::failed(diagnostics);
        outcome.exit_code = 1;
        return outcome;
    }

    let mut written = Vec::new();
    let mut output_dir = None;
    let mut lock_written = false;
    if options.write {
        let artifact_ref = artifact.as_ref().expect("artifact on success");
        let root_out = project.root.join(&project.manifest.output).join(&artifact_ref.slug);
        if let Err(e) = write_artifact(&root_out, artifact_ref) {
            let mut outcome = BuildOutcome::failed(vec![Diagnostic::error(
                "E-WPX100",
                format!("cannot write artifact: {e}"),
                wpx_ast::Span::new(0, 0, 0),
                None,
                wpx_diagnostics::Phase::Assemble,
            )]);
            outcome.exit_code = 2;
            return outcome;
        }
        copy_source_assets(&project.root, &root_out);
        copy_vendor_tree(&project.root, &root_out, &project.manifest.slug);
        written = artifact_ref
            .files
            .iter()
            .map(|f| root_out.join(&f.path))
            .collect();
        output_dir = Some(root_out);

        if project.lock_needs_write(options.update_lock) {
            let lock_path = project.root.join("wpx.lock");
            if let Err(e) = std::fs::write(&lock_path, project.render_lock()) {
                let mut outcome = BuildOutcome::failed(vec![Diagnostic::error(
                    "E-WPX100",
                    format!("cannot write wpx.lock: {e}"),
                    wpx_ast::Span::new(0, 0, 0),
                    None,
                    wpx_diagnostics::Phase::Assemble,
                )]);
                outcome.exit_code = 2;
                return outcome;
            }
            lock_written = true;
        }
    }

    BuildOutcome {
        project: Some(project),
        artifact,
        diagnostics,
        exit_code: 0,
        output_dir,
        written,
        lock_written,
        optimizations,
    }
}

fn write_artifact(dir: &Path, artifact: &GeneratedArtifact) -> std::io::Result<()> {
    if dir.exists() {
        std::fs::remove_dir_all(dir)?;
    }
    for file in &artifact.files {
        let dest = dir.join(&file.path);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&dest, &file.contents)?;
    }
    // Keep the directory non-empty even for an artifact with no source files.
    std::fs::create_dir_all(dir.join("assets"))?;
    Ok(())
}

/// Package-time step (D-43): build the artifact directory, validate it is
/// WordPress-installable (main file with a plugin header), then write the
/// deterministic delivery zip at `dist/<slug>.zip` (entries rooted at
/// `<slug>/`, as WordPress expects). `wpx build` alone never zips.
pub fn package_project(root: &Path, options: BuildOptions) -> BuildOutcome {
    let mut outcome = build_project(root, BuildOptions { write: true, ..options });
    if outcome.exit_code != 0 {
        return outcome;
    }
    let project = outcome.project.as_ref().expect("project on success");
    let slug = project.manifest.slug.clone();
    let out_dir = outcome.output_dir.clone().expect("output dir on write");
    let manifest_out = project.manifest.output.clone();
    let project_root = project.root.clone();

    fn collect(dir: &Path, prefix: &str, acc: &mut Vec<(String, Vec<u8>)>) -> std::io::Result<()> {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?.map(|e| e.map(|e| e.path())).collect::<Result<_, _>>()?;
        entries.sort();
        for path in entries {
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let rel = format!("{prefix}/{name}");
            if path.is_dir() {
                collect(&path, &rel, acc)?;
            } else {
                acc.push((rel, std::fs::read(&path)?));
            }
        }
        Ok(())
    }
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    if let Err(e) = collect(&out_dir, &slug, &mut files) {
        let mut failed = BuildOutcome::failed(vec![Diagnostic::error(
            "E-WPX100",
            format!("cannot read artifact for packaging: {e}"),
            wpx_ast::Span::new(0, 0, 0),
            None,
            wpx_diagnostics::Phase::Assemble,
        )]);
        failed.exit_code = 2;
        return failed;
    }

    // WordPress installability: the plugin main file must sit at the
    // artifact root and carry a `Plugin Name:` header (WP reads headers
    // from the first 8 KB of the main file).
    let main_name = format!("{slug}/{slug}.php");
    let installable = files.iter().any(|(name, bytes)| {
        name == &main_name && {
            let window = &bytes[..bytes.len().min(8192)];
            String::from_utf8_lossy(window).contains("Plugin Name:")
        }
    });
    if !installable {
        let mut failed = BuildOutcome::failed(vec![Diagnostic::error(
            "E-WPX100",
            format!("artifact is not installable: `{slug}.php` with a Plugin Name header is missing"),
            wpx_ast::Span::new(0, 0, 0),
            None,
            wpx_diagnostics::Phase::Assemble,
        )]);
        failed.exit_code = 2;
        return failed;
    }

    let zip_path = project_root.join(&manifest_out).join(format!("{slug}.zip"));
    let bytes = build_zip(&files);
    if let Err(e) = std::fs::write(&zip_path, &bytes) {
        let mut failed = BuildOutcome::failed(vec![Diagnostic::error(
            "E-WPX100",
            format!("cannot write package zip: {e}"),
            wpx_ast::Span::new(0, 0, 0),
            None,
            wpx_diagnostics::Phase::Assemble,
        )]);
        failed.exit_code = 2;
        return failed;
    }
    outcome.written.push(zip_path);
    outcome
}


/// Copy the project's source `assets/` tree into the artifact verbatim.
/// Files already generated there (block JS/block.json) win on collision
/// and are never overwritten (D-188).
fn copy_source_assets(root: &Path, out_dir: &Path) {
    fn walk(src: &Path, rel: &Path, out_dir: &Path) {
        let Ok(entries) = std::fs::read_dir(src) else { return };
        let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for path in paths {
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let rel_path = rel.join(&name);
            if path.is_dir() {
                walk(&path, &rel_path, out_dir);
            } else if path.is_file() {
                let dest = out_dir.join("assets").join(&rel_path);
                if !dest.exists() {
                    if let Some(parent) = dest.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = std::fs::copy(&path, &dest);
                }
            }
        }
    }
    walk(&root.join("assets"), Path::new(""), out_dir);
}


/// Copy an installed Composer `vendor/` tree into the artifact (10.3):
/// declarations without an installed vendor are a load error, so this
/// only runs when `vendor/autoload.php` exists. Namespace rewriting
/// (Strauss-style, 05 §3.4) remains future work — the tree is copied
/// verbatim and required from the bootstrap when present.
fn copy_vendor_tree(root: &Path, out_dir: &Path, slug: &str) {
    // PSR-4 prefix map from the installed metadata: original prefix ->
    // rewritten prefix under <RootNs>\Vendor\ (10.3 deferred item,
    // implemented conservatively in 10.x: namespace/use declarations and
    // fully-qualified references; string literals are not analyzed).
    let root_ns = wpx_gen_php::slug_normalize(slug);
    let mut prefixes: Vec<(String, String)> = Vec::new();
    if let Ok(installed) = std::fs::read_to_string(root.join("vendor/composer/installed.json")) {
        if let Some(pkgs) = crate::json::parse_json(&installed).and_then(|v| v.get("packages").cloned()) {
            if let crate::json::Json::Arr(list) = pkgs {
                for pkg in &list {
                    if let Some(psr4) = pkg.get("autoload").and_then(|a| a.get("psr-4")) {
                        if let crate::json::Json::Obj(map) = psr4 {
                            for (prefix, _) in map {
                                let orig = prefix.trim_end_matches('\\').to_string();
                                if !orig.is_empty() {
                                    prefixes.push((orig.clone(), format!("{root_ns}\\Vendor\\{orig}")));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    prefixes.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    prefixes.dedup();

    fn rewrite_php(content: &str, prefixes: &[(String, String)], is_static: bool) -> String {
        if prefixes.is_empty() {
            return content.to_string();
        }
        let mut out_lines: Vec<String> = Vec::with_capacity(content.lines().count());
        for line in content.lines() {
            let mut line = line.to_string();
            let trimmed_owned = line.trim_start().to_string();
            let trimmed = trimmed_owned.as_str();
            for (orig, new) in prefixes {
                for lead in ["namespace ", "use ", "use function ", "use const "] {
                    if let Some(rest) = trimmed.strip_prefix(lead) {
                        if rest.starts_with(orig.as_str()) {
                            // Rebuild with the new prefix after the lead-in.
                            let indent_len = line.len() - trimmed.len();
                            let mut rebuilt = line[..indent_len].to_string();
                            rebuilt.push_str(lead);
                            rebuilt.push_str(new);
                            rebuilt.push_str(&rest[orig.len()..]);
                            line = rebuilt;
                        }
                    }
                }
                // Fully-qualified inline references: \Orig\ -> \New\
                let needle = format!("\\{orig}\\");
                if line.contains(&needle) {
                    line = line.replace(&needle, &format!("\\{new}\\"));
                }
                // Quoted map keys ('Orig\\' => / 'Orig\Class' =>) in generated autoload files.
                let needle_q = format!("'{}\\\\", orig.replace('\\', "\\\\"));
                if line.contains(&needle_q) {
                    line = line.replace(&needle_q, &format!("'{}\\\\", new.replace('\\', "\\\\")));
                }
            }
            out_lines.push(line);
        }
        let mut out = out_lines.join("\n");
        if content.ends_with('\n') {
            out.push('\n');
        }
        if is_static {
            out = fix_static_prefix_lengths(&out, prefixes);
        }
        out
    }

    /// Regenerate the $prefixLengthsPsr4 block of autoload_static.php from
    /// the rewritten prefixes (correct first-letter buckets + lengths).
    fn fix_static_prefix_lengths(content: &str, prefixes: &[(String, String)]) -> String {
        let Some(start) = content.find("public static $prefixLengthsPsr4") else {
            return content.to_string();
        };
        let Some(end_rel) = content[start..].find("\n    );") else {
            return content.to_string();
        };
        let end = start + end_rel + "\n    );".len();
        let mut by_letter: std::collections::BTreeMap<char, Vec<String>> = std::collections::BTreeMap::new();
        for (_, new) in prefixes {
            if let Some(first) = new.chars().next() {
                by_letter.entry(first).or_default().push(new.clone());
            }
        }
        let mut block = String::from("public static $prefixLengthsPsr4 = array (\n");
        for (letter, prefs) in &by_letter {
            block.push_str(&format!("        '{letter}' =>\n        array (\n"));
            let mut sorted = prefs.clone();
            sorted.sort();
            sorted.dedup();
            for pref in sorted {
                let len = pref.len() + 1; // trailing backslash
                let escaped = pref.replace('\\', "\\\\");
                block.push_str(&format!("            '{escaped}\\\\' => {len},\n"));
            }
            block.push_str("        ),\n");
        }
        block.push_str("    );");
        let mut out = String::with_capacity(content.len());
        out.push_str(&content[..start]);
        out.push_str(&block);
        out.push_str(&content[end..]);
        out
    }

    fn walk(src: &Path, rel: &Path, out_dir: &Path, prefixes: &[(String, String)]) {
        let Ok(entries) = std::fs::read_dir(src) else { return };
        let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for path in paths {
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let rel_path = rel.join(&name);
            if path.is_dir() {
                walk(&path, &rel_path, out_dir, prefixes);
            } else if path.is_file() {
                let dest = out_dir.join("vendor").join(&rel_path);
                if !dest.exists() {
                    if let Some(parent) = dest.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let is_php = path.extension().map(|e| e == "php").unwrap_or(false);
                    if is_php && !prefixes.is_empty() {
                        if let Ok(text) = std::fs::read_to_string(&path) {
                            let is_static = name == "autoload_static.php";
                            let rewritten = rewrite_php(&text, prefixes, is_static);
                            let _ = std::fs::write(&dest, rewritten);
                            continue;
                        }
                    }
                    let _ = std::fs::copy(&path, &dest);
                }
            }
        }
    }
    if root.join("vendor/autoload.php").is_file() {
        walk(&root.join("vendor"), Path::new(""), out_dir, &prefixes);
    }
}
