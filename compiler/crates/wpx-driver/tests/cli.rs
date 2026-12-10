//! CLI contract tests (4.3 §7): help/version, exit codes, positional DIR,
//! check fast path, and build writing output.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct TempProject {
    dir: PathBuf,
}

impl TempProject {
    fn new() -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("wpx-cli-test-{}-{}", std::process::id(), n));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        fs::write(
            dir.join("wpx.toml"),
            "[package]\nkind = \"app\"\nname = \"Demo\"\nslug = \"demo\"\nversion = \"0.1.0\"\nentry = \"plugin.wpx\"\n\n[dependencies]\n",
        )
        .expect("manifest");
        fs::write(
            dir.join("plugin.wpx"),
            "plugin Demo {\n    header {\n        name: \"Demo\"\n        slug: \"demo\"\n        version: \"0.1.0\"\n        requires: php \">=8.3\", wordpress \">=6.5\"\n        api: version \"v1\"\n    }\n    fn answer(): int {\n        return 42\n    }\n}\n",
        )
        .expect("source");
        TempProject { dir }
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn wpx(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_wpx"))
        .args(args)
        .output()
        .expect("run wpx");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn help_and_version_exit_zero() {
    let (code, out, err) = wpx(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains("package"), "help lists commands: {out}{err}");
    let (code, out, _) = wpx(&["--version"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("wpx "), "version output: {out}");
}

#[test]
fn unknown_argument_exits_two() {
    let (code, _, err) = wpx(&["build", "--bogus"]);
    assert_eq!(code, 2);
    assert!(err.contains("unknown argument"), "stderr: {err}");
}

#[test]
fn check_fast_path_and_positional_build() {
    let t = TempProject::new();
    let dir_s = t.dir.to_string_lossy().to_string();

    let (code, _out, err) = wpx(&["check", &dir_s]);
    assert_eq!(code, 0, "check failed: {err}");
    assert!(err.contains("checked demo"), "check summary: {err}");
    assert!(!t.dir.join("dist").exists(), "check must not write output");

    let (code, _out, err) = wpx(&["build", &dir_s]);
    assert_eq!(code, 0, "build failed: {err}");
    assert!(t.dir.join("dist/demo/demo.php").is_file(), "build writes dist/demo/demo.php");
}

#[test]
fn check_json_format() {
    let t = TempProject::new();
    let dir_s = t.dir.to_string_lossy().to_string();
    let (code, out, _err) = wpx(&["check", "--format", "json", &dir_s]);
    assert_eq!(code, 0);
    assert!(out.trim_start().starts_with('['), "json diagnostics on stdout: {out}");
}

#[test]
fn new_scaffolds_buildable_project() {
    let base = TempProject::new();
    let target = base.dir.join("my-plugin");
    let target_s = target.to_string_lossy().to_string();

    let (code, _out, err) = wpx(&["new", &target_s]);
    assert_eq!(code, 0, "new failed: {err}");
    assert!(target.join("wpx.toml").is_file());
    let manifest = fs::read_to_string(target.join("wpx.toml")).unwrap();
    assert!(manifest.contains("slug = \"my-plugin\""), "slug derived: {manifest}");
    assert!(target.join("plugin.wpx").is_file());
    assert!(target.join(".gitignore").is_file());

    // Scaffold must compile.
    let (code, _out, err) = wpx(&["build", &target_s]);
    assert_eq!(code, 0, "scaffold does not build: {err}");
    assert!(target.join("dist/my-plugin/my-plugin.php").is_file());

    // Re-scaffolding into a non-empty dir refuses without --force.
    let (code, _out, err) = wpx(&["new", &target_s]);
    assert_eq!(code, 2, "expected refusal: {err}");
    assert!(err.contains("not empty"), "stderr: {err}");

    // --force succeeds.
    let (code, _out, err) = wpx(&["new", "--force", &target_s]);
    assert_eq!(code, 0, "force failed: {err}");
}

#[test]
fn new_requires_directory() {
    let (code, _out, err) = wpx(&["new"]);
    assert_eq!(code, 2);
    assert!(err.contains("needs a target directory"), "stderr: {err}");
}

#[test]
fn lsp_diagnostics_and_completion() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Child, ChildStdin, ChildStdout, Stdio};

    fn send(stdin: &mut ChildStdin, body: &str) {
        write!(stdin, "Content-Length: {}\r\n\r\n{}", body.len(), body).unwrap();
        stdin.flush().unwrap();
    }
    fn recv(reader: &mut BufReader<ChildStdout>) -> String {
        let mut len: Option<usize> = None;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let t = line.trim();
            if t.is_empty() {
                if len.is_some() {
                    break;
                }
                continue;
            }
            if let Some(rest) = t.to_ascii_lowercase().strip_prefix("content-length:") {
                len = rest.trim().parse().ok();
            }
        }
        let n = len.unwrap();
        let mut buf = vec![0u8; n];
        use std::io::Read;
        reader.read_exact(&mut buf).unwrap();
        String::from_utf8(buf).unwrap()
    }

    let t = TempProject::new();
    let dir_s = t.dir.to_string_lossy().to_string();
    let uri = format!("file://{}/plugin.wpx", dir_s);

    let mut child: Child = Command::new(env!("CARGO_BIN_EXE_wpx"))
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn wpx lsp");
    let mut stdin = child.stdin.take().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());

    send(&mut stdin, &format!(r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"rootUri":"file://{}","capabilities":{{}}}}}}"#, dir_s));
    let resp = recv(&mut reader);
    assert!(resp.contains("\"textDocumentSync\""), "initialize response: {resp}");

    send(&mut stdin, r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#);
    let broken = "plugin Demo {\n    header {\n        name: \"Demo\"\n        slug: \"demo\"\n        version: \"0.1.0\"\n        requires: php \">=8.3\", wordpress \">=6.5\"\n        api: version \"v1\"\n    }\n    fn bad(): int {\n        let x: int = \"text\"\n        return x\n    }\n}\n";
    fn esc(s: &str) -> String {
        let mut o = String::from("\"");
        for c in s.chars() {
            match c {
                '"' => o.push_str("\\\""),
                '\\' => o.push_str("\\\\"),
                '\n' => o.push_str("\\n"),
                '\r' => o.push_str("\\r"),
                '\t' => o.push_str("\\t"),
                c => o.push(c),
            }
        }
        o.push('"');
        o
    }
    send(&mut stdin, &format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didOpen\",\"params\":{{\"textDocument\":{{\"uri\":{},\"languageId\":\"wpx\",\"version\":1,\"text\":{}}}}}}}",
        esc(&uri),
        esc(broken)
    ));
    let resp = recv(&mut reader);
    assert!(resp.contains("publishDiagnostics"), "expected diagnostics: {resp}");
    assert!(resp.contains("E-WPX230"), "expected type error code: {resp}");

    // Completion after `Student.` in a model-bearing buffer.
    let with_model = broken.replace(
        "    fn bad(): int {",
        "    model Student {\n        storage: table\n        table: \"students\"\n        id: int { primary }\n        name: string\n    }\n    fn bad(): int {\n        let y = Student.",
    );
    let dot_end = with_model.find("Student.").unwrap() + "Student.".len();
    let pos_line = with_model[..dot_end].matches('\n').count() as u32;
    let pos_char = (dot_end - with_model[..dot_end].rfind('\n').map(|i| i + 1).unwrap_or(0)) as u32;
    send(&mut stdin, &format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didChange\",\"params\":{{\"textDocument\":{{\"uri\":{},\"version\":2}},\"contentChanges\":[{{\"text\":{}}}]}}}}",
        esc(&uri),
        esc(&with_model)
    ));
    // Diagnostics for the change arrive first; drain one publishDiagnostics.
    let _ = recv(&mut reader);
    send(&mut stdin, &format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"textDocument/completion\",\"params\":{{\"textDocument\":{{\"uri\":{}}},\"position\":{{\"line\":{},\"character\":{}}}}}}}",
        esc(&uri), pos_line, pos_char
    ));
    let resp = recv(&mut reader);
    assert!(resp.contains("find_or_fail"), "completion should offer model statics: {resp}");

    send(&mut stdin, r#"{"jsonrpc":"2.0","id":3,"method":"shutdown","params":null}"#);
    let resp = recv(&mut reader);
    assert!(resp.contains("\"id\":3"), "shutdown response: {resp}");
    send(&mut stdin, r#"{"jsonrpc":"2.0","method":"exit","params":null}"#);
    let status = child.wait().unwrap();
    assert!(status.success(), "exit code after shutdown: {status}");
}


#[test]
fn map_resolves_generated_line() {
    let t = TempProject::new();
    let dir_s = t.dir.to_string_lossy().to_string();
    let (code, _out, err) = wpx(&["build", &dir_s]);
    assert_eq!(code, 0, "build failed: {err}");
    // The generated main module carries a decl marker comment; find the
    // line after it (inside the decl) and map it back.
    let php = t.dir.join("dist/demo/src/Demo/plugin.php");
    let src = fs::read_to_string(&php).unwrap();
    let marker = src.find("// wpx: plugin.wpx decl 0").expect("decl marker");
    let line_no = src[..marker].matches('\n').count() as u32 + 2;
    let php_s = php.to_string_lossy().to_string();
    let (code, out, err) = wpx(&["map", &php_s, &line_no.to_string(), "--project", &dir_s]);
    assert_eq!(code, 0, "map failed: {err}");
    assert!(out.contains("plugin.wpx"), "map output: {out}");
    assert!(t.dir.join("dist/demo/wpx/sourcemap.json").is_file());
    assert!(t.dir.join("dist/demo/src/Demo/plugin.php.map").is_file());
}

#[test]
fn test_gate_passes_on_clean_project() {
    let t = TempProject::new();
    let dir_s = t.dir.to_string_lossy().to_string();
    let (code, _out, err) = wpx(&["test", &dir_s]);
    assert_eq!(code, 0, "test gate failed: {err}");
    assert!(err.contains("test: PASS"), "gate summary: {err}");
    assert!(err.contains("php -l"), "lint step reported: {err}");
}

#[test]
fn pack_and_add_library_flow() {
    let base = TempProject::new();
    let lib = base.dir.join("mylib");
    fs::create_dir_all(&lib).unwrap();
    fs::write(
        lib.join("wpx.toml"),
        "[package]\nkind = \"library\"\nname = \"MyLib\"\nslug = \"mylib\"\nversion = \"0.2.0\"\nentry = \"lib.wpx\"\n\n[dependencies]\n",
    )
    .unwrap();
    fs::write(lib.join("lib.wpx"), "pub fn greeting(): string {\n    return \"hi\"\n}\n").unwrap();
    fs::write(lib.join("README.md"), "# MyLib\n").unwrap();

    let lib_s = lib.to_string_lossy().to_string();
    let (code, _out, err) = wpx(&["pack", &lib_s]);
    assert_eq!(code, 0, "pack failed: {err}");
    assert!(lib.join("dist/mylib-0.2.0.zip").is_file());

    // Packing an app is an error.
    let app_s = base.dir.to_string_lossy().to_string();
    let (code, _out, err) = wpx(&["pack", &app_s]);
    assert_eq!(code, 2, "app pack must fail: {err}");

    // Add the library to the app: manifest gains the dep, build passes.
    let (code, _out, err) = wpx(&["add", "--project", &app_s, "mylib"]);
    assert_eq!(code, 0, "add failed: {err}");
    let manifest = fs::read_to_string(base.dir.join("wpx.toml")).unwrap();
    assert!(manifest.contains("\"mylib\" = { path = \"mylib\" }"), "manifest: {manifest}");
    let (code, _out, err) = wpx(&["build", &app_s]);
    assert_eq!(code, 0, "build after add failed: {err}");

    // Duplicate add is rejected.
    let (code, _out, err) = wpx(&["add", "--project", &app_s, "mylib"]);
    assert_eq!(code, 2, "duplicate add must fail: {err}");
}

#[test]
fn clean_modes_and_dry_run() {
    use std::os::unix::fs::PermissionsExt;
    let t = TempProject::new();
    let dir_s = t.dir.to_string_lossy().to_string();

    // Fake wp binary logging its invocations.
    let bin_dir = t.dir.join("fakebin");
    fs::create_dir_all(&bin_dir).unwrap();
    let log = t.dir.join("wp.log");
    let wp_shim = bin_dir.join("wp");
    fs::write(
        &wp_shim,
        format!(
            "#!/bin/bash\necho \"$@\" >> '{}'\nif [ \"$1\" = \"eval\" ]; then echo \"wp_\"; fi\n",
            log.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&wp_shim, fs::Permissions::from_mode(0o755)).unwrap();
    let path_env = format!("{}:{}", bin_dir.display(), std::env::var("PATH").unwrap_or_default());

    // Dry run: no wp invocations, plans shown.
    let out = Command::new(env!("CARGO_BIN_EXE_wpx"))
        .args(["clean", "--project", &dir_s, "--wp", &dir_s, "--dry-run"])
        .env("PATH", &path_env)
        .output()
        .unwrap();
    assert!(out.status.success(), "dry-run clean: {}", String::from_utf8_lossy(&out.stderr));
    assert!(!log.exists(), "dry run must not invoke wp");

    // Plugin-only clean: deactivate + uninstall, no DROP.
    let out = Command::new(env!("CARGO_BIN_EXE_wpx"))
        .args(["clean", "--project", &dir_s, "--wp", &dir_s])
        .env("PATH", &path_env)
        .output()
        .unwrap();
    assert!(out.status.success(), "clean: {}", String::from_utf8_lossy(&out.stderr));
    let logged = fs::read_to_string(&log).unwrap();
    assert!(logged.contains("plugin deactivate demo"), "{logged}");
    assert!(logged.contains("plugin uninstall demo"), "{logged}");
    assert!(!logged.contains("DROP TABLE"), "plugin-only must not drop: {logged}");

    // --with-db adds the drop (TempProject has no models, so no tables:
    // drop step is skipped but clean still succeeds).
    let _ = fs::remove_file(&log);
    let out = Command::new(env!("CARGO_BIN_EXE_wpx"))
        .args(["clean", "--project", &dir_s, "--wp", &dir_s, "--with-db"])
        .env("PATH", &path_env)
        .output()
        .unwrap();
    assert!(out.status.success(), "clean --with-db: {}", String::from_utf8_lossy(&out.stderr));
}
