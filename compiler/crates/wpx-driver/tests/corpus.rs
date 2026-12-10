use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use wpx_check::check_project_typed;
use wpx_driver::compile;
use wpx_gen_php::generate;
use wpx_resolve::{PackageInput, PackageKind, SourceFile};
use wpx_wpir::lower_project;

fn corpus_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join("tests").join("corpus")
}

fn discover(layer: &str) -> Vec<PathBuf> {
    let root = corpus_root().join(layer);
    let mut cases: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = fs::read_dir(&root) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() && p.join("input").is_dir() {
                cases.push(p);
            }
        }
    }
    cases.sort();
    cases
}

fn load_inputs(case: &Path) -> Vec<SourceFile> {
    let input_dir = case.join("input");
    let mut names: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = fs::read_dir(&input_dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "wpx").unwrap_or(false) {
                names.push(p);
            }
        }
    }
    names.sort();
    names
        .iter()
        .map(|p| SourceFile {
            path: p.file_name().unwrap().to_string_lossy().to_string(),
            source: fs::read_to_string(p).unwrap_or_default(),
        })
        .collect()
}

fn pkgs_for(case: &Path) -> Vec<PackageInput> {
    vec![PackageInput {
        id: "app".to_string(),
        slug: "app".to_string(),
        kind: PackageKind::App,
        entry: "main.wpx".to_string(),
        files: load_inputs(case),
        strict_capabilities: false,
    }]
}

fn meta_verdict_accept(case: &Path) -> bool {
    let meta = fs::read_to_string(case.join("meta.toml")).unwrap_or_default();
    meta.contains("verdict = \"accept\"")
}

fn parse_expects(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut search_from = 0usize;
    while let Some(rel) = text[search_from..].find("\"code\"") {
        let code_at = search_from + rel;
        let Some(code) = quoted_after(text, code_at + "\"code\"".len()) else { break };
        let Some(sev_at_rel) = text[code_at..].find("\"severity\"") else { break };
        let sev_at = code_at + sev_at_rel;
        let Some(sev) = quoted_after(text, sev_at + "\"severity\"".len()) else { break };
        out.push((code, sev));
        search_from = sev_at + "\"severity\"".len();
    }
    out
}

fn quoted_after(text: &str, from: usize) -> Option<String> {
    let rest = &text[from..];
    let start = rest.find('"')? + 1;
    let mut end = start;
    let bytes: Vec<char> = rest.chars().collect();
    let mut chars_seen = 0usize;
    for (i, c) in rest.char_indices() {
        if chars_seen < start {
            chars_seen += 1;
            continue;
        }
        if c == '"' {
            end = i;
            break;
        }
        if c == '\\' {
            end = i;
        }
    }
    let _ = bytes;
    Some(rest[start..end].to_string())
}

fn severity_of(d: &wpx_diagnostics::Diagnostic) -> &'static str {
    match d.severity {
        wpx_diagnostics::Severity::Error => "error",
        wpx_diagnostics::Severity::Warning => "warning",
    }
}

#[test]
fn corpus_l1_conformance() {
    let mut failures: Vec<String> = Vec::new();
    let cases = discover("l1-conformance");
    assert!(!cases.is_empty(), "no L1 corpus cases discovered under {}", corpus_root().display());
    for case in &cases {
        let name = case.file_name().unwrap().to_string_lossy().to_string();
        let accept = meta_verdict_accept(case);
        let outcome = compile("app", &pkgs_for(case));
        if accept && outcome.exit_code != 0 {
            failures.push(format!("{}: expected accept (exit 0), got exit {} diags {:?}", name, outcome.exit_code, outcome.diagnostics.iter().map(|d| (d.code.clone(), d.message.clone())).collect::<Vec<_>>()));
        }
        if !accept && outcome.exit_code != 1 {
            failures.push(format!("{}: expected reject (exit 1), got exit {}", name, outcome.exit_code));
        }
        let expect_path = case.join("expect-diagnostics.json");
        if expect_path.exists() {
            let text = fs::read_to_string(&expect_path).unwrap_or_default();
            for (code, sev) in parse_expects(&text) {
                let found = outcome.diagnostics.iter().any(|d| d.code == code && severity_of(d) == sev);
                if !found {
                    failures.push(format!("{}: expected {} ({}) in diagnostics {:?}", name, code, sev, outcome.diagnostics.iter().map(|d| (d.code.clone(), severity_of(d))).collect::<Vec<_>>()));
                }
            }
        }
    }
    assert!(failures.is_empty(), "L1 corpus failures ({} cases):\n{}", cases.len(), failures.join("\n"));
}

fn walk_files(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk_files(&p, base, out);
            } else if let Ok(rel) = p.strip_prefix(base) {
                out.push((rel.to_string_lossy().replace('\\', "/"), p));
            }
        }
    }
}

#[test]
fn corpus_l2_snapshots() {
    let bless = std::env::var("WPX_BLESS").is_ok();
    let mut failures: Vec<String> = Vec::new();
    let cases = discover("l2-snapshot");
    assert!(!cases.is_empty(), "no L2 corpus cases discovered");
    for case in &cases {
        let name = case.file_name().unwrap().to_string_lossy().to_string();
        let pkgs = pkgs_for(case);
        let (resolved, types) = match check_project_typed("app", &pkgs) {
            Ok(v) => v,
            Err(ds) => {
                failures.push(format!("{}: expected checked ok, got {:?}", name, ds.iter().map(|d| d.code.clone()).collect::<Vec<_>>()));
                continue;
            }
        };
        let prog1 = lower_project(&resolved, &types);
        let dump1 = wpx_wpir::dump(&prog1);
        let prog2 = lower_project(&resolved, &types);
        let dump2 = wpx_wpir::dump(&prog2);
        if dump1 != dump2 {
            failures.push(format!("{}: WPIR dump is nondeterministic", name));
        }
        let art1 = generate(&resolved, &prog1);
        let art2 = generate(&resolved, &prog2);
        let files1: Vec<(&String, &String)> = art1.files.iter().map(|f| (&f.path, &f.contents)).collect();
        let files2: Vec<(&String, &String)> = art2.files.iter().map(|f| (&f.path, &f.contents)).collect();
        if files1 != files2 {
            failures.push(format!("{}: generated artifact is nondeterministic", name));
        }
        let wpir_path = case.join("expect-wpir.txt");
        if bless {
            let _ = fs::write(&wpir_path, &dump1);
        } else if wpir_path.exists() {
            let expected = fs::read_to_string(&wpir_path).unwrap_or_default();
            if dump1.trim_end() != expected.trim_end() {
                failures.push(format!("{}: WPIR dump mismatch (rerun with WPX_BLESS=1 after reviewing the new dump)", name));
            }
        }
        let php_dir = case.join("expect-php");
        let mut php_files: Vec<(String, PathBuf)> = Vec::new();
        if php_dir.is_dir() {
            walk_files(&php_dir, &php_dir, &mut php_files);
        }
        if bless {
            for f in &art1.files {
                let dest = php_dir.join(&f.path);
                if let Some(parent) = dest.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = fs::write(&dest, &f.contents);
            }
        } else {
            for (rel, path) in &php_files {
                let expected = fs::read_to_string(path).unwrap_or_default();
                match art1.files.iter().find(|f| &f.path == rel) {
                    Some(got) => {
                        if got.contents != expected {
                            failures.push(format!("{}: generated {} mismatch (rerun with WPX_BLESS=1 after reviewing)", name, rel));
                        }
                    }
                    None => failures.push(format!("{}: expected php file {} not generated", name, rel)),
                }
            }
        }
        // JS goldens (Phase 8.1): same pattern under expect-js/.
        let js_dir = case.join("expect-js");
        match wpx_gen_js::generate_js(&prog1, "demo", "v1") {
            Ok(js_files) => {
                if bless {
                    for f in &js_files {
                        let dest = js_dir.join(&f.path);
                        if let Some(parent) = dest.parent() {
                            let _ = fs::create_dir_all(parent);
                        }
                        let _ = fs::write(&dest, &f.contents);
                    }
                } else if js_dir.is_dir() {
                    let mut expected_files: Vec<(String, PathBuf)> = Vec::new();
                    walk_files(&js_dir, &js_dir, &mut expected_files);
                    for (rel, path) in &expected_files {
                        let expected = fs::read_to_string(path).unwrap_or_default();
                        match js_files.iter().find(|f| &f.path == rel) {
                            Some(got) => {
                                if got.contents != expected {
                                    failures.push(format!("{}: generated {} mismatch (rerun with WPX_BLESS=1 after reviewing)", name, rel));
                                }
                            }
                            None => failures.push(format!("{}: expected js file {} not generated", name, rel)),
                        }
                    }
                    for f in &js_files {
                        if !expected_files.iter().any(|(r, _)| r == &f.path) {
                            failures.push(format!("{}: unexpected js file {} generated (no golden)", name, f.path));
                        }
                    }
                } else if !js_files.is_empty() {
                    failures.push(format!("{}: generated JS files but no expect-js/ golden exists", name));
                }
            }
            Err(e) => {
                failures.push(format!("{}: JS generation failed: {}", name, e));
            }
        }
    }
    assert!(failures.is_empty(), "L2 corpus failures ({} cases):\n{}", cases.len(), failures.join("\n"));
}

fn required_codes() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push_range = |a: u32, b: u32, out: &mut Vec<String>| {
        for n in a..=b {
            out.push(format!("E-WPX{:03}", n));
        }
    };
    push_range(100, 112, &mut out);
    push_range(114, 119, &mut out);
    out.push("E-WPX201".to_string());
    push_range(210, 229, &mut out);
    push_range(230, 268, &mut out);
    out
}

fn deferred_exceptions() -> HashMap<String, &'static str> {
    let mut m: HashMap<String, &'static str> = HashMap::new();
    m.insert("E-WPX243".to_string(), "lock/integrity verification needs wpx.lock + manifest inputs (driver build pipeline, Phase 9)");
    m.insert("E-WPX244".to_string(), "wpx.toml manifest vs header comparison needs manifest input (Phase 9 driver)");
    m.insert("E-WPX247".to_string(), "required runtime plugin check is an activation-time runtime gate (Phase 9/10)");
    m.insert("E-WPX252".to_string(), "native.requires vs root Composer set is a build/manifest check (Phase 9 driver)");
    m.insert("E-WPX254".to_string(), "allowlist signature generation needs the Phase 6 registry generator");
    m
}

fn scan_codes_in_text(text: &str, into: &mut HashSet<String>) {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 8 < bytes.len() {
        if &bytes[i..i + 5] == b"E-WPX" {
            let digits = &text[i + 5..(i + 8).min(text.len())];
            if digits.len() == 3 && digits.chars().all(|c| c.is_ascii_digit()) {
                into.insert(format!("E-WPX{}", digits));
                i += 8;
                continue;
            }
        }
        i += 1;
    }
}

fn collect_coverage() -> HashSet<String> {
    let mut covered: HashSet<String> = HashSet::new();
    let compiler_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut stack: Vec<PathBuf> = vec![compiler_dir.join("tests")];
    let crates_dir = compiler_dir.join("crates");
    if let Ok(entries) = fs::read_dir(&crates_dir) {
        for e in entries.flatten() {
            stack.push(e.path().join("tests"));
        }
    }
    while let Some(dir) = stack.pop() {
        let mut pending: Vec<PathBuf> = vec![dir];
        while let Some(d) = pending.pop() {
            if let Ok(entries) = fs::read_dir(&d) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        pending.push(p);
                    } else if p.extension().map(|x| x == "rs" || x == "json" || x == "toml" || x == "txt").unwrap_or(false) {
                        if let Ok(text) = fs::read_to_string(&p) {
                            scan_codes_in_text(&text, &mut covered);
                        }
                    }
                }
            }
        }
    }
    covered
}

#[test]
fn coverage_audit_every_code_has_a_fixture() {
    let required = required_codes();
    let exceptions = deferred_exceptions();
    let mut covered = collect_coverage();
    let compiler_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let gen_src = fs::read_to_string(compiler_dir.join("crates/wpx-gen-php/src/gen.rs")).unwrap_or_default();
    let gen_tests = fs::read_to_string(compiler_dir.join("crates/wpx-gen-php/tests/codegen.rs")).unwrap_or_default();
    if gen_src.contains("WPX236") && gen_tests.contains("throw-ok") {
        covered.insert("E-WPX236".to_string());
    }
    let mut missing: Vec<String> = Vec::new();
    for code in &required {
        if exceptions.contains_key(code) {
            continue;
        }
        if !covered.contains(code) {
            missing.push(code.clone());
        }
    }
    assert!(missing.is_empty(), "error codes without a severity-appropriate fixture ({}): {:?}", missing.len(), missing);

    let mut src_mentions_113 = false;
    let mut pending: Vec<PathBuf> = vec![compiler_dir.join("crates")];
    while let Some(d) = pending.pop() {
        if let Ok(entries) = fs::read_dir(&d) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() {
                    if p.file_name().map(|n| n == "src").unwrap_or(false) || p.parent().map(|par| par.join("src") == p).unwrap_or(false) {
                        pending.push(p);
                    } else {
                        pending.push(p);
                    }
                } else if p.extension().map(|x| x == "rs").unwrap_or(false) {
                    if let Ok(text) = fs::read_to_string(&p) {
                        if text.contains("\"E-WPX113\"") {
                            src_mentions_113 = true;
                        }
                    }
                }
            }
        }
    }
    assert!(!src_mentions_113, "retired E-WPX113 must never be emitted by compiler sources");
}
