use std::collections::HashMap;

use wpx_diagnostics::{render_text, Sources};
use wpx_driver::compile;
use wpx_resolve::{PackageInput, PackageKind, SourceFile};

const HEADER: &str = r#"header {
        name: "Demo"
        slug: "demo"
        version: "0.1.0"
        requires: php ">=8.3", wordpress ">=6.5"
        api: version "v1"
    }"#;

fn pkgs(files: Vec<(&str, String)>) -> Vec<PackageInput> {
    vec![PackageInput {
        id: "app".to_string(),
        slug: "app".to_string(),
        kind: PackageKind::App,
        entry: "main.wpx".to_string(),
        files: files.into_iter().map(|(p, s)| SourceFile { path: p.to_string(), source: s }).collect(),
        strict_capabilities: false,
    }]
}

fn app_main(decls: &str) -> String {
    format!("plugin Demo {{\n    {}\n{}\n}}\n", HEADER, decls)
}

#[test]
fn compile_valid_program_produces_artifact() {
    let main = app_main("fn f(): int { return 1 }\n");
    let out = compile("app", &pkgs(vec![("main.wpx", main)]));
    assert_eq!(out.exit_code, 0);
    assert!(out.diagnostics.is_empty(), "diags: {:?}", out.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    let art = out.artifact.expect("artifact");
    assert!(art.files.iter().any(|f| f.path == "demo.php"));
    assert!(art.files.iter().any(|f| f.path == "src/Demo/main.php"));
}

#[test]
fn compile_type_error_exit_1_no_artifact() {
    let main = app_main("fn f(): int {\n let x: int = \"hi\"\n return x\n}\n");
    let out = compile("app", &pkgs(vec![("main.wpx", main.clone())]));
    assert_eq!(out.exit_code, 1);
    assert!(out.artifact.is_none());
    assert!(out.diagnostics.iter().any(|d| d.code == "E-WPX230"));
    let mut sources: Sources = HashMap::new();
    sources.insert(1, ("main.wpx".to_string(), main));
    let text = render_text(&out.diagnostics, &sources);
    assert!(text.contains("error[E-WPX230]"), "rendered:\n{}", text);
    assert!(text.contains("--> main.wpx:"), "rendered location:\n{}", text);
}

#[test]
fn compile_warnings_only_exit_0_with_artifact() {
    let main = app_main("fn f(): int { return 1 }\n");
    let orphan = "fn g(): int { return 2 }\n".to_string();
    let out = compile("app", &pkgs(vec![("main.wpx", main), ("orphan.wpx", orphan)]));
    assert_eq!(out.exit_code, 0);
    assert!(out.artifact.is_some());
    assert!(out.diagnostics.iter().any(|d| d.code == "E-WPX249"));
}

#[test]
fn compile_syntax_error_exit_1() {
    let main = app_main("fn f(): int {\n let x = 1;\n return x\n}\n");
    let out = compile("app", &pkgs(vec![("main.wpx", main)]));
    assert_eq!(out.exit_code, 1);
    assert!(out.artifact.is_none());
    assert!(out.diagnostics.iter().any(|d| d.code == "E-WPX102"));
}
