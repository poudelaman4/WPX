use wpx_parser::Parser;

#[test]
fn depth_nested_parens_200() {
    let inner = "1";
    let expr = format!("{}{}{}", "(".repeat(200), inner, ")".repeat(200));
    let src = format!("fn f(): int {{\n return {}\n}}\n", expr);
    let _ = Parser::parse(&src, 1);
}

#[test]
fn depth_long_binary_chain() {
    let terms: Vec<&str> = (0..2000).map(|_| "1").collect();
    let expr = terms.join(" + ");
    let src = format!("fn f(): int {{\n return {}\n}}\n", expr);
    let _ = Parser::parse(&src, 1);
}

#[test]
fn depth_nested_calls() {
    let mut expr = "x".to_string();
    for _ in 0..200 {
        expr = format!("f({})", expr);
    }
    let src = format!("fn f(a: int): int {{ return a }}\nfn g(x: int): int {{\n return {}\n}}\n", expr);
    let _ = Parser::parse(&src, 1);
}

#[test]
fn depth_template_nesting() {
    let mut inner = "x".to_string();
    for _ in 0..120 {
        inner = format!("div {{ {} }}", inner);
    }
    let src = format!(
        "fn f(): string {{\n return template {{\n {}\n }}\n}}\n",
        inner
    );
    let _ = Parser::parse(&src, 1);
}
