use wpx_parser::Parser;

fn ok(src: &str) {
    match Parser::parse(src, 1) {
        Ok(_) => {}
        Err(diags) => panic!("expected Ok, got {:?}\nsource:\n{}", diags.iter().map(|d| d.code.clone()).collect::<Vec<_>>(), src),
    }
}

fn codes(src: &str) -> Vec<String> {
    match Parser::parse(src, 1) {
        Ok(_) => vec![],
        Err(diags) => diags.iter().map(|d| d.code.clone()).collect(),
    }
}

fn has(src: &str, code: &str) {
    let cs = codes(src);
    assert!(cs.iter().any(|c| c == code), "expected {} in {:?}\nsource:\n{}", code, cs, src);
}

fn wrap_fn(body: &str) -> String {
    format!("fn f() {{\n{}\n}}\n", body)
}

#[test]
fn valid_minimal_plugin() {
    ok(r#"plugin Demo {
    header {
        name: "Demo"
        slug: "demo"
        version: "0.1.0"
        requires: php ">=8.1", wordpress ">=6.4"
        api: version "v1"
        drop_on_uninstall: false
    }

    fn hello(name: string): string {
        return "Hello " + name
    }
}
"#);
}

#[test]
fn valid_model_endpoint() {
    ok(r#"model Student {
    storage: table
    table: "students"

    id: int { primary }
    name: string { validate: required.length(2, 100) }
    email: email { validate: required }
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
}

#[test]
fn valid_multiline_chain() {
    ok(&wrap_fn(r#"return Student.where(Student.status == "active")
    .select(Student.id, Student.name, Student.email)
    .order(Student.created_at, Order.desc)
    .page(page, per_page)"#));
}

#[test]
fn valid_multiline_record_arg() {
    ok(&wrap_fn(r#"Enrollment.create({
    student: student.id,
    course: course.id,
})"#));
}

#[test]
fn valid_inline_if() {
    ok(&wrap_fn(r#"if student == null { return "" }"#));
}

#[test]
fn valid_match_empty_block() {
    ok(&wrap_fn(r#"match Student.refresh(post_id) {
    success(_) => {},
    failure(e) => { error_log(e.message) },
}"#));
}

#[test]
fn valid_unsafe_php_adversarial() {
    ok(r#"fn legacy_bonus(amount: decimal): decimal {
    unsafe php {
        // } ignored
        $text = "closing } inside a string";
        $doc = <<<TXT
        heredoc } line
        TXT;
        $legacy = new \LegacyCalculator();
        return $legacy->compute($amount);
    }
}
"#);
}

#[test]
fn valid_admin_template() {
    ok(r#"admin_page "students" {
    title: "Students"
    permission: capability("edit_posts")
    menu { label: "Students", position: 20, icon: "dashicons-groups" }

    content {
        table of Student.all()
            .order(Student.created_at, Order.desc)
            .limit(50) as student
        columns {
            td { student.name }
            td { link(student.email) }
            td { raw(student.bio_html) }
        }
    }
}
"#);
}

#[test]
fn valid_imports() {
    ok(r#"import "endpoints/students.wpx"
import { Student as CoreStudent } from "acme/student-core"
import { Student } from "../models/student.wpx"
"#);
}

#[test]
fn valid_posttype_model() {
    ok(r#"postType "student" {
    label: "Students"
    public: false
    show_ui: true
    supports: ["title", "editor"]
    show_in_rest: true
    rest_base: "students"
}

model StudentMeta {
    storage: post_meta
    post_type: "student"
    id: int { primary }
}
"#);
}

#[test]
fn valid_transaction() {
    ok(r#"fn enroll(student_id: int, course_id: int): Result<Enrollment> {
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
}

#[test]
fn valid_hook_init() {
    ok(r#"hook init {
    register_post_type("student", {
        label: "Students",
        public: false,
        show_ui: true,
        supports: ["title", "editor"],
        show_in_rest: true,
        rest_base: "students",
    })
}
"#);
}

#[test]
fn valid_block_template_attrs() {
    ok(r#"block "student-manager/student-card" {
    title: "Student Card"
    category: "widgets"
    permission: public

    attributes {
        studentId: int = 0
    }

    render(attributes) {
        let student = Student.find(attributes.studentId)
        if student == null {
            return ""
        }
        return template {
            div(class: "student-card", data-id: student.id, aria-label: "Student") {
                student.name
            }
        }
    }
}
"#);
}

#[test]
fn valid_endpoint_path_param() {
    ok(r#"endpoint GET "/students/{id}" {
    permission: capability("edit_posts")
    return Student.find_or_fail(id)?
}
"#);
}

#[test]
fn valid_discard_and_record_keys() {
    ok(r#"fn touch(student_id: int) {
    let _ = Student.refresh(student_id)
    let config = { class: "card", "data-id": 1 }
}
"#);
}

#[test]
fn invalid_semicolon() {
    has(&wrap_fn("let x = 1;"), "E-WPX102");
}

#[test]
fn invalid_two_statements_one_line() {
    has("fn f() { let x = 1 let y = 2 }\n", "E-WPX109");
}

#[test]
fn invalid_unterminated_string() {
    has("fn f() { let x = \"abc", "E-WPX101");
}

#[test]
fn invalid_single_quoted() {
    has(&wrap_fn("let x = 'abc'"), "E-WPX105");
}

#[test]
fn invalid_escape() {
    has(&wrap_fn(r#"let x = "a\q""#), "E-WPX106");
}

#[test]
fn invalid_hard_keyword_ident() {
    has(&wrap_fn("let class = 1"), "E-WPX108");
}

#[test]
fn invalid_float() {
    has(&wrap_fn("let x = 1.5"), "E-WPX110");
}

#[test]
fn invalid_dollar() {
    has(&wrap_fn("let x = $y"), "E-WPX111");
}

#[test]
fn invalid_php_attribute() {
    has("#[Route] fn f() {}\n", "E-WPX112");
}

#[test]
fn invalid_try_phpism() {
    has(&wrap_fn("try { }"), "E-WPX118");
}

#[test]
fn invalid_named_arg() {
    has(&wrap_fn("f(x: 1)"), "E-WPX117");
}

#[test]
fn invalid_block_comment() {
    has("/* comment */\nfn f() {}\n", "E-WPX117");
}

#[test]
fn invalid_statement_at_module() {
    has("foo()\n", "E-WPX114");
}

#[test]
fn invalid_unsafe_as_expr() {
    has(&wrap_fn("let x = unsafe php { return 1 }"), "E-WPX115");
}

#[test]
fn invalid_unbalanced() {
    has("fn f() {", "E-WPX116");
}

#[test]
fn invalid_php_tag_in_unsafe() {
    has(&wrap_fn("unsafe php { ?> }"), "E-WPX103");
}

#[test]
fn invalid_unterminated_unsafe() {
    has(&format!("fn f() {{\nunsafe php {{", ), "E-WPX104");
}

#[test]
fn invalid_unterminated_php_string() {
    has("fn f() {\nunsafe php { $s = \"x; }\n", "E-WPX119");
}

#[test]
fn invalid_model_members_one_line() {
    has("model M { id: int name: string }\n", "E-WPX109");
}

#[test]
fn invalid_endpoint_path_unquoted() {
    has("endpoint GET /students { }\n", "E-WPX100");
}

#[test]
fn invalid_unary_minus() {
    has(&wrap_fn("let x = -y"), "E-WPX100");
}

#[test]
fn invalid_digit_letter() {
    has(&wrap_fn("let 2x = 1"), "E-WPX107");
}

#[test]
fn invalid_import_unquoted() {
    has("import { A } from acme/model-utils\n", "E-WPX100");
}

#[test]
fn invalid_at_operator() {
    has(&wrap_fn("let x = @foo()"), "E-WPX118");
}

#[test]
fn invalid_backslash() {
    has(&wrap_fn(r"let x = \Foo"), "E-WPX118");
}

#[test]
fn invalid_backtick() {
    has(&wrap_fn("let x = `ls`"), "E-WPX118");
}

#[test]
fn invalid_close_tag_in_line_comment() {
    has("fn f() {\nunsafe php { // ?>\n", "E-WPX103");
}

#[test]
fn invalid_unterminated_backtick_in_unsafe() {
    has("fn f() {\nunsafe php { $s = `x; }\n", "E-WPX119");
}

#[test]
fn invalid_named_constraint_arg() {
    has("endpoint GET \"/x\" {\n validate {\n balance: decimal(min: 0)\n }\n}\n", "E-WPX117");
}

#[test]
fn precedence_chain_parses() {
    ok(&wrap_fn("return a + b * c == d && e ?? f"));
}

#[test]
fn too_many_errors_final_diagnostic() {
    let src = format!("fn f() {{\n{}}}\n", "let x = 1 let y = 2\n".repeat(60));
    let cs = codes(&src);
    assert_eq!(cs.len(), 51, "expected 50 diagnostics + final cap diagnostic, got {}: {:?}", cs.len(), cs);
    assert!(cs[..50].iter().all(|c| c == "E-WPX109"), "first 50 should be E-WPX109: {:?}", cs);
    assert_eq!(cs[50], "E-WPX100");
    match Parser::parse(&src, 1) {
        Ok(_) => panic!("expected Err"),
        Err(ds) => {
            assert!(ds.last().map(|d| d.message.contains("too many errors")).unwrap_or(false), "final diag: {:?}", ds.last());
        }
    }
}

#[test]
fn valid_unsafe_heredoc_quoted_label() {
    ok("fn f() {\n    unsafe php {\n        $s = <<<\"TXT\"\n        hello } world\n        TXT;\n    }\n}\n");
}

#[test]
fn valid_unsafe_nowdoc_and_close_tag_in_block_comment() {
    ok("fn f() {\n    unsafe php {\n        /* ?> still comment */\n        $s = <<<'TXT'\n        nowdoc } text\n        TXT;\n    }\n}\n");
}

#[test]
fn valid_unsafe_close_tag_in_string_and_interp() {
    ok(r#"fn f() {
    unsafe php {
        $s = "a ?> b {$x["k"]} c";
    }
}
"#);
}

#[test]
fn valid_unsafe_attribute_with_braces() {
    ok("fn f() {\n    unsafe php {\n        #[Route(path: \"/x\", opts: [\"a\" => 1])]\n        $x = 1;\n    }\n}\n");
}

#[test]
fn valid_model_field_named_table() {
    ok("model M {\n    storage: table\n    table: int { primary }\n}\n");
}

#[test]
fn invalid_named_import_trailing_comma() {
    has("import { A, } from \"x.wpx\"\n", "E-WPX100");
}

#[test]
fn valid_empty_and_comment_only_files() {
    ok("");
    ok("// just a comment\n");
    ok("\n\n\n");
}
