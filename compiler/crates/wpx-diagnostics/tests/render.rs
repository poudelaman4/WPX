use std::collections::HashMap;

use wpx_ast::Span;
use wpx_diagnostics::{exit_code, has_errors, render_json, render_text, sort_diagnostics, Diagnostic, Phase, Severity, Sources};

fn diag(code: &str, severity: Severity, span: Span, hint: Option<&str>) -> Diagnostic {
    Diagnostic {
        severity,
        code: code.to_string(),
        message: "type mismatch".to_string(),
        spans: vec![span],
        hint: hint.map(|h| h.to_string()),
        phase: Phase::Check,
    }
}

fn sources1() -> (Sources, String) {
    let src = "fn f(): int {\n    let x: int = \"hi\"\n    return x\n}\n".to_string();
    let mut m: Sources = HashMap::new();
    m.insert(1, ("main.wpx".to_string(), src.clone()));
    (m, src)
}

#[test]
fn text_rendering_with_excerpt_and_caret() {
    let (sources, src) = sources1();
    let start = src.find("\"hi\"").unwrap();
    let span = Span::new(1, start as u32, (start + 4) as u32);
    let d = diag("E-WPX230", Severity::Error, span, Some("expected int"));
    let out = render_text(&[d], &sources);
    assert!(out.contains("error[E-WPX230]: type mismatch"), "header:\n{}", out);
    assert!(out.contains("--> main.wpx:2:"), "location:\n{}", out);
    assert!(out.contains("let x: int = \"hi\""), "excerpt:\n{}", out);
    assert!(out.contains("^^^^"), "carets:\n{}", out);
    assert!(out.contains("= hint: expected int"), "hint:\n{}", out);
}

#[test]
fn warning_rendering() {
    let (sources, _) = sources1();
    let d = diag("E-WPX248", Severity::Warning, Span::new(1, 0, 1), None);
    let out = render_text(&[d], &sources);
    assert!(out.contains("warning[E-WPX248]:"), "warning header:\n{}", out);
}

#[test]
fn related_spans_rendered() {
    let (sources, src) = sources1();
    let s1 = src.find("let x").unwrap() as u32;
    let s2 = src.find("return x").unwrap() as u32;
    let mut d = diag("E-WPX241", Severity::Error, Span::new(1, s1, s1 + 3), None);
    d.spans.push(Span::new(1, s2, s2 + 3));
    let out = render_text(&[d], &sources);
    assert!(out.contains(":::"), "related marker:\n{}", out);
}

#[test]
fn unicode_columns_count_code_points() {
    let src = "fn f(): int {\n    let cafe: int = \"hi\"\n    return 0\n}\n".replace("cafe", "café");
    let mut sources: Sources = HashMap::new();
    sources.insert(1, ("u.wpx".to_string(), src.clone()));
    let start = src.find("\"hi\"").unwrap();
    let d = diag("E-WPX230", Severity::Error, Span::new(1, start as u32, (start + 4) as u32), None);
    let line2 = src.lines().nth(1).unwrap();
    let expected_col = line2[..line2.find("\"hi\"").unwrap()].chars().count() + 1;
    let out = render_text(&[d], &sources);
    assert!(out.contains(&format!("--> u.wpx:2:{}", expected_col)), "unicode col {}:\n{}", expected_col, out);
}

#[test]
fn json_rendering_escapes_and_fields() {
    let (sources, src) = sources1();
    let start = src.find("\"hi\"").unwrap();
    let mut d = diag("E-WPX230", Severity::Error, Span::new(1, start as u32, (start + 4) as u32), Some("expected int"));
    d.message = "type \"mismatch\" here".to_string();
    let out = render_json(&[d], &sources);
    assert!(out.contains("\"severity\":\"error\""), "json:\n{}", out);
    assert!(out.contains("\"code\":\"E-WPX230\""), "json code:\n{}", out);
    assert!(out.contains("\"line\":2"), "json line:\n{}", out);
    assert!(out.contains("\\\"mismatch\\\""), "json escaping:\n{}", out);
    assert!(out.contains("\"hint\":\"expected int\""), "json hint:\n{}", out);
    assert!(out.contains("\"phase\":\"check\""), "json phase:\n{}", out);
}

#[test]
fn sorting_by_file_order_offset_code() {
    let mut ds = vec![
        diag("E-WPX230", Severity::Error, Span::new(2, 10, 11), None),
        diag("E-WPX231", Severity::Error, Span::new(1, 30, 31), None),
        diag("E-WPX230", Severity::Error, Span::new(1, 5, 6), None),
        diag("E-WPX230", Severity::Error, Span::new(1, 5, 9), None),
    ];
    sort_diagnostics(&mut ds, &[1, 2]);
    let codes: Vec<(&str, u32, u32)> = ds.iter().map(|d| (d.code.as_str(), d.spans[0].file_id, d.spans[0].start)).collect();
    assert_eq!(codes[0].1, 1);
    assert_eq!(codes[0].2, 5);
    assert_eq!(codes[1].2, 5);
    assert_eq!(codes[2].2, 30);
    assert_eq!(codes[3].1, 2);
}

#[test]
fn exit_codes_and_has_errors() {
    assert_eq!(exit_code(&[]), 0);
    let w = diag("E-WPX248", Severity::Warning, Span::new(1, 0, 1), None);
    assert_eq!(exit_code(std::slice::from_ref(&w)), 0);
    assert!(!has_errors(std::slice::from_ref(&w)));
    let e = diag("E-WPX230", Severity::Error, Span::new(1, 0, 1), None);
    assert_eq!(exit_code(&[w, e.clone()]), 1);
    assert!(has_errors(std::slice::from_ref(&e)));
}
