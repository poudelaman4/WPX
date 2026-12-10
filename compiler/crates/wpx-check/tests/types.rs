use wpx_diagnostics::Diagnostic;
use wpx_check::check_project;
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
    status: string
    balance: decimal
    created_at: datetime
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

fn codes_of(res: &Result<ResolvedProject, Vec<Diagnostic>>) -> Vec<String> {
    match res {
        Ok(p) => p.diagnostics.iter().map(|d| d.code.clone()).collect(),
        Err(ds) => ds.iter().map(|d| d.code.clone()).collect(),
    }
}

fn assert_ok(main: String) {
    match run(main) {
        Ok(p) => assert!(p.diagnostics.is_empty(), "expected clean, got {:?}", p.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>()),
        Err(ds) => panic!("expected Ok, got {:?}", ds.iter().map(|d| (d.code.clone(), d.message.clone())).collect::<Vec<_>>()),
    }
}

fn assert_has(main: String, code: &str) {
    let res = run(main);
    let cs = codes_of(&res);
    assert!(cs.iter().any(|c| c == code), "expected {} in {:?}\nfull={:?}", code, cs, match &res { Err(ds) => ds.iter().map(|d| (d.code.clone(), d.message.clone())).collect::<Vec<_>>(), Ok(p) => p.diagnostics.iter().map(|d| (d.code.clone(), d.message.clone())).collect::<Vec<_>>() });
}

#[test]
fn valid_narrowing_guard_trace() {
    let main = app_main(&format!(r#"{}
fn student_name(student_id: int): string? {{
    let student = Student.find(student_id)
    if student == null {{
        return null
    }}
    return student.name
}}
"#, STUDENT_MODEL));
    assert_ok(main);
}

#[test]
fn valid_transaction_enroll_adapted() {
    let main = app_main(r#"
model Student {
    storage: table
    table: "students"
    id: int { primary }
    balance: decimal
}

model Course {
    storage: table
    table: "courses"
    id: int { primary }
    fee: decimal
}

model Enrollment {
    storage: table
    table: "enrollments"
    id: int { primary }
    student: int
    course: int
}

fn enroll(student_id: int, course_id: int): Result<Enrollment> {
    transaction {
        let student = Student.lock(student_id)?
        let course = Course.find_or_fail(course_id)?

        if student.balance < course.fee {
            return failure("insufficient_balance", "Insufficient balance.")
        }

        student.balance = student.balance - course.fee
        student.save()?
        Enrollment.create({
            student: student.id,
            course: course.id,
        })?
    }

    return success(Enrollment.find_or_fail(student_id)?)
}
"#);
    assert_ok(main);
}

#[test]
fn valid_class_construction() {
    let main = app_main(r#"
class Invoice {
    let number: string
    let amount: decimal
    let paid: bool = false

    fn mark_paid(): void {
        self.paid = true
    }
}

fn demo(): bool {
    let inv = Invoice("INV-1", decimal("100"))
    inv.mark_paid()
    return inv.paid
}
"#);
    assert_ok(main);
}

#[test]
fn valid_query_select_endpoint() {
    let main = app_main(&format!(r#"{}
endpoint GET "/students" {{
    permission: capability("edit_posts")
    paginate: default 20, max 50
    return Student.where(Student.status == "active")
        .select(Student.id, Student.name, Student.email)
        .order(Student.created_at, Order.desc)
        .page(page, per_page)
}}
"#, STUDENT_MODEL));
    assert_ok(main);
}

#[test]
fn valid_path_param_conversion() {
    let main = app_main(&format!(r#"{}
endpoint GET "/students/{{id}}" {{
    permission: capability("edit_posts")
    let student_id = int(id)
    if student_id == null {{
        return failure("invalid_id", "Student id must be an integer.")
    }}
    return Student.find_or_fail(student_id)?
}}
"#, STUDENT_MODEL));
    assert_ok(main);
}

#[test]
fn valid_match_result_patterns() {
    let main = app_main(&format!(r#"{}
fn describe(student_id: int): string {{
    return match Student.find_or_fail(student_id) {{
        success(s) => s.name,
        failure(e) => "Error: " + e.message,
    }}
}}
"#, STUDENT_MODEL));
    assert_ok(main);
}

#[test]
fn valid_annotated_empty_map_loop() {
    let main = app_main(&format!(r#"{}
fn balance_report(ids: list<int>): Result<map<string, decimal>> {{
    let totals: map<string, decimal> = {{}}
    for id in ids {{
        let student = Student.find(id)
        if student == null {{ continue }}
        totals[student.name] = student.balance
    }}
    return success(totals)
}}
"#, STUDENT_MODEL));
    assert_ok(main);
}

#[test]
fn valid_post_validate_create() {
    let main = app_main(r#"
model Student {
    storage: table
    table: "students"
    id: int { primary }
    name: string
    email: email
    balance: decimal(10, 2) { default: "0" }
    status: string { default: "active" }
    created_at: datetime { auto: now }
}

endpoint POST "/students" {
    permission: capability("edit_posts")
    csrf: core
    sanitize {
        name: trim.strip_tags
        email: lower.trim
    }
    validate {
        name: required string(2, 100)
        email: required email
    }
    return Student.create(validated())
}
"#);
    assert_ok(main);
}

#[test]
fn valid_widening_refinement_and_coalesce() {
    let main = app_main(r#"
fn demo(a: int, b: email): string {
    let d: decimal = a
    let s: string = b
    let n: int? = a
    let m = n ?? 0
    return s + string(d)
}
"#);
    assert_ok(main);
}

#[test]
fn valid_literal_conversion_and_core_methods() {
    let main = app_main(r#"
fn f(s: string, xs: list<int>): int {
    let a = int(s)
    if a == null {
        return 0
    }
    let n = s.trim().length()
    let m = xs.get(a) ?? 0
    return n + m
}
"#);
    assert_ok(main);
}

#[test]
fn valid_bool_match_and_promotions() {
    let main = app_main(r#"
fn f(flag: bool): string {
    return match flag {
        true => "y",
        false => "n",
    }
}

fn g(): int {
    let xs = [1, 2]
    return xs.get(0) ?? 0
}
"#);
    assert_ok(main);
}

#[test]
fn valid_create_nullable_omitted() {
    let main = app_main(r#"
model Student {
    storage: table
    table: "students"
    id: int { primary }
    name: string
    note: string?
}

fn f(): Result<Student> {
    return Student.create({ name: "A" })
}
"#);
    assert_ok(main);
}

#[test]
fn valid_decimal_equality_and_division() {
    let main = app_main(r#"
fn f(b: decimal, a: int, c: int): bool {
    let scaled: decimal(10, 2) = b * b
    return b == 0 && true || a / c == 1
}
"#);
    assert_ok(main);
}

#[test]
fn valid_record_field_access() {
    let main = app_main(r#"
fn f(): string {
    let r = { name: "x" }
    return r.name
}
"#);
    assert_ok(main);
}

#[test]
fn invalid_string_into_int() {
    assert_has(app_main("fn f(): int {\n let x: int = \"hi\"\n return x\n}\n"), "E-WPX230");
}

#[test]
fn invalid_int_into_string() {
    assert_has(app_main("fn f(): string {\n let x: string = 1\n return x\n}\n"), "E-WPX230");
}

#[test]
fn invalid_string_into_email() {
    assert_has(app_main("fn f(s: string): string {\n let e: email = s\n return \"x\"\n}\n"), "E-WPX230");
}

#[test]
fn invalid_nullable_return() {
    assert_has(app_main("fn f(xs: list<int>): int {\n return xs.get(0)\n}\n"), "E-WPX231");
}

#[test]
fn invalid_nullable_arg() {
    assert_has(app_main("fn g(a: int): int { return a }\nfn f(x: int?): int {\n return g(x)\n}\n"), "E-WPX231");
}

#[test]
fn invalid_nullable_deref_find() {
    let main = app_main(&format!("{}\nfn f(): string {{\n return Student.find(1).name\n}}\n", STUDENT_MODEL));
    assert_has(main, "E-WPX231");
}

#[test]
fn invalid_truthiness_if() {
    let main = app_main(&format!("{}\nfn f(student: Student): int {{\n if student {{\n  return 1\n }}\n return 0\n}}\n", STUDENT_MODEL));
    assert_has(main, "E-WPX234");
}

#[test]
fn invalid_string_ordering() {
    let main = app_main(&format!("{}\nfn f(s: Student): bool {{\n return s.name < \"m\"\n}}\n", STUDENT_MODEL));
    assert_has(main, "E-WPX235");
}

#[test]
fn invalid_string_plus_int() {
    assert_has(app_main("fn f(s: string): string {\n return s + 1\n}\n"), "E-WPX230");
}

#[test]
fn invalid_const_div_zero() {
    assert_has(app_main("fn f(): int {\n let x = 1 / 0\n return x\n}\n"), "E-WPX232");
}

#[test]
fn invalid_int_literal_conversion() {
    assert_has(app_main("fn f(): int {\n let x = int(\"abc\")\n return 0\n}\n"), "E-WPX261");
}

#[test]
fn invalid_float_type() {
    assert_has(app_main("fn f(): int {\n let x: float = 1\n return x\n}\n"), "E-WPX259");
}

#[test]
fn invalid_list_void_return() {
    assert_has(app_main("fn f(): list<void> {\n return []\n}\n"), "E-WPX259");
}

#[test]
fn invalid_wrong_generic_arity() {
    assert_has(app_main("fn f(): int {\n let xs: list<int, string> = []\n return 1\n}\n"), "E-WPX259");
}

#[test]
fn invalid_constructor_too_few() {
    let main = app_main(r#"
class Invoice {
    let number: string
    let amount: decimal
}

fn f(): int {
    let inv = Invoice("INV-1")
    return 1
}
"#);
    assert_has(main, "E-WPX260");
}

#[test]
fn invalid_call_too_few() {
    assert_has(app_main("fn g(a: int, b: int): int { return a }\nfn f(): int {\n return g(1)\n}\n"), "E-WPX260");
}

#[test]
fn invalid_model_construction() {
    let main = app_main(&format!("{}\nfn f(): int {{\n let s = Student({{ name: \"A\" }})\n return 1\n}}\n", STUDENT_MODEL));
    assert_has(main, "E-WPX230");
}

#[test]
fn invalid_create_unknown_key() {
    let main = app_main(r#"
model Student {
    storage: table
    table: "students"
    id: int { primary }
    name: string { default: "n" }
}

fn f(): Result<Student> {
    return Student.create({ nam: "A" })?
}
"#);
    assert_has(main, "E-WPX230");
}

#[test]
fn invalid_create_duplicate_key() {
    let main = app_main(r#"
model Student {
    storage: table
    table: "students"
    id: int { primary }
    name: string
}

fn f(): Result<Student> {
    return Student.create({ name: "A", name: "B" })?
}
"#);
    assert_has(main, "E-WPX262");
}

#[test]
fn invalid_match_nonexhaustive_string() {
    assert_has(app_main("fn f(s: string): int {\n return match s {\n \"a\" => 1\n }\n}\n"), "E-WPX233");
}

#[test]
fn invalid_match_success_on_nullable() {
    let main = app_main(&format!("{}\nfn f(): string {{\n return match Student.find(1) {{\n success(s) => s.name,\n _ => \"x\",\n }}\n}}\n", STUDENT_MODEL));
    assert_has(main, "E-WPX230");
}

#[test]
fn invalid_select_duplicate_field() {
    let main = app_main(&format!(r#"{}
endpoint GET "/x" {{
    permission: public
    paginate: default 20, max 50
    return Student.all().select(Student.id, Student.id)
}}
"#, STUDENT_MODEL));
    assert_has(main, "E-WPX262");
}

#[test]
fn invalid_read_unselected_field() {
    let main = app_main(&format!(r#"{}
fn f(): string {{
    for row in Student.all().select(Student.id) {{
        return row.balance
    }}
    return ""
}}
"#, STUDENT_MODEL));
    assert_has(main, "E-WPX230");
}

#[test]
fn invalid_heterogeneous_list() {
    assert_has(app_main("fn f(): int {\n let xs = [1, \"x\"]\n return 1\n}\n"), "E-WPX230");
}

#[test]
fn invalid_contextless_empty() {
    assert_has(app_main("fn f(): int {\n let m = {{}}\n return 1\n}\n"), "E-WPX230");
}

#[test]
fn invalid_list_index_assignment() {
    assert_has(app_main("fn f(xs: list<int>) {\n xs[0] = 5\n}\n"), "E-WPX230");
}

#[test]
fn invalid_for_over_map() {
    assert_has(app_main("fn f(m: map<string, int>) {\n for k in m {\n }\n}\n"), "E-WPX230");
}

#[test]
fn invalid_bool_template_output() {
    assert_has(app_main("fn f(flag: bool): string {\n return template { flag }\n}\n"), "E-WPX230");
}

#[test]
fn invalid_postmeta_query_surface() {
    let main = app_main(r#"
postType "post" {
    label: "Posts"
    public: true
    show_ui: true
    supports: ["title"]
    show_in_rest: true
    rest_base: "posts"
}

model PostModel {
    storage: post_meta
    post_type: "post"
    status: string
}

fn f(): int {
    let q = PostModel.all()
    return 1
}
"#);
    assert_has(main, "E-WPX268");
}

#[test]
fn invalid_postmeta_lock() {
    let main = app_main(r#"
postType "post" {
    label: "Posts"
    public: true
    show_ui: true
    supports: ["title"]
    show_in_rest: true
    rest_base: "posts"
}

model PostModel {
    storage: post_meta
    post_type: "post"
    status: string
}

fn f(): int {
    transaction {
        let x = PostModel.lock(1)
    }
    return 1
}
"#);
    assert_has(main, "E-WPX268");
}

#[test]
fn invalid_unknown_string_method() {
    assert_has(app_main("fn f(s: string): int {\n return s.foo()\n}\n"), "E-WPX230");
}

#[test]
fn invalid_unannotated_failure() {
    assert_has(app_main("fn f(): int {\n let r = failure(\"x\", \"y\")\n return 1\n}\n"), "E-WPX230");
}

#[test]
fn invalid_match_arm_unify() {
    assert_has(app_main("fn f(s: string): int {\n return match s {\n \"a\" => 1,\n _ => \"x\",\n }\n}\n"), "E-WPX230");
}
