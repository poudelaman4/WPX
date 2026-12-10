use wpx_driver::compile;
use wpx_parser::Parser;
use wpx_resolve::{PackageInput, PackageKind, SourceFile};

const SEED_PLUGIN: &str = r#"plugin Demo {
    header {
        name: "Demo"
        slug: "demo"
        version: "0.1.0"
        requires: php ">=8.3", wordpress ">=6.5"
        api: version "v1"
    }
    fn hello(name: string): string {
        return "Hello " + name
    }
}
"#;

const SEED_ENROLL: &str = r#"plugin Demo {
    header {
        name: "Demo"
        slug: "demo"
        version: "0.1.0"
        requires: php ">=8.3", wordpress ">=6.5"
        api: version "v1"
    }
    model Student {
        storage: table
        table: "students"
        id: int { primary }
        balance: decimal { default: "0" }
    }
    fn enroll(student_id: int): Result<Student> {
        transaction {
            let student = Student.lock(student_id)?
            student.balance = student.balance - decimal("1.50")
            student.save()?
        }
        return success(Student.find_or_fail(student_id)?)
    }
}
"#;

const SEED_TEMPLATE: &str = r#"plugin Demo {
    header {
        name: "Demo"
        slug: "demo"
        version: "0.1.0"
        requires: php ">=8.3", wordpress ">=6.5"
        api: version "v1"
    }
    model Student {
        storage: table
        table: "students"
        id: int { primary }
        name: string
        created_at: datetime { auto: now }
    }
    admin_page "students" {
        title: "Students"
        permission: capability("edit_posts")
        content {
            table of Student.all().limit(50) as student
            columns {
                td { student.name }
            }
        }
    }
}
"#;

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 11
    }
    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        (self.next() % n as u64) as usize
    }
}

const MUT_CHARS: &[char] = &['{', '}', '(', ')', '.', ',', ':', ';', '=', '"', '\'', 'a', 'b', 'x', '_', ' ', '\n', '0', '1', '?', '!', '<', '>', '$', '@', '\\'];

fn mutate(rng: &mut Lcg, seed: &str) -> String {
    let mut chars: Vec<char> = seed.chars().collect();
    let ops = 1 + rng.below(8);
    for _ in 0..ops {
        if chars.is_empty() {
            break;
        }
        match rng.below(4) {
            0 => {
                let pos = rng.below(chars.len());
                let len = 1 + rng.below(10.min(chars.len() - pos));
                chars.drain(pos..pos + len);
            }
            1 => {
                let pos = rng.below(chars.len() + 1);
                let c = MUT_CHARS[rng.below(MUT_CHARS.len())];
                chars.insert(pos, c);
            }
            2 => {
                let pos = rng.below(chars.len());
                chars[pos] = MUT_CHARS[rng.below(MUT_CHARS.len())];
            }
            _ => {
                let pos = rng.below(chars.len());
                let len = 1 + rng.below(12.min(chars.len() - pos));
                let slice: Vec<char> = chars[pos..pos + len].to_vec();
                let at = rng.below(chars.len() + 1);
                for (i, c) in slice.iter().enumerate() {
                    chars.insert(at + i, *c);
                }
            }
        }
    }
    chars.into_iter().collect()
}

#[test]
fn fuzz_mutated_programs_never_panic() {
    let seeds = [SEED_PLUGIN, SEED_ENROLL, SEED_TEMPLATE];
    for i in 0..1500u64 {
        let mut rng = Lcg(0x9e3779b97f4a7c15u64.wrapping_add(i.wrapping_mul(2654435761)));
        let src = mutate(&mut rng, seeds[(i % 3) as usize]);
        let parsed = Parser::parse(&src, 1);
        if parsed.is_ok() {
            let pkgs = vec![PackageInput {
                id: "app".to_string(),
                slug: "app".to_string(),
                kind: PackageKind::App,
                entry: "main.wpx".to_string(),
                files: vec![SourceFile { path: "main.wpx".to_string(), source: src.clone() }],
                strict_capabilities: false,
            }];
            let _ = compile("app", &pkgs);
        }
    }
}

const TOKENS: &[&str] = &[
    "fn", "let", "const", "return", "if", "else", "match", "template", "unsafe", "php", "transaction",
    "model", "endpoint", "GET", "plugin", "header", "import", "from", "x", "Student", "name", "true",
    "null", "self", "_", "int", "string", "Result", "1", "42", "\"s\"", "{", "}", "(", ")", "[", "]",
    ".", ",", ":", "=", "==", "&&", "??", "?", "!", "+", "-", "*", "/", "=>", ";", "$y", "@", "#[",
];

#[test]
fn fuzz_token_soup_never_panics() {
    for i in 0..3000u64 {
        let mut rng = Lcg(0x2545f4914f6cdd1du64.wrapping_add(i.wrapping_mul(97)));
        let n = 5 + rng.below(75);
        let mut src = String::new();
        for _ in 0..n {
            src.push_str(TOKENS[rng.below(TOKENS.len())]);
            if rng.below(3) == 0 {
                src.push('\n');
            } else {
                src.push(' ');
            }
        }
        let _ = Parser::parse(&src, 1);
    }
}

fn compile_src(src: &str) {
    let pkgs = vec![PackageInput {
        id: "app".to_string(),
        slug: "app".to_string(),
        kind: PackageKind::App,
        entry: "main.wpx".to_string(),
        files: vec![SourceFile { path: "main.wpx".to_string(), source: src.to_string() }],
        strict_capabilities: false,
    }];
    let _ = compile("app", &pkgs);
}

#[test]
fn depth_parens_pipeline() {
    let expr = format!("{}{}{}", "(".repeat(200), "1", ")".repeat(200));
    compile_src(&format!("fn f(): int {{\n return {}\n}}\n", expr));
}

#[test]
fn depth_chain_pipeline() {
    let expr: Vec<&str> = (0..2000).map(|_| "1").collect();
    compile_src(&format!("fn f(): int {{\n return {}\n}}\n", expr.join(" + ")));
}

#[test]
fn depth_template_pipeline() {
    let mut inner = "x".to_string();
    for _ in 0..120 {
        inner = format!("div {{ {} }}", inner);
    }
    compile_src(&format!("fn f(): string {{\n return template {{\n {}\n }}\n}}\n", inner));
}
