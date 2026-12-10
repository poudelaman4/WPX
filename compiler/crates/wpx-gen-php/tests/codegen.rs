use std::fs;
use std::process::Command;

use wpx_check::check_project_typed;
use wpx_gen_php::GeneratedArtifact;
use wpx_resolve::{PackageInput, PackageKind, SourceFile};
use wpx_wpir::lower_project;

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

fn generate(main: String) -> GeneratedArtifact {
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
    wpx_gen_php::generate(&resolved, &prog)
}

fn find_file<'a>(art: &'a GeneratedArtifact, suffix: &str) -> &'a str {
    art.files
        .iter()
        .find(|f| f.path.ends_with(suffix))
        .map(|f| f.contents.as_str())
        .unwrap_or_else(|| panic!("no file ending {} in {:?}", suffix, art.files.iter().map(|f| &f.path).collect::<Vec<_>>()))
}

fn php_lint_all(art: &GeneratedArtifact) {
    let uniq = format!(
        "wpx-gen-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
    );
    let dir = std::env::temp_dir().join(uniq);
    let _ = fs::remove_dir_all(&dir);
    for f in &art.files {
        let full = dir.join(&f.path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        fs::write(&full, &f.contents).expect("write");
        match Command::new("php").arg("-l").arg(&full).output() {
            Ok(out) => {
                assert!(
                    out.status.success(),
                    "php -l failed for {}:\nstdout:{}\nstderr:{}",
                    f.path,
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                );
            }
            Err(_) => return,
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn enroll_transaction_generates_runnable_php() {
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
    let art = generate(main);
    let src = find_file(&art, "main.php");
    assert!(src.contains("function enroll("), "enroll fn:\n{}", src);
    assert!(src.contains("START TRANSACTION"), "txn start:\n{}", src);
    assert!(src.contains("rollback-rethrow"), "txn split:\n{}", src);
    assert!(src.contains("transaction_failed"), "generic failure:\n{}", src);
    assert!(src.contains("::lock("), "lock:\n{}", src);
    assert!(src.contains("::create("), "create:\n{}", src);
    assert!(src.contains("->save()"), "save:\n{}", src);
    let boot = find_file(&art, "demo.php");
    assert!(boot.contains("register_activation_hook"), "bootstrap gate:\n{}", boot);
    assert!(boot.contains("CREATE TABLE"), "dbdelta:\n{}", boot);
    php_lint_all(&art);
}

#[test]
fn endpoint_query_validation_and_envelope() {
    let main = app_main(&format!(r#"{}
endpoint GET "/students" {{
    permission: capability("edit_posts")
    paginate: default 20, max 50
    return Student.where(Student.status == "active")
        .select(Student.id, Student.name, Student.email)
        .order(Student.created_at, Order.desc)
        .page(page, per_page)
}}

endpoint POST "/students" {{
    permission: capability("edit_posts")
    csrf: core
    sanitize {{
        name: trim.strip_tags
    }}
    validate {{
        name: required string(2, 100)
        email: required email
    }}
    return Student.create(validated())
}}
"#, STUDENT_MODEL));
    let art = generate(main);
    let src = find_file(&art, "main.php");
    assert!(src.contains("get_url_params"), "url params:\n{}", src);
    assert!(src.contains("current_user_can('edit_posts')"), "permission:\n{}", src);
    assert!(src.contains("Query::make"), "query descriptor:\n{}", src);
    assert!(src.contains("`status` = %s"), "predicate sql:\n{}", src);
    assert!(src.contains("'total' =>"), "envelope total:\n{}", src);
    assert!(src.contains("strip_tags"), "sanitize stage:\n{}", src);
    assert!(src.contains("$__wpx_validated"), "validated record:\n{}", src);
    assert!(src.contains("validation_failed"), "validation error:\n{}", src);
    let boot = find_file(&art, "demo.php");
    assert!(boot.contains("register_rest_route('demo/v1'"), "route:\n{}", boot);
    assert!(boot.contains("rest_api_init"), "rest action:\n{}", boot);
    php_lint_all(&art);
}

#[test]
fn conversions_decimal_and_division() {
    let main = app_main(r#"
fn f(s: string, a: decimal(10, 2), b: int, c: int): string {
    let folded: int = int("42")
    let parsed: int? = int(s)
    let scaled: decimal(10, 2) = a * a
    let q: int = b / c
    return string(folded) + string(scaled)
}
"#);
    let art = generate(main);
    let src = find_file(&art, "main.php");
    assert!(src.contains("42"), "folded literal:\n{}", src);
    assert!(src.contains("FILTER_VALIDATE_INT"), "int conversion:\n{}", src);
    assert!(src.contains("Decimal::mul"), "decimal mul:\n{}", src);
    assert!(src.contains(", 4)"), "known scale 4:\n{}", src);
    assert!(src.contains("DivisionByZeroError"), "div guard:\n{}", src);
    assert!(src.contains("intdiv"), "intdiv:\n{}", src);
    php_lint_all(&art);
}

#[test]
fn templates_admin_and_block() {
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

block "demo/card" {{
    title: "Card"
    category: "widgets"
    permission: capability("edit_posts")
    attributes {{
        studentId: int = 0
    }}
    render(attributes) {{
        let student = Student.find(attributes.studentId)
        if student == null {{
            return ""
        }}
        return template {{
            div(class: "card") {{
                student.name
            }}
        }}
    }}
}}
"#, STUDENT_MODEL));
    let art = generate(main);
    let src = find_file(&art, "main.php");
    assert!(src.contains("esc_html("), "text escape:\n{}", src);
    assert!(src.contains("esc_url("), "link escape:\n{}", src);
    assert!(src.contains("foreach ("), "table foreach:\n{}", src);
    assert!(src.contains("current_user_can('edit_posts')"), "block permission:\n{}", src);
    assert!(src.contains("$__wpx_attributes, $__wpx_content"), "WP render-callback convention:\n{}", src);
    assert!(src.contains("$attributes['studentId']"), "record field access:\n{}", src);
    let boot = find_file(&art, "demo.php");
    assert!(boot.contains("add_menu_page("), "admin registration:\n{}", boot);
    assert!(boot.contains("register_block_type(__DIR__ . '/assets/blocks/demo-card'"), "block registration:\n{}", boot);
    let block_json = find_file(&art, "assets/blocks/demo-card/block.json");
    assert!(block_json.contains("\"name\": \"demo/card\""), "block.json name:\n{}", block_json);
    assert!(block_json.contains("\"studentId\""), "block.json attributes:\n{}", block_json);
    assert!(boot.contains("add_action('admin_menu', '__wpx_demo_register_admin', 9)"), "admin action priority 9:\n{}", boot);
    php_lint_all(&art);
}

#[test]
fn hook_filter_wrappers() {
    let main = app_main(&format!(r#"{}
hook save_post(post_id: int) {{
    match Student.refresh(post_id) {{
        success(_) => {{}},
        failure(e) => {{ error_log(e.message) }},
    }}
}}

filter the_title(title: string): string {{
    return title + " (Student)"
}}
"#, STUDENT_MODEL));
    let art = generate(main);
    let src = find_file(&art, "main.php");
    assert!(src.contains("__wpx_hook_save_post"), "hook wrapper:\n{}", src);
    assert!(src.contains("__wpx_filter_the_title"), "filter wrapper:\n{}", src);
    assert!(src.contains("catch (\\Error"), "non-fatal catch:\n{}", src);
    let boot = find_file(&art, "demo.php");
    assert!(boot.contains("add_action('save_post'"), "hook registration:\n{}", boot);
    assert!(boot.contains("add_filter('the_title'"), "filter registration:\n{}", boot);
    php_lint_all(&art);
}

#[test]
fn unsafe_and_native_calls() {
    let main = app_main(r#"
fn legacy(amount: decimal): decimal {
    unsafe php {
        $legacy = new \LegacyCalculator();
        return $legacy->compute($amount);
    }
}

fn probe(post_id: int): string? {
    return get_post_type(post_id)
}
"#);
    let art = generate(main);
    let src = find_file(&art, "main.php");
    assert!(src.contains("WPX-WARNING: unverified native code"), "warning comment:\n{}", src);
    assert!(src.contains("$legacy = new \\LegacyCalculator();"), "verbatim raw:\n{}", src);
    assert!(src.contains("\\get_post_type("), "native call:\n{}", src);
    php_lint_all(&art);
}

#[test]
fn match_generation() {
    let main = app_main(&format!(r#"{}
fn describe(student_id: int): string {{
    return match Student.find_or_fail(student_id) {{
        success(s) => s.name,
        failure(e) => "Error: " + e.message,
    }}
}}
"#, STUDENT_MODEL));
    let art = generate(main);
    let src = find_file(&art, "main.php");
    assert!(src.contains("match (true)"), "php match:\n{}", src);
    assert!(src.contains("is_ok()"), "result guard:\n{}", src);
    php_lint_all(&art);
}

#[test]
fn artifact_layout_determinism_and_helpers() {
    let main = app_main("fn f(): int { return 1 }\n");
    let a1 = generate(main.clone());
    let a2 = generate(main);
    let paths1: Vec<&str> = a1.files.iter().map(|f| f.path.as_str()).collect();
    let paths2: Vec<&str> = a2.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths1, paths2);
    for (f1, f2) in a1.files.iter().zip(a2.files.iter()) {
        assert_eq!(f1.contents, f2.contents, "nondeterministic {}", f1.path);
        assert!(!f1.contents.trim_end().ends_with("?>"), "closing tag in {}", f1.path);
    }
    let mut sorted = paths1.clone();
    sorted.sort();
    assert_eq!(paths1, sorted, "files must be sorted");
    for helper in ["wpx/vendor/Result.php", "wpx/vendor/Decimal.php", "wpx/vendor/Util.php", "wpx/vendor/Query.php"] {
        assert!(paths1.contains(&helper), "missing helper {}", helper);
    }
    assert!(paths1.contains(&"demo.php"));
    assert!(paths1.contains(&"wpx/autoload.php"));
    let decimal = find_file(&a1, "Decimal.php");
    assert!(decimal.contains("function div(") && decimal.contains("function mul("), "decimal helpers");
    let result = find_file(&a1, "Result.php");
    assert!(result.contains("function failure("), "result helper");
    php_lint_all(&a1);
}

#[test]
fn decimal_helper_runtime() {
    let art = generate(app_main("fn f(): int { return 1 }\n"));
    let decimal = find_file(&art, "Decimal.php").to_string();
    let uniq = format!(
        "wpx-decimal-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
    );
    let dir = std::env::temp_dir().join(uniq);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    let dec_path = dir.join("Decimal.php");
    fs::write(&dec_path, &decimal).expect("write decimal");
    let script = format!(
        r#"<?php
require '{}';
use Demo\WPX\Decimal;
$checks = [
    Decimal::add('1.50', '2.25') === '3.75',
    Decimal::sub('5', '2.5') === '2.5',
    Decimal::mul('1.5', '2.00', 4) === '3.0000',
    Decimal::div('1', '3', 2) === '0.33',
    Decimal::div('5', '2', 0) === '3',
    Decimal::eq('1.0', '1.00') === true,
    Decimal::parse('007.50') === '7.50',
    Decimal::lt('2', '10') === true,
];
echo \implode(',', \array_map(static fn($c) => $c ? '1' : '0', $checks));
try {{ Decimal::div('1', '0', 2); echo ',no-throw'; }} catch (\DivisionByZeroError $e) {{ echo \str_starts_with($e->getMessage(), 'WPX236') ? ',throw-ok' : ',throw-bad'; }}
"#,
        dec_path.display().to_string().replace('\\', "\\\\").replace('\'', "\\'")
    );
    let script_path = dir.join("check.php");
    fs::write(&script_path, &script).expect("write script");
    match Command::new("php").arg(&script_path).output() {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            assert!(out.status.success(), "decimal runtime failed: {} {}", stdout, String::from_utf8_lossy(&out.stderr));
            assert_eq!(stdout.trim(), "1,1,1,1,1,1,1,1,throw-ok");
        }
        Err(_) => {}
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn reserved_word_function_mangled() {
    let art = generate(app_main("fn list(a: int): int {\n    return a\n}\n\nfn caller(): int {\n    return list(41) + 1\n}\n"));
    let src = find_file(&art, "main.php");
    assert!(src.contains("function list__wpx("), "mangled fn:\n{}", src);
    assert!(src.contains("list__wpx(41)"), "mangled call:\n{}", src);
    php_lint_all(&art);
}

#[test]
fn csrf_form_generates_nonce_check() {
    let main = app_main("endpoint POST \"/x\" {\n    permission: public\n    csrf: form\n    action: \"save_x\"\n    return \"ok\"\n}\n");
    let art = generate(main);
    let src = find_file(&art, "main.php");
    assert!(src.contains("wp_verify_nonce"), "nonce verify:\n{}", src);
    assert!(src.contains("'_wpnonce'"), "nonce source:\n{}", src);
    assert!(src.contains("save_x"), "nonce action:\n{}", src);
    php_lint_all(&art);
}

#[test]
fn unicode_string_literal_generation() {
    let art = generate(app_main("fn f(): string {\n    return \"café ☕\"\n}\n"));
    let src = find_file(&art, "main.php");
    assert!(src.contains("café ☕"), "unicode literal:\n{}", src);
    php_lint_all(&art);
}
