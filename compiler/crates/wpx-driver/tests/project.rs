use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use wpx_driver::{build_project, package_project, BuildOptions, Project};

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct TempDir {
    base: PathBuf,
    app: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let base = std::env::temp_dir().join(format!(
            "wpx-test-{}-{}-{}",
            std::process::id(),
            name,
            n
        ));
        let app = base.join("app");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&app).expect("temp dir");
        TempDir { base, app }
    }

    fn path(&self) -> &Path {
        &self.app
    }

    fn base(&self) -> &Path {
        &self.base
    }

    fn write(&self, rel: &str, contents: &str) {
        let path = self.app.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("parent");
        }
        fs::write(path, contents).expect("write");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

const APP_MANIFEST: &str = r#"
[package]
kind = "app"
name = "Demo"
slug = "demo"
version = "0.1.0"
entry = "plugin.wpx"

[dependencies]
"acme/greeting" = { path = "../greeting" }
"#;

const APP_SOURCE: &str = r#"
plugin Demo {
    header {
        name: "Demo"
        slug: "demo"
        version: "0.1.0"
        requires: php ">=8.3", wordpress ">=6.5"
        api: version "v1"
    }

    import { greet } from "acme/greeting"

    fn hello(name: string): string {
        return greet(name)
    }
}
"#;

const LIB_MANIFEST: &str = r#"
[package]
kind = "library"
name = "Greeting"
slug = "greeting"
version = "0.1.0"
entry = "lib.wpx"
"#;

const LIB_SOURCE: &str = r#"
pub fn greet(name: string): string {
    return "Hello " + name
}
"#;

fn standard(name: &str) -> TempDir {
    let project = TempDir::new(name);
    project.write("wpx.toml", APP_MANIFEST);
    project.write("plugin.wpx", APP_SOURCE);
    let lib = project.base().join("greeting");
    let _ = fs::remove_dir_all(&lib);
    fs::create_dir_all(&lib).unwrap();
    fs::write(lib.join("wpx.toml"), LIB_MANIFEST).unwrap();
    fs::write(lib.join("lib.wpx"), LIB_SOURCE).unwrap();
    project
}

fn codes(outcome: &wpx_driver::BuildOutcome) -> Vec<String> {
    outcome.diagnostics.iter().map(|d| d.code.clone()).collect()
}

#[test]
fn loads_app_with_path_library_and_writes_artifact() {
    let project = standard("artifact");
    let out = build_project(
        project.path(),
        BuildOptions { update_lock: false, write: true },
    );
    assert_eq!(out.exit_code, 0, "diagnostics: {:?}", out.diagnostics);
    let loaded = Project::load(project.path()).expect("project loads");
    assert_eq!(loaded.packages.len(), 2);
    assert_eq!(loaded.packages[0].kind, wpx_resolve::PackageKind::App);
    assert_eq!(loaded.packages[1].id, "acme/greeting");
    assert_eq!(loaded.packages[1].slug, "greeting");
    assert!(out.lock_written, "first build writes wpx.lock");
    let dist = project.path().join("dist/demo");
    assert!(dist.join("demo.php").is_file());
    assert!(dist.join("src/Demo/plugin.php").is_file());
    assert!(dist.join("src/Greeting/lib.php").is_file());
    assert!(dist.join("assets").is_dir());
    let lock = fs::read_to_string(project.path().join("wpx.lock")).unwrap();
    assert!(lock.contains("acme/greeting"));
    assert!(lock.contains("integrity = \"sha256:"));
}

#[test]
fn changed_dependency_content_is_e_wpx243_even_without_build() {
    let project = standard("lock-drift");
    build_project(project.path(), BuildOptions { update_lock: false, write: true });
    let lib = project.base().join("greeting/lib.wpx");
    fs::write(&lib, "pub fn greet(name: string): string { return \"Hello \" + name }\n\npub fn extra(): int { return 1 }\n").unwrap();
    let err = Project::load(project.path()).expect_err("drift rejected");
    assert!(err.iter().any(|d| d.code == "E-WPX243"), "got {:?}", err);
}

#[test]
fn update_lock_accepts_new_content() {
    let project = standard("lock-update");
    build_project(project.path(), BuildOptions { update_lock: false, write: true });
    let lib = project.base().join("greeting/lib.wpx");
    fs::write(&lib, "pub fn greet(name: string): string { return \"Hi \" + name }\n").unwrap();
    let out = build_project(
        project.path(),
        BuildOptions { update_lock: true, write: true },
    );
    assert_eq!(out.exit_code, 0, "diagnostics: {:?}", out.diagnostics);
    assert!(out.lock_written);
    Project::load(project.path()).expect("clean after relock");
}

#[test]
fn header_manifest_mismatch_is_e_wpx244() {
    let project = standard("header-mismatch");
    let source = APP_SOURCE.replace("version: \"0.1.0\"", "version: \"0.2.0\"");
    project.write("plugin.wpx", &source);
    let out = build_project(project.path(), BuildOptions::default());
    assert_eq!(out.exit_code, 1);
    assert!(codes(&out).contains(&"E-WPX244".to_string()), "{:?}", codes(&out));
}

#[test]
fn missing_native_requirement_is_e_wpx252() {
    let project = standard("native");
    let lib_manifest = format!(
        "{LIB_MANIFEST}\n[native.requires]\n\"symfony/uid\" = \"^6.4\"\n"
    );
    let lib = project.base().join("greeting/wpx.toml");
    fs::write(&lib, lib_manifest).unwrap();
    let err = Project::load(project.path()).expect_err("native requirement missing");
    assert!(err.iter().any(|d| d.code == "E-WPX252"), "got {:?}", err);
}

#[test]
fn namespace_collision_is_e_wpx241() {
    let project = standard("ns-collision");
    let lib_manifest = LIB_MANIFEST.replace("slug = \"greeting\"", "slug = \"demo\"");
    let lib = project.base().join("greeting/wpx.toml");
    fs::write(&lib, lib_manifest).unwrap();
    let err = Project::load(project.path()).expect_err("namespace collision");
    assert!(err.iter().any(|d| d.code == "E-WPX241"), "got {:?}", err);
}

#[test]
fn missing_manifest_is_reported() {
    let project = TempDir::new("no-manifest");
    let err = Project::load(project.path()).expect_err("no manifest");
    assert_eq!(err[0].code, "E-WPX244");
}

#[test]
fn requires_plugins_emit_header_and_runtime_gates() {
    let project = standard("requires");
    let manifest = format!("{APP_MANIFEST}\n[requires.plugins]\nwoocommerce = \">=8.0\"\n");
    project.write("wpx.toml", &manifest);
    let out = build_project(
        project.path(),
        BuildOptions { update_lock: false, write: true },
    );
    assert_eq!(out.exit_code, 0, "diagnostics: {:?}", out.diagnostics);
    let artifact = out.artifact.as_ref().expect("artifact");
    let bootstrap = artifact
        .files
        .iter()
        .find(|f| f.path == "demo.php")
        .expect("bootstrap");
    assert!(bootstrap.contents.contains("Requires Plugins: woocommerce"));
    assert!(bootstrap.contents.contains("'woocommerce' => '>=8.0'"));
    assert!(bootstrap.contents.contains("__wpx_demo_find_plugin("));
    assert!(bootstrap.contents.contains("__wpx_demo_version_satisfies("));
    assert!(bootstrap.contents.contains("\\deactivate_plugins(\\plugin_basename(__FILE__));"));
}

#[test]
fn reference_example_builds_clean() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../examples/student-manager");
    let out = build_project(&root, BuildOptions { update_lock: false, write: false });
    assert_eq!(out.exit_code, 0, "diagnostics: {:?}", out.diagnostics);
    let artifact = out.artifact.as_ref().expect("artifact");
    assert!(artifact.files.len() >= 10, "files: {}", artifact.files.len());
    assert!(artifact
        .files
        .iter()
        .any(|f| f.path == "student-manager.php" && f.contents.contains("Plugin Name: Student Manager")));
}

#[test]
fn package_zip_is_deterministic_and_installable() {
    let t = TempDir::new("package");
    t.write("wpx.toml", APP_MANIFEST);
    t.write("plugin.wpx", APP_SOURCE);
    t.write("../greeting/wpx.toml", LIB_MANIFEST);
    t.write("../greeting/lib.wpx", LIB_SOURCE);

    let out = package_project(t.path(), BuildOptions::default());
    assert_eq!(out.exit_code, 0, "package failed: {:?}", out.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    let zip_path = t.path().join("dist").join("demo.zip");
    assert!(zip_path.is_file(), "dist/demo.zip must exist");
    let bytes1 = fs::read(&zip_path).unwrap();
    assert_eq!(&bytes1[..4], b"PK\x03\x04");
    let text = String::from_utf8_lossy(&bytes1);
    assert!(text.contains("demo/demo.php"), "zip entries must be rooted at the slug");
    assert!(text.contains("Plugin Name:"), "main file header must be inside the zip");

    // Packaging again must produce byte-identical output.
    let out2 = package_project(t.path(), BuildOptions::default());
    assert_eq!(out2.exit_code, 0);
    let bytes2 = fs::read(&zip_path).unwrap();
    assert_eq!(bytes1, bytes2, "packaging must be deterministic");
}

const STRICT_SOURCE: &str = r#"
plugin Demo {
    header {
        name: "Demo"
        slug: "demo"
        version: "0.1.0"
        requires: php ">=8.3", wordpress ">=6.5"
        api: version "v1"
    }

    endpoint GET "/moon" {
        permission: capability("fly_to_moon")
        return { ok: true }
    }
}
"#;

fn strict_manifest(strict: bool) -> String {
    format!(
        r#"
[package]
kind = "app"
name = "Demo"
slug = "demo"
version = "0.1.0"
entry = "plugin.wpx"

[build]
strict_capabilities = {strict}
"#
    )
}

#[test]
fn unknown_capability_warns_by_default() {
    let t = TempDir::new("capwarn");
    t.write("wpx.toml", &strict_manifest(false));
    t.write("plugin.wpx", STRICT_SOURCE);
    let out = build_project(t.path(), BuildOptions::default());
    assert_eq!(out.exit_code, 0, "warning must not fail the build: {:?}", out.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    assert!(out.diagnostics.iter().any(|d| d.code == "E-WPX210" && format!("{:?}", d.severity).contains("Warning")));
}

#[test]
fn strict_capabilities_makes_unknown_capability_an_error() {
    let t = TempDir::new("capstrict");
    t.write("wpx.toml", &strict_manifest(true));
    t.write("plugin.wpx", STRICT_SOURCE);
    let out = build_project(t.path(), BuildOptions::default());
    assert_ne!(out.exit_code, 0, "strict mode must fail the build");
    assert!(out.diagnostics.iter().any(|d| d.code == "E-WPX210" && format!("{:?}", d.severity).contains("Error")));
}

#[test]
fn analyze_flags_loop_nested_queries() {
    let t = TempDir::new("analyze");
    t.write("wpx.toml", r#"
[package]
kind = "app"
name = "Demo"
slug = "demo"
version = "0.1.0"
entry = "plugin.wpx"

[dependencies]
"#);
    t.write("plugin.wpx", r#"
plugin Demo {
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
        advisor_id: int
    }

    model Advisor {
        storage: table
        table: "advisors"
        id: int { primary }
        name: string
    }

    fn advisor_names(): Result<string> {
        let out = ""
        for s in Student.all().limit(10) {
            let adv = Advisor.find_or_fail(s.advisor_id)?
            out = out + adv.name
        }
        return success(out)
    }
}
"#);
    let out = wpx_driver::analyze_project(t.path());
    assert_eq!(out.exit_code, 0, "analyze failed: {:?}", out.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    let report = out.report.expect("report");
    assert_eq!(report.totals.find, 1);
    assert_eq!(report.totals.fetch, 1);
    assert_eq!(report.findings.len(), 1);
    let f = &report.findings[0];
    assert_eq!(f.op, "find");
    assert_eq!(f.context, "loop");
    assert_eq!(f.function, "advisor_names");
    assert!((out.loc)(f.span).starts_with("plugin.wpx:"), "loc: {}", (out.loc)(f.span));
}


const ASSETS_MANIFEST: &str = r#"
[package]
kind = "app"
name = "Demo"
slug = "demo"
version = "0.1.0"
entry = "plugin.wpx"

[assets]
styles = [
    { handle = "demo", file = "assets/site.css", context = "frontend" },
]
scripts = [
    { handle = "demo-admin", file = "assets/admin.js", context = "admin", deps = ["jquery"] },
]
"#;

#[test]
fn assets_copied_and_enqueued() {
    let t = TempDir::new("assets");
    t.write("wpx.toml", ASSETS_MANIFEST);
    t.write("plugin.wpx", STRICT_SOURCE);
    t.write("assets/site.css", ".demo { color: red; }\n");
    t.write("assets/admin.js", "console.log('hi');\n");
    let out = build_project(t.path(), BuildOptions { update_lock: false, write: true });
    assert_eq!(out.exit_code, 0, "build failed: {:?}", out.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    let css = t.path().join("dist/demo/assets/site.css");
    assert!(css.is_file(), "source css must be copied into the artifact");
    assert_eq!(fs::read_to_string(&css).unwrap(), ".demo { color: red; }\n");
    let boot = fs::read_to_string(t.path().join("dist/demo/demo.php")).unwrap();
    assert!(boot.contains("wp_enqueue_style('demo'"), "frontend style enqueue missing:\n{boot}");
    assert!(boot.contains("wp_enqueue_script('demo-admin'"), "admin script enqueue missing:\n{boot}");
    assert!(boot.contains("add_action('wp_enqueue_scripts'"), "frontend hook missing:\n{boot}");
    assert!(boot.contains("add_action('admin_enqueue_scripts'"), "admin hook missing:\n{boot}");
}

#[test]
fn missing_asset_file_fails() {
    let t = TempDir::new("assetsmissing");
    t.write("wpx.toml", ASSETS_MANIFEST);
    t.write("plugin.wpx", STRICT_SOURCE);
    let out = build_project(t.path(), BuildOptions::default());
    assert_ne!(out.exit_code, 0, "declared-but-missing asset file must fail");
    assert!(out.diagnostics.iter().any(|d| d.code == "E-WPX244"));
}

const COMPOSER_MANIFEST: &str = r#"
[package]
kind = "app"
name = "Demo"
slug = "demo"
version = "0.1.0"
entry = "plugin.wpx"

[dependencies]
"acme/lib" = { version = "^1.0" }
"#;

#[test]
fn composer_deps_require_installed_vendor() {
    // Declared composer dep without vendor/ must fail loudly (10.3 audit).
    let t = TempDir::new("composermissing");
    t.write("wpx.toml", COMPOSER_MANIFEST);
    t.write("plugin.wpx", STRICT_SOURCE);
    let out = build_project(t.path(), BuildOptions { update_lock: false, write: true });
    assert_ne!(out.exit_code, 0, "missing vendor must fail the build");
    assert!(out.diagnostics.iter().any(|d| d.code == "E-WPX244" && d.message.contains("vendor/autoload.php")));

    // With vendor/ installed, it is copied and required from bootstrap.
    t.write("vendor/autoload.php", "<?php // fake composer autoload\n");
    t.write("vendor/acme/lib.php", "<?php // lib\n");
    let out = build_project(t.path(), BuildOptions { update_lock: false, write: true });
    assert_eq!(out.exit_code, 0, "build with vendor failed: {:?}", out.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    assert!(t.path().join("dist/demo/vendor/autoload.php").is_file());
    assert!(t.path().join("dist/demo/vendor/acme/lib.php").is_file());
    let boot = fs::read_to_string(t.path().join("dist/demo/demo.php")).unwrap();
    assert!(boot.contains("vendor/autoload.php"), "bootstrap must require vendor autoload:\n{boot}");
}

#[test]
fn vendor_psr4_prefixes_are_rewritten() {
    let t = TempDir::new("vendorrewrite");
    t.write("wpx.toml", COMPOSER_MANIFEST);
    t.write("plugin.wpx", STRICT_SOURCE);
    // Minimal fake composer tree (offline; mirrors Composer 2 output shape).
    t.write("vendor/autoload.php", "<?php\n");
    t.write(
        "vendor/composer/installed.json",
        r#"{"packages":[{"name":"acme/lib","autoload":{"psr-4":{"Acme\\Lib\\":["src/"]}}}]}"#,
    );
    t.write(
        "vendor/acme/lib/src/Thing.php",
        "<?php\nnamespace Acme\\Lib;\nclass Thing {}\n",
    );
    t.write(
        "vendor/composer/autoload_psr4.php",
        "<?php\nreturn array(\n    'Acme\\\\Lib\\\\' => array($vendorDir . '/acme/lib/src'),\n);\n",
    );
    t.write(
        "vendor/composer/autoload_static.php",
        "<?php\nnamespace Composer\\Autoload;\nclass ComposerStaticInitX\n{\n    public static $prefixLengthsPsr4 = array (\n        'A' =>\n        array (\n            'Acme\\\\Lib\\\\' => 10,\n        ),\n    );\n    public static $prefixDirsPsr4 = array (\n        'Acme\\\\Lib\\\\' =>\n        array (\n            0 => __DIR__ . '/..' . '/acme/lib/src',\n        ),\n    );\n}\n",
    );
    let out = build_project(t.path(), BuildOptions { update_lock: false, write: true });
    assert_eq!(out.exit_code, 0, "build failed: {:?}", out.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());

    let thing = fs::read_to_string(t.path().join("dist/demo/vendor/acme/lib/src/Thing.php")).unwrap();
    assert!(thing.contains("namespace Demo\\Vendor\\Acme\\Lib;"), "namespace rewritten: {thing}");
    let psr4 = fs::read_to_string(t.path().join("dist/demo/vendor/composer/autoload_psr4.php")).unwrap();
    assert!(psr4.contains("'Demo\\\\Vendor\\\\Acme\\\\Lib\\\\'"), "psr4 key rewritten: {psr4}");
    let statik = fs::read_to_string(t.path().join("dist/demo/vendor/composer/autoload_static.php")).unwrap();
    // Bucket letter must be the new prefix's first letter, length = full prefix length.
    assert!(statik.contains("'D' =>"), "static bucket relabelled:\n{statik}");
    assert!(statik.contains("'Demo\\\\Vendor\\\\Acme\\\\Lib\\\\' => 21,"), "static length corrected:\n{statik}");
}

#[test]
fn admin_footer_filters_emitted_when_declared() {
    let t = TempDir::new("adminfooter");
    t.write("wpx.toml", r#"
[package]
kind = "app"
name = "Demo"
slug = "demo"
version = "0.1.0"
entry = "plugin.wpx"

[dependencies]

[admin]
footer_text = "Built by Acme"
footer_version = ""
"#);
    t.write("plugin.wpx", STRICT_SOURCE);
    let out = build_project(t.path(), BuildOptions { update_lock: false, write: true });
    assert_eq!(out.exit_code, 0, "build failed: {:?}", out.diagnostics.iter().map(|d| &d.code).collect::<Vec<_>>());
    let boot = fs::read_to_string(t.path().join("dist/demo/demo.php")).unwrap();
    assert!(boot.contains("add_filter('admin_footer_text'"), "footer_text filter missing:\n{boot}");
    assert!(boot.contains("Built by Acme"), "footer text value:\n{boot}");
    assert!(boot.contains("add_filter('update_footer'"), "footer_version filter missing:\n{boot}");
}

#[test]
fn admin_footer_absent_by_default() {
    let t = TempDir::new("adminfooterdefault");
    t.write("wpx.toml", &strict_manifest(false));
    t.write("plugin.wpx", STRICT_SOURCE);
    let out = build_project(t.path(), BuildOptions { update_lock: false, write: true });
    assert_eq!(out.exit_code, 0);
    let boot = fs::read_to_string(t.path().join("dist/demo/demo.php")).unwrap();
    assert!(!boot.contains("admin_footer_text"), "no footer filter expected by default");
}
