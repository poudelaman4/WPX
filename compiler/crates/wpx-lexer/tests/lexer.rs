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
