use wpx_lexer::{Lexer, TokenKind};

fn kinds(src: &str) -> Vec<TokenKind> {
    Lexer::lex(src, 1).tokens.iter().map(|t| t.kind.clone()).collect()
}

#[test]
fn newline_suppressed_before_dot_chain() {
    let mut ks = kinds("fn f() {\nreturn a\n.b()\n}");
    ks.retain(|k| *k != TokenKind::Eof);
    assert!(!ks.iter().any(|k| *k == TokenKind::Newline), "expected interior newlines suppressed, got {:?}", ks);
}

#[test]
fn newline_kept_before_signed_literal() {
    let ks = kinds("fn f() {\na\n-1\n}\n");
    assert!(ks.iter().any(|k| *k == TokenKind::Newline), "expected a kept newline, got {:?}", ks);
}

#[test]
fn keywords_are_distinct_from_idents() {
    let ks = kinds("let header = 1\n");
    assert!(ks.iter().any(|k| matches!(k, TokenKind::Keyword(wpx_lexer::keyword::Keyword::Let))));
    assert!(ks.iter().any(|k| matches!(k, TokenKind::Ident(s) if s == "header")));
}

#[test]
fn double_gt_is_two_tokens_for_nested_generics() {
    let ks = kinds("fn f(x: Result<map<string, decimal>>) {}\n");
    let gt_count = ks.iter().filter(|k| **k == TokenKind::Gt).count();
    assert_eq!(gt_count, 2, "got {:?}", ks);
}

fn diag_codes(src: &str) -> Vec<String> {
    Lexer::lex(src, 1).diagnostics.iter().map(|d| d.code.clone()).collect()
}

#[test]
fn unicode_escape_boundaries() {
    assert!(diag_codes(r#""\u{10FFFF}""#).is_empty(), "max scalar should parse: {:?}", diag_codes(r#""\u{10FFFF}""#));
    assert!(diag_codes(r#""\u{110000}""#).contains(&"E-WPX106".to_string()), "above max scalar: {:?}", diag_codes(r#""\u{110000}""#));
    assert!(diag_codes(r#""\u{D800}""#).contains(&"E-WPX106".to_string()), "surrogate: {:?}", diag_codes(r#""\u{D800}""#));
    assert!(diag_codes(r#""\u{}""#).contains(&"E-WPX106".to_string()), "empty escape: {:?}", diag_codes(r#""\u{}""#));
    assert!(diag_codes(r#""\u{1F600}""#).is_empty(), "emoji escape: {:?}", diag_codes(r#""\u{1F600}""#));
}

#[test]
fn string_escape_cooked_values() {
    let lexed = Lexer::lex(r#""a\nb\t\"c\\""#, 1);
    assert!(lexed.diagnostics.is_empty(), "{:?}", lexed.diagnostics);
    let tok = &lexed.tokens[0];
    assert_eq!(tok.kind, TokenKind::Str("a\nb\t\"c\\".to_string()));
}

#[test]
fn numeric_forms_rejected() {
    assert!(diag_codes("let x = 0x10").contains(&"E-WPX110".to_string()), "hex: {:?}", diag_codes("let x = 0x10"));
    assert!(diag_codes("let x = 1e3").contains(&"E-WPX110".to_string()), "exp: {:?}", diag_codes("let x = 1e3"));
    assert!(diag_codes("let x = 1_000").contains(&"E-WPX110".to_string()), "separator: {:?}", diag_codes("let x = 1_000"));
    assert!(diag_codes("let x = 2x").contains(&"E-WPX107".to_string()), "digit-letter: {:?}", diag_codes("let x = 2x"));
    assert!(diag_codes("let x = 007").is_empty(), "leading zeros ok: {:?}", diag_codes("let x = 007"));
}

#[test]
fn bom_and_crlf_handling() {
    assert!(diag_codes("\u{feff}fn f() {}").is_empty(), "BOM: {:?}", diag_codes("\u{feff}fn f() {}"));
    let ks = kinds("fn f() {}\r\nfn g() {}\r\n");
    assert_eq!(ks.iter().filter(|k| **k == TokenKind::Newline).count(), 2, "CRLF newlines: {:?}", ks);
}

#[test]
fn unterminated_block_comment() {
    let codes = diag_codes("/* oops");
    assert!(codes.contains(&"E-WPX117".to_string()), "block comment: {:?}", codes);
    let ks = kinds("/* oops");
    assert_eq!(ks.last(), Some(&TokenKind::Eof));
}
