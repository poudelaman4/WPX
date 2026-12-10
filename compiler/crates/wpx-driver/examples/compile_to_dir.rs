use std::fs;
use std::path::Path;

use wpx_driver::compile;
use wpx_resolve::{PackageInput, PackageKind, SourceFile};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: compile_to_dir <main.wpx> <outdir>");
        std::process::exit(2);
    }
    let src_path = &args[1];
    let out_dir = Path::new(&args[2]);
    let source = fs::read_to_string(src_path).expect("read input");
    let fname = Path::new(src_path).file_name().unwrap().to_string_lossy().to_string();
    let pkgs = vec![PackageInput {
        id: "app".to_string(),
        slug: "app".to_string(),
        kind: PackageKind::App,
        entry: fname.clone(),
        files: vec![SourceFile { path: fname, source: source.clone() }],
        strict_capabilities: false,
    }];
    let outcome = compile("app", &pkgs);
    for d in &outcome.diagnostics {
        let sev = match d.severity {
            wpx_diagnostics::Severity::Error => "error",
            wpx_diagnostics::Severity::Warning => "warning",
        };
        eprintln!("[{}] {}: {}", d.code, sev, d.message);
    }
    if outcome.exit_code != 0 {
        std::process::exit(outcome.exit_code);
    }
    let artifact = outcome.artifact.expect("artifact on success");
    for f in &artifact.files {
        let dest = out_dir.join(&f.path);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        fs::write(&dest, &f.contents).expect("write file");
        println!("wrote {}", dest.display());
    }
}
