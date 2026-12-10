//! Developer build tools (Phase 9.6): watch mode and the `wpx test`
//! compile-and-lint gate.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use wpx_diagnostics::{exit_code, Diagnostic};

use crate::build::{build_project, BuildOptions};
use crate::project::Project;

// ---------------------------------------------------------------------------
// `wpx test`: check -> build -> lint generated sources.

pub struct TestOutcome {
    pub diagnostics: Vec<Diagnostic>,
    pub exit_code: i32,
    /// (step name, ok, human detail) in execution order.
    pub steps: Vec<(String, bool, String)>,
}

fn run_tool(program: &str, args: &[&str]) -> Result<(), String> {
    match Command::new(program).args(args).output() {
        Ok(out) => {
            if out.status.success() {
                Ok(())
            } else {
                Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(format!("{program} not found")),
        Err(e) => Err(e.to_string()),
    }
}

fn tool_available(program: &str) -> bool {
    match Command::new(program).arg("--version").output() {
        Ok(_) => true,
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}

/// The `wpx test` gate: fast check, full build, then `php -l` on every
/// generated PHP file and `node --check` on every generated JS file
/// (tools skipped with a note when not installed). Exit 1 on any failure.
pub fn run_test_gate(root: &Path) -> TestOutcome {
    let mut steps: Vec<(String, bool, String)> = Vec::new();

    let check = crate::analyze::check_project(root);
    let check_ok = check.exit_code == 0;
    steps.push((
        "check".to_string(),
        check_ok,
        if check_ok {
            format!("{} source file(s) clean", check.file_count)
        } else {
            "diagnostics errors".to_string()
        },
    ));
    if !check_ok {
        return TestOutcome { diagnostics: check.diagnostics, exit_code: check.exit_code, steps };
    }

    let built = build_project(root, BuildOptions { update_lock: false, write: true });
    let build_ok = built.exit_code == 0;
    let file_count = built.artifact.as_ref().map(|a| a.files.len()).unwrap_or(0);
    steps.push((
        "build".to_string(),
        build_ok,
        if build_ok { format!("{file_count} file(s) written") } else { "build failed".to_string() },
    ));
    if !build_ok {
        return TestOutcome { diagnostics: built.diagnostics, exit_code: built.exit_code, steps };
    }

    let out_dir = built.output_dir.clone().unwrap_or_default();
    let lint_ok = lint_tree(&out_dir, &mut steps);
    let code = if lint_ok { 0 } else { 1 };
    TestOutcome { diagnostics: built.diagnostics, exit_code: code, steps }
}

fn lint_tree(out_dir: &Path, steps: &mut Vec<(String, bool, String)>) -> bool {
    fn collect(dir: &Path, ext: &str, acc: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            if p.is_dir() {
                collect(&p, ext, acc);
            } else if p.extension().map(|e| e == ext).unwrap_or(false) && p.is_file() {
                acc.push(p);
            }
        }
    }

    let mut ok = true;
    let mut phps = Vec::new();
    collect(out_dir, "php", &mut phps);
    if tool_available("php") {
        let mut failed_at: Option<String> = None;
        for f in &phps {
            if let Err(e) = run_tool("php", &["-l", &f.to_string_lossy()]) {
                failed_at = Some(format!("{}: {e}", f.display()));
                break;
            }
        }
        match failed_at {
            None => steps.push(("php -l".to_string(), true, format!("{} file(s) clean", phps.len()))),
            Some(detail) => {
                steps.push(("php -l".to_string(), false, detail));
                ok = false;
            }
        }
    } else {
        steps.push(("php -l".to_string(), true, "skipped (php not found)".to_string()));
    }

    let mut jss = Vec::new();
    collect(out_dir, "js", &mut jss);
    if tool_available("node") {
        let mut failed_at: Option<String> = None;
        for f in &jss {
            if let Err(e) = run_tool("node", &["--check", &f.to_string_lossy()]) {
                failed_at = Some(format!("{}: {e}", f.display()));
                break;
            }
        }
        match failed_at {
            None => steps.push(("node --check".to_string(), true, format!("{} file(s) clean", jss.len()))),
            Some(detail) => {
                steps.push(("node --check".to_string(), false, detail));
                ok = false;
            }
        }
    } else {
        steps.push(("node --check".to_string(), true, "skipped (node not found)".to_string()));
    }
    ok
}

// ---------------------------------------------------------------------------
// `wpx watch`: poll-based rebuild loop.

pub enum WatchEvent {
    Built { files: usize, optimizations: usize },
    Failed { diagnostics: usize },
}

/// Snapshot of watchable inputs: relative path -> (len, mtime_secs).
/// Excludes the output dir, `.wpx-deps`, and `.git`.
pub fn watch_snapshot(
    root: &Path,
    output_name: &str,
) -> BTreeMap<PathBuf, (u64, u64)> {
    fn walk(dir: &Path, base: &Path, output_name: &str, acc: &mut BTreeMap<PathBuf, (u64, u64)>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for entry in rd.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name_s = name.to_string_lossy();
            if name_s == ".git" || name_s == ".wpx-deps" {
                continue;
            }
            // Skip the output directory at the project root.
            if dir == base && name_s == output_name {
                continue;
            }
            if path.is_dir() {
                walk(&path, base, output_name, acc);
            } else if path.is_file() {
                let meta = entry.metadata();
                let (len, mtime) = match &meta {
                    Ok(m) => (
                        m.len(),
                        m.modified()
                            .ok()
                            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                            .map(|d| d.as_secs())
                            .unwrap_or(0),
                    ),
                    Err(_) => (0, 0),
                };
                if let Ok(rel) = path.strip_prefix(base) {
                    acc.insert(rel.to_path_buf(), (len, mtime));
                }
            }
        }
    }
    let mut acc = BTreeMap::new();
    walk(root, root, output_name, &mut acc);
    acc
}

/// Watch loop: initial build, then rebuild whenever the snapshot changes.
/// Runs until killed (Ctrl-C / SIGTERM). Returns an exit code when the
/// project cannot be loaded at startup (2).
pub fn watch_project(root: &Path, poll: Duration, on_event: &mut dyn FnMut(WatchEvent)) -> i32 {
    let project = match Project::load_with(root, true) {
        Ok(p) => p,
        Err(diags) => {
            for d in &diags {
                eprintln!("{}: {}", d.code, d.message);
            }
            return 2;
        }
    };
    let output_name = project.manifest.output.clone();
    let root_buf = project.root.clone();
    drop(project);

    let build = |on_event: &mut dyn FnMut(WatchEvent)| {
        let out = build_project(&root_buf, BuildOptions { update_lock: false, write: true });
        if out.exit_code == 0 {
            on_event(WatchEvent::Built {
                files: out.artifact.as_ref().map(|a| a.files.len()).unwrap_or(0),
                optimizations: out.optimizations,
            });
        } else {
            on_event(WatchEvent::Failed { diagnostics: out.diagnostics.len() });
        }
    };

    build(on_event);
    let mut last = watch_snapshot(&root_buf, &output_name);
    loop {
        std::thread::sleep(poll);
        let now = watch_snapshot(&root_buf, &output_name);
        if now != last {
            last = now;
            build(on_event);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_detects_changes() {
        let dir = std::env::temp_dir().join(format!("wpx-watch-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/a.wpx"), "x").unwrap();
        std::fs::write(dir.join("dist/out.txt"), "ignored").unwrap_or(());
        std::fs::create_dir_all(dir.join("dist")).unwrap();
        std::fs::write(dir.join("dist/out.txt"), "ignored").unwrap();

        let s1 = watch_snapshot(&dir, "dist");
        assert!(s1.contains_key(Path::new("src/a.wpx")), "{s1:?}");
        assert!(!s1.keys().any(|p| p.starts_with("dist")), "output excluded: {s1:?}");

        std::fs::write(dir.join("src/a.wpx"), "longer-content").unwrap();
        let s2 = watch_snapshot(&dir, "dist");
        assert_ne!(s1, s2);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
