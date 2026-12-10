use wpx_check::{check_project_typed, Ty};
use wpx_resolve::{PackageInput, PackageKind, SourceFile};
use wpx_wpir::wpir::{validate_for_target, Capability, CodegenTarget, WpirProgram};
use wpx_wpir::{dump, lower_project, PhpTarget};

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
    bio_html: string
    created_at: datetime
}
"#;

fn lower_main(main: String) -> (WpirProgram, String) {
    let pkgs = vec![PackageInput {
        id: "app".to_string(),
        slug: "app".to_string(),
        kind: PackageKind::App,
        entry: "main.wpx".to_string(),
        files: vec![SourceFile { path: "main.wpx".to_string(), source: main }],
        strict_capabilities: false,
    }];
    let (resolved, types) = check_project_typed("app", &pkgs).expect("checked ok");
    let prog = lower_project(&resolved, &types);
    let d = dump(&prog);
    (prog, d)
}

#[test]
fn dump_header_and_determinism() {
    let (_p, d1) = lower_main(app_main("fn f(): int { return 1 }\n"));
    let (_p2, d2) = lower_main(app_main("fn f(): int { return 1 }\n"));
    assert!(d1.starts_with("wpir-dump/v1\n"));
    assert!(d1.contains("(module package=app file=main.wpx"));
    assert_eq!(d1, d2);
}

#[test]
fn enroll_transaction_persistence_early_exit() {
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
    let (_p, d) = lower_main(main);
    assert!(d.contains("(transaction"), "missing transaction:\n{}", d);
    assert!(d.contains("result_context=true"), "transaction outcome context:\n{}", d);
    assert!(d.contains("(early-exit"), "missing early-exit:\n{}", d);
    assert!(d.contains("op=lock model=Student"), "missing lock:\n{}", d);
    assert!(d.contains("op=save"), "missing save:\n{}", d);
    assert!(d.contains("op=create model=Enrollment"), "missing create:\n{}", d);
    assert!(d.contains("fill=["), "missing fill descriptor:\n{}", d);
}

#[test]
fn query_plan_select_order_page() {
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
    let (_p, d) = lower_main(main);
    assert!(d.contains("(query-plan"), "missing query-plan:\n{}", d);
    assert!(d.contains("model=Student"), "plan model:\n{}", d);
    assert!(d.contains("compare status =="), "predicate:\n{}", d);
    assert!(d.contains("select=[id,name,email]"), "select:\n{}", d);
    assert!(d.contains("order(created_at,desc)"), "order:\n{}", d);
    assert!(d.contains("page("), "page:\n{}", d);
    assert!(d.contains("(boundary EndpointOut)"), "boundary:\n{}", d);
}

#[test]
fn endpoint_pipeline_and_create_fill() {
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
    let (_p, d) = lower_main(main);
    assert!(d.contains("permission=capability(edit_posts)"), "permission:\n{}", d);
    assert!(d.contains("csrf=core("), "csrf:\n{}", d);
    assert!(d.contains("stages=[trim.strip_tags]"), "sanitize:\n{}", d);
    assert!(d.contains("(validate field=name"), "validate:\n{}", d);
    assert!(d.contains("(validated"), "validated node:\n{}", d);
    assert!(d.contains("auto-now(created_at)"), "fill auto:\n{}", d);
    assert!(d.contains("default(balance="), "fill default:\n{}", d);
}

#[test]
fn conversions_folded_and_fallible() {
    let (_p, d) = lower_main(app_main("fn f(): int {\n return int(\"42\")\n}\n"));
    assert!(d.contains("int(42)"), "folded literal:\n{}", d);
    assert!(!d.contains("(convert"), "literal conversion must fold:\n{}", d);

    let (_p2, d2) = lower_main(app_main("fn g(s: string): int? {\n return int(s)\n}\n"));
    assert!(d2.contains("(convert"), "non-literal convert:\n{}", d2);
    assert!(d2.contains("fallible=true"), "fallible flag:\n{}", d2);
}

#[test]
fn template_contexts_and_table() {
    let main = app_main(&format!(r#"{}
admin_page "students" {{
    title: "Students"
    permission: capability("edit_posts")
    menu {{ label: "Students", position: 20, icon: "dashicons-groups" }}

    content {{
        table of Student.all()
            .order(Student.created_at, Order.desc)
            .limit(50) as student
        columns {{
            td {{ student.name }}
            td {{ link(student.email) }}
            td {{ raw(student.bio_html) }}
        }}
    }}
}}
"#, STUDENT_MODEL));
    let (_p, d) = lower_main(main);
    assert!(d.contains("(table row_var=student"), "table:\n{}", d);
    assert!(d.contains("(element tag=td"), "element:\n{}", d);
    assert!(d.contains("ctx=Text"), "text ctx:\n{}", d);
    assert!(d.contains("ctx=LinkUrl"), "link ctx:\n{}", d);
    assert!(d.contains("ctx=Raw"), "raw ctx:\n{}", d);
    assert!(d.contains("(query-plan"), "table source is query plan:\n{}", d);
}

#[test]
fn match_patterns_symbolic() {
    let main = app_main(&format!(r#"{}
fn describe(student_id: int): string {{
    return match Student.find_or_fail(student_id) {{
        success(s) => s.name,
        failure(e) => "Error: " + e.message,
    }}
}}
"#, STUDENT_MODEL));
    let (_p, d) = lower_main(main);
    assert!(d.contains("pattern=success(s)"), "success pattern:\n{}", d);
    assert!(d.contains("pattern=failure(e)"), "failure pattern:\n{}", d);
    assert!(d.contains("op=find_or_fail"), "subject persistence:\n{}", d);
}

#[test]
fn decimal_scale_known_in_dump() {
    let (_p, d) = lower_main(app_main("fn f(a: decimal(10, 2)): decimal(10, 2) {\n return a * a\n}\n"));
    assert!(d.contains("scale=known(4)"), "scale fact:\n{}", d);
}

#[test]
fn registration_groups_by_wp_action() {
    let main = app_main(r#"
postType "post" {
    label: "Posts"
    public: true
    show_ui: true
    supports: ["title"]
    show_in_rest: true
    rest_base: "posts"
}

endpoint GET "/x" {
    permission: public
    return "x"
}

admin_page "x" {
    title: "X"
    permission: capability("edit_posts")
    content {
        "hello"
    }
}

hook init {
}
"#);
    let (_p, d) = lower_main(main);
    assert!(d.contains("action=rest_api_init"), "rest group:\n{}", d);
    assert!(d.contains("action=init priority=9"), "init group:\n{}", d);
    assert!(d.contains("action=admin_menu priority=9"), "admin group:\n{}", d);
    assert!(d.contains("action=load"), "load group:\n{}", d);
}

struct NoNative;

impl CodegenTarget for NoNative {
    fn name(&self) -> &str {
        "ts-test"
    }
    fn supports(&self, cap: Capability) -> bool {
        !matches!(cap, Capability::NativePhp)
    }
}

#[test]
fn target_capability_validation() {
    let (prog, _d) = lower_main(app_main("fn f(): int {\n unsafe php { return 1; }\n}\n"));
    assert!(validate_for_target(&PhpTarget, &prog).is_empty());
    let errs = validate_for_target(&NoNative, &prog);
    assert!(!errs.is_empty() && errs.iter().any(|e| e.contains("unsafe php")), "expected native-php error, got {:?}", errs);

    let (plain, _d2) = lower_main(app_main("fn f(): int { return 1 }\n"));
    assert!(validate_for_target(&NoNative, &plain).is_empty());
    let _ = Ty::Int;
}
