use wpx_diagnostics::Diagnostic;
use wpx_resolve::{resolve_project, PackageInput, PackageKind, RegistrationKind, ResolvedProject, SourceFile};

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

fn pkg(id: &str, kind: PackageKind, entry: &str, files: &[(&str, &str)]) -> PackageInput {
    PackageInput {
        id: id.to_string(),
        slug: id.to_string(),
        kind,
        entry: entry.to_string(),
        files: files.iter().map(|(p, s)| SourceFile { path: p.to_string(), source: s.to_string() }).collect(),
        strict_capabilities: false,
    }
}

fn app_pkg(files: &[(&str, &str)]) -> PackageInput {
    pkg("app", PackageKind::App, "main.wpx", files)
}

fn run(pkgs: Vec<PackageInput>) -> Result<ResolvedProject, Vec<Diagnostic>> {
    resolve_project("app", &pkgs)
}

fn codes_of(res: &Result<ResolvedProject, Vec<Diagnostic>>) -> Vec<String> {
    match res {
        Ok(p) => p.diagnostics.iter().map(|d| d.code.clone()).collect(),
        Err(ds) => ds.iter().map(|d| d.code.clone()).collect(),
    }
}

fn assert_ok(pkgs: Vec<PackageInput>) {
    match run(pkgs) {
        Ok(p) => assert!(p.diagnostics.is_empty(), "expected clean Ok, got {:?}", p.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>()),
        Err(ds) => panic!("expected Ok, got {:?}", ds.iter().map(|d| (d.code.clone(), d.message.clone())).collect::<Vec<_>>()),
    }
}

fn assert_has(pkgs: Vec<PackageInput>, code: &str) {
    let res = run(pkgs);
    let cs = codes_of(&res);
    assert!(cs.iter().any(|c| c == code), "expected {} in {:?}\nerr={:?}", code, cs, match &res { Err(ds) => ds.iter().map(|d| (d.code.clone(), d.message.clone())).collect::<Vec<_>>(), Ok(p) => p.diagnostics.iter().map(|d| (d.code.clone(), d.message.clone())).collect::<Vec<_>>() });
}

fn app1(main: String) -> Vec<PackageInput> {
    vec![app_pkg(&[("main.wpx", &main)])]
}

#[test]
fn valid_scopes_shadowing_and_module_const() {
    let main = app_main(r#"
const BASE = 10

fn adjust(value: int): int {
    let result = value
    if result > BASE {
        let result = BASE
        return result
    }
    return result
}
"#);
    assert_ok(app1(main));
}

#[test]
fn valid_short_circuit_examples() {
    let main = app_main(r#"
fn first_or_default(xs: list<int>): int {
    return xs.get(0) ?? 0
}

fn allowed(user_id: int?): bool {
    return user_id != null && is_active(user_id)
}
"#);
    assert_ok(app1(main));
}

#[test]
fn valid_path_params_endpoint() {
    let main = app_main(r#"
endpoint GET "/students/{id}" {
    permission: capability("edit_posts")
    params: { verbose: string = "0" }

    let student_id = int(id)
    if student_id == null {
        return failure("invalid_id", "Student id must be an integer.")
    }
    return Student.find_or_fail(student_id)?
}
"#);
    assert_ok(app1(main));
}

#[test]
fn valid_hook_and_filter() {
    let main = app_main(r#"
hook save_post(post_id: int) {
    if get_post_type(post_id) == "student" {
        match Student.refresh(post_id) {
            success(_) => {},
            failure(e) => { error_log(e.message) },
        }
    }
}

filter the_title(title: string, post_id: int): string {
    if get_post_type(post_id) != "student" {
        return title
    }
    return title + " (Student)"
}
"#);
    assert_ok(app1(main));
}

#[test]
fn valid_admin_template_pairing() {
    let main = app_main(r#"
admin_page "students" {
    title: "Students"
    permission: capability("edit_posts")
    menu { label: "Students", position: 20, icon: "dashicons-groups" }

    content {
        table of Student.all()
            .order(Student.created_at, Order.desc)
            .limit(50) as student
        columns {
            td { student.name }
            td { student.email }
        }
    }
}
"#);
    assert_ok(app1(main));
}

#[test]
fn valid_transaction_enroll() {
    let main = app_main(r#"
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

    return success(Enrollment.of(student_id, course_id))
}
"#);
    assert_ok(app1(main));
}

#[test]
fn valid_registration_order_depth_first() {
    let main = app_main(r#"
endpoint GET "/main" {
    permission: public
    return "main"
}
"#);
    let with_import = format!("import \"a.wpx\"\n{}", main);
    let a = r#"import "b.wpx"

endpoint GET "/a" {
    permission: public
    return "a"
}
"#;
    let b = r#"endpoint GET "/b" {
    permission: public
    return "b"
}
"#;
    let res = run(vec![app_pkg(&[("main.wpx", &with_import), ("a.wpx", a), ("b.wpx", b)])]).expect("expected Ok");
    let paths: Vec<&str> = res.registrations.iter().map(|r| r.path.as_str()).collect();
    assert_eq!(paths, vec!["b.wpx", "a.wpx", "main.wpx"]);
    assert!(res.registrations.iter().all(|r| r.kind == RegistrationKind::Endpoint));
}

#[test]
fn valid_named_import_same_package() {
    let models = r#"pub model Student {
    storage: table
    table: "students"
    id: int { primary }
    name: string
}
"#;
    let main_decl = format!("import {{ Student }} from \"models.wpx\"\n{}", app_main(r#"
fn get_one(id: int) {
    return Student.find(id)
}
"#));
    assert_ok(vec![app_pkg(&[("main.wpx", &main_decl), ("models.wpx", models)])]);
}

#[test]
fn warning_unreachable_file() {
    let main = app_main("fn f(): int { return 1 }\n");
    let orphan = "fn g(): int { return 2 }\n";
    let res = run(vec![app_pkg(&[("main.wpx", &main), ("orphan.wpx", orphan)])]).expect("warnings ok");
    assert!(res.diagnostics.iter().any(|d| d.code == "E-WPX249"));
}

#[test]
fn warning_named_import_registrable() {
    let eps = r#"endpoint GET "/x" {
    permission: public
    return "x"
}
"#;
    let main_decl = format!("import {{ f }} from \"eps.wpx\"\n{}", app_main("fn f2(): int { return 1 }\n"));
    let eps2 = format!("{}\nfn f(): int {{ return 1 }}\n", eps);
    let res = run(vec![app_pkg(&[("main.wpx", &main_decl), ("eps.wpx", &eps2)])]).expect("warnings ok");
    assert!(res.diagnostics.iter().any(|d| d.code == "E-WPX248"));
    assert!(res.registrations.is_empty());
}

#[test]
fn valid_library_pub_import() {
    let lib = r#"pub model Student {
    storage: table
    table: "students"
    id: int { primary }
    name: string
}

fn helper(): int {
    return 1
}
"#;
    let main_decl = format!("import {{ Student }} from \"acme/core\"\n{}", app_main("fn get_one(id: int) { return Student.find(id) }\n"));
    assert_ok(vec![
        app_pkg(&[("main.wpx", &main_decl)]),
        pkg("acme/core", PackageKind::Library, "lib.wpx", &[("lib.wpx", lib)]),
    ]);
}

#[test]
fn invalid_same_scope_redeclaration() {
    let main = app_main("fn f(): int {\n let x = 1\n let x = 2\n return x\n}\n");
    assert_has(app1(main), "E-WPX221");
}

#[test]
fn invalid_assign_const() {
    let main = app_main("fn f(): int {\n const N = 1\n N = 2\n return N\n}\n");
    assert_has(app1(main), "E-WPX221");
}

#[test]
fn invalid_bare_field_name() {
    let main = app_main(r#"
model Student {
    storage: table
    table: "students"
    id: int { primary }
    name: string
}

fn get_name(): string {
    return name
}
"#);
    assert_has(app1(main), "E-WPX221");
}

#[test]
fn invalid_assign_paginate_local() {
    let main = app_main(r#"
endpoint GET "/items" {
    permission: public
    paginate: default 20, max 50
    page = 2
    return page
}
"#);
    assert_has(app1(main), "E-WPX221");
}

#[test]
fn invalid_params_bool() {
    let main = app_main(r#"
endpoint GET "/x" {
    permission: public
    params: { flag: bool = false }
    return flag
}
"#);
    assert_has(app1(main), "E-WPX222");
}

#[test]
fn invalid_params_page_with_paginate() {
    let main = app_main(r#"
endpoint GET "/x" {
    permission: public
    paginate: default 20, max 50
    params: { page: int = 1 }
    return page
}
"#);
    assert_has(app1(main), "E-WPX222");
}

#[test]
fn invalid_duplicate_path_placeholder() {
    let main = app_main(r#"
endpoint GET "/x/{id}/{id}" {
    permission: public
    return id
}
"#);
    assert_has(app1(main), "E-WPX223");
}

#[test]
fn invalid_path_params_collision() {
    let main = app_main(r#"
endpoint GET "/x/{id}" {
    permission: public
    params: { id: string }
    return id
}
"#);
    assert_has(app1(main), "E-WPX223");
}

#[test]
fn invalid_break_outside_loop() {
    let main = app_main("fn f() {\n break\n}\n");
    assert_has(app1(main), "E-WPX224");
}

#[test]
fn invalid_missing_return_fn() {
    let main = app_main("fn f(): int {\n let x = 1\n}\n");
    assert_has(app1(main), "E-WPX225");
}

#[test]
fn invalid_missing_return_filter() {
    let main = app_main("filter f(s: string): string {\n if s == \"\" { return s }\n}\n");
    assert_has(app1(main), "E-WPX225");
}

#[test]
fn invalid_header_missing_slug() {
    let main = r#"plugin Demo {
    header {
        name: "Demo"
        version: "0.1.0"
        requires: php ">=8.3", wordpress ">=6.5"
        api: version "v1"
    }
    fn f(): int { return 1 }
}
"#;
    assert_has(app1(main.to_string()), "E-WPX226");
}

#[test]
fn invalid_model_no_storage() {
    let main = app_main("model Student {\n id: int { primary }\n}\n");
    assert_has(app1(main), "E-WPX227");
}

#[test]
fn invalid_model_no_primary() {
    let main = app_main(r#"
model Student {
    storage: table
    table: "students"
    name: string
}
"#);
    assert_has(app1(main), "E-WPX227");
}

#[test]
fn invalid_model_default_plus_auto() {
    let main = app_main(r#"
model Student {
    storage: table
    table: "students"
    id: int { primary }
    balance: decimal { default: "0", auto: now }
}
"#);
    assert_has(app1(main), "E-WPX227");
}

#[test]
fn invalid_paginate_bounds() {
    let main = app_main(r#"
endpoint GET "/x" {
    permission: public
    paginate: default 100, max 50
    return page
}
"#);
    assert_has(app1(main), "E-WPX228");
}

#[test]
fn invalid_columns_without_table() {
    let main = app_main(r#"
admin_page "x" {
    title: "X"
    permission: capability("edit_posts")
    content {
        columns {
            td { x }
        }
    }
}
"#);
    assert_has(app1(main), "E-WPX229");
}

#[test]
fn invalid_table_without_columns() {
    let main = app_main(r#"
admin_page "x" {
    title: "X"
    permission: capability("edit_posts")
    content {
        table of Student.all().limit(5) as s
    }
}
"#);
    assert_has(app1(main), "E-WPX229");
}

#[test]
fn invalid_module_initializer_nonconstant() {
    let main = app_main("const X = Student.count()\n");
    assert_has(app1(main), "E-WPX237");
}

#[test]
fn invalid_lock_outside_transaction() {
    let main = app_main("fn f(id: int) {\n let s = Student.lock(id)\n}\n");
    assert_has(app1(main), "E-WPX238");
}

#[test]
fn invalid_page_and_limit() {
    let main = app_main("fn f(): int {\n return Student.all().page(1, 10).limit(5)\n}\n");
    assert_has(app1(main), "E-WPX238");
}

#[test]
fn invalid_second_select() {
    let main = app_main("fn f(): int {\n return Student.all().select(Student.id).select(Student.name)\n}\n");
    assert_has(app1(main), "E-WPX238");
}

#[test]
fn invalid_unknown_constraint() {
    let main = app_main(r#"
endpoint POST "/x" {
    permission: public
    csrf: core
    validate {
        name: required min(1)
    }
    return validated()
}
"#);
    assert_has(app1(main), "E-WPX239");
}

#[test]
fn invalid_sanitize_key_not_validated() {
    let main = app_main(r#"
endpoint POST "/x" {
    permission: public
    csrf: core
    sanitize {
        nick: trim
    }
    validate {
        name: required string
    }
    return validated()
}
"#);
    assert_has(app1(main), "E-WPX239");
}

#[test]
fn invalid_circular_import() {
    let main_decl = format!("import \"a.wpx\"\n{}", app_main("fn f(): int { return 1 }\n"));
    let a = "import \"b.wpx\"\nfn ga(): int { return 1 }\n";
    let b = "import \"a.wpx\"\nfn gb(): int { return 1 }\n";
    assert_has(vec![app_pkg(&[("main.wpx", &main_decl), ("a.wpx", a), ("b.wpx", b)])], "E-WPX240");
}

#[test]
fn invalid_duplicate_symbol() {
    let model_a = r#"model Student {
    storage: table
    table: "students_a"
    id: int { primary }
}
"#;
    let model_b = r#"model Student {
    storage: table
    table: "students_b"
    id: int { primary }
}
"#;
    let main_decl = format!("import \"a.wpx\"\nimport \"b.wpx\"\n{}", app_main("fn f(): int { return 1 }\n"));
    assert_has(vec![app_pkg(&[("main.wpx", &main_decl), ("a.wpx", model_a), ("b.wpx", model_b)])], "E-WPX241");
}

#[test]
fn invalid_unresolved_import() {
    let main_decl = format!("import \"missing.wpx\"\n{}", app_main("fn f(): int { return 1 }\n"));
    assert_has(app1(main_decl), "E-WPX242");
}

#[test]
fn invalid_non_pub_cross_package() {
    let lib = "fn helper(): int { return 1 }\n";
    let main_decl = format!("import {{ helper }} from \"acme/core\"\n{}", app_main("fn f(): int { return helper() }\n"));
    assert_has(vec![app_pkg(&[("main.wpx", &main_decl)]), pkg("acme/core", PackageKind::Library, "lib.wpx", &[("lib.wpx", lib)])], "E-WPX245");
}

#[test]
fn invalid_app_entry_without_plugin() {
    assert_has(vec![app_pkg(&[("main.wpx", "fn f(): int { return 1 }\n")])], "E-WPX246");
}

#[test]
fn invalid_library_endpoint() {
    let lib = r#"pub model Student {
    storage: table
    table: "students"
    id: int { primary }
}

endpoint GET "/lib" {
    permission: public
    return "x"
}
"#;
    let main_decl = format!("import {{ Student }} from \"acme/core\"\n{}", app_main("fn f(): int { return 1 }\n"));
    assert_has(vec![app_pkg(&[("main.wpx", &main_decl)]), pkg("acme/core", PackageKind::Library, "lib.wpx", &[("lib.wpx", lib)])], "E-WPX250");
}

#[test]
fn invalid_artifact_global_collision() {
    let a = r#"model Alpha {
    storage: table
    table: "students"
    id: int { primary }
}
"#;
    let b = r#"model Beta {
    storage: table
    table: "students"
    id: int { primary }
}
"#;
    let main_decl = format!("import \"a.wpx\"\nimport \"b.wpx\"\n{}", app_main("fn f(): int { return 1 }\n"));
    assert_has(vec![app_pkg(&[("main.wpx", &main_decl), ("a.wpx", a), ("b.wpx", b)])], "E-WPX251");
}

#[test]
fn invalid_nested_transaction() {
    let main = app_main("fn f() {\n transaction {\n transaction {\n }\n }\n}\n");
    assert_has(app1(main), "E-WPX219");
}

#[test]
fn invalid_bare_result_call() {
    let main = app_main(r#"
model Student {
    storage: table
    table: "students"
    id: int { primary }
}

fn f(student: Student) {
    student.save()
}
"#);
    assert_has(app1(main), "E-WPX213");
}

#[test]
fn invalid_question_on_find() {
    let main = app_main("fn f(): Result<int> {\n return Student.find(1)?\n}\n");
    assert_has(app1(main), "E-WPX220");
}

#[test]
fn invalid_template_return() {
    let main = app_main("fn f(): string {\n return template { return \"x\" }\n}\n");
    assert_has(app1(main), "E-WPX256");
}

#[test]
fn warning_unsafe_in_template() {
    let main = app_main("fn f(): string {\n return template { unsafe php { echo \"x\"; } }\n}\n");
    let res = run(app1(main)).expect("warnings ok");
    assert!(res.diagnostics.iter().any(|d| d.code == "E-WPX257"));
}

#[test]
fn invalid_endpoint_no_permission() {
    let main = app_main(r#"
endpoint GET "/x" {
    return "x"
}
"#);
    assert_has(app1(main), "E-WPX201");
}

#[test]
fn invalid_block_no_permission() {
    let main = app_main(r#"
block "demo/card" {
    title: "Card"
    render(attributes) {
        return ""
    }
}
"#);
    assert_has(app1(main), "E-WPX201");
}

#[test]
fn invalid_create_missing_required_field() {
    let main = app_main(r#"
model Student {
    storage: table
    table: "students"
    id: int { primary }
    name: string
    nickname: string
}

fn f(): Result<Student> {
    return Student.create({ name: "x" })?
}
"#);
    assert_has(app1(main), "E-WPX216");
}

#[test]
fn invalid_unbounded_endpoint_list() {
    let main = app_main(r#"
endpoint GET "/students" {
    permission: public
    return Student.all()
}
"#);
    assert_has(app1(main), "E-WPX214");
}

#[test]
fn invalid_mutating_endpoint_no_csrf() {
    let main = app_main(r#"
endpoint POST "/x" {
    permission: public
    return "x"
}
"#);
    assert_has(app1(main), "E-WPX215");
}

#[test]
fn invalid_validated_without_validate_block() {
    let main = app_main(r#"
endpoint GET "/x" {
    permission: public
    return validated()
}
"#);
    assert_has(app1(main), "E-WPX221");
}

#[test]
fn warning_library_unsafe_registration_scan() {
    let lib = "pub fn helper(): int {\n    unsafe php {\n        register_rest_route('x', '/y');\n        return 1;\n    }\n}\n";
    let main_decl = format!("import {{ helper }} from \"acme/core\"\n{}", app_main("fn f(): int { return helper() }\n"));
    let res = run(vec![app_pkg(&[("main.wpx", &main_decl)]), pkg("acme/core", PackageKind::Library, "lib.wpx", &[("lib.wpx", lib)])]).expect("warnings ok");
    assert!(res.diagnostics.iter().any(|d| d.code == "E-WPX258"), "expected E258 warning, got {:?}", res.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
}
