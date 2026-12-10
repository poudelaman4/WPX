use wpx_check::check_project;
use wpx_diagnostics::Diagnostic;
use wpx_resolve::{PackageInput, PackageKind, ResolvedProject, SourceFile};

const HEADER: &str = r#"header {
        name: "Demo"
        slug: "demo"
        version: "0.1.0"
        requires: php ">=8.3", wordpress ">=6.5"
        api: version "v1"
    }"#;

fn app_main(decls: &str) -> String {
    format!("plugin Demo {{\n    {}\n{}\n}}\n", HEADER, decls)
}

const STUDENT_MODEL: &str = r#"
model Student {
    storage: table
    table: "students"
    id: int { primary }
    name: string
    email: email
    status: string { default: "active" }
}
"#;

fn run(main: String) -> Result<ResolvedProject, Vec<Diagnostic>> {
    let pkgs = vec![PackageInput {
        id: "app".to_string(),
        slug: "app".to_string(),
        kind: PackageKind::App,
        entry: "main.wpx".to_string(),
        files: vec![SourceFile { path: "main.wpx".to_string(), source: main }],
        strict_capabilities: false,
    }];
    check_project("app", &pkgs)
}

fn assert_ok(main: String) {
    match run(main) {
        Ok(p) => assert!(p.diagnostics.is_empty(), "expected clean, got {:?}", p.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>()),
        Err(ds) => panic!("expected Ok, got {:?}", ds.iter().map(|d| (d.code.clone(), d.message.clone())).collect::<Vec<_>>()),
    }
}

fn assert_has(main: String, code: &str) {
    let res = run(main);
    let cs = match &res {
        Ok(p) => p.diagnostics.iter().map(|d| d.code.clone()).collect::<Vec<_>>(),
        Err(ds) => ds.iter().map(|d| d.code.clone()).collect(),
    };
    assert!(cs.iter().any(|c| c == code), "expected {} in {:?}\nfull={:?}", code, cs, match &res { Err(ds) => ds.iter().map(|d| (d.code.clone(), d.message.clone())).collect::<Vec<_>>(), Ok(p) => p.diagnostics.iter().map(|d| (d.code.clone(), d.message.clone())).collect::<Vec<_>>() });
}

#[test]
fn valid_int_min_literal() {
    assert_ok(app_main("fn f(): int {\n return -9223372036854775808\n}\n"));
    assert_ok(app_main("fn f(): int {\n let x = -9223372036854775808\n return 0\n}\n"));
}

#[test]
fn invalid_positive_overflow_literal() {
    assert_has(app_main("fn f(): int {\n return 9223372036854775808\n}\n"), "E-WPX100");
    assert_has(app_main("fn f(): int {\n return -99999999999999999999\n}\n"), "E-WPX100");
}

#[test]
fn narrowing_invalidated_by_nullable_assign() {
    assert_has(app_main("fn f(x: int?, y: int?): int {\n if x == null { return 0 }\n x = y\n return x\n}\n"), "E-WPX231");
}

#[test]
fn narrowing_restored_by_nonnull_assign() {
    assert_ok(app_main("fn f(x: int?): int {\n x = 5\n return x\n}\n"));
}

#[test]
fn invalid_try_on_nullable_get() {
    assert_has(app_main("fn f(): Result<int> {\n let xs = [1]\n return xs.get(0)?\n}\n"), "E-WPX220");
}

#[test]
fn valid_coalesce_chain() {
    assert_ok(app_main("fn f(a: int?, b: int?, c: int): int {\n return a ?? b ?? c\n}\n"));
}

#[test]
fn valid_match_arm_promotion_to_decimal() {
    assert_ok(app_main("fn f(s: string): decimal {\n return match s {\n \"a\" => 1,\n _ => decimal(\"2\")\n }\n}\n"));
}

#[test]
fn invalid_decimal_literal_zero_divisor() {
    assert_has(app_main("fn f(a: decimal): decimal {\n return a / decimal(\"0.0\")\n}\n"), "E-WPX232");
}

#[test]
fn valid_param_division() {
    assert_ok(app_main("fn f(a: int, b: int): int {\n return a / b\n}\n"));
}

#[test]
fn invalid_required_after_optional_param() {
    assert_has(app_main("fn f(a: int = 1, b: int): int { return b }\n"), "E-WPX260");
}

#[test]
fn invalid_required_after_optional_field() {
    assert_has(app_main("class C {\n let a: int = 1\n let b: int\n}\nfn f(): int { return 1 }\n"), "E-WPX260");
}

#[test]
fn invalid_create_string_into_email_field() {
    assert_has(app_main(&format!("{}\nfn f(s: string): Result<Student> {{\n return Student.create({{ name: \"A\", email: s }})\n}}\n", STUDENT_MODEL)), "E-WPX230");
}

#[test]
fn invalid_unknown_method_on_model_instance() {
    assert_has(app_main(&format!("{}\nfn f(s: Student): int {{\n return s.nope()\n}}\n", STUDENT_MODEL)), "E-WPX230");
}

#[test]
fn invalid_where_plain_bool() {
    assert_has(app_main(&format!("{}\nfn f(flag: bool): int {{\n let q = Student.all().where(flag)\n return 1\n}}\n", STUDENT_MODEL)), "E-WPX230");
}

#[test]
fn invalid_order_bad_direction() {
    assert_has(app_main(&format!("{}\nfn f(): int {{\n let q = Student.all().order(Student.id, Order.up)\n return 1\n}}\n", STUDENT_MODEL)), "E-WPX230");
}

#[test]
fn invalid_list_index_read_nullable() {
    assert_has(app_main("fn f(xs: list<int>): int {\n return xs[0]\n}\n"), "E-WPX231");
}

#[test]
fn invalid_map_assign_wrong_value_type() {
    assert_has(app_main("fn f(m: map<string, int>): int {\n m[\"a\"] = \"x\"\n return 1\n}\n"), "E-WPX230");
}

#[test]
fn invalid_void_value_initializer() {
    assert_has(app_main("fn g(): void {\n}\nfn f(): int {\n let x = g()\n return 1\n}\n"), "E-WPX230");
}
