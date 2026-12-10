//! `wpx` driver CLI (4.3 §7 contract, Phase 9.1 hardening).
//!
//! Commands: build (default), check, package, analyze.
//! Exit codes: 0 success · 1 diagnostics contained errors · 2 usage/IO.

use std::path::PathBuf;
use std::process::ExitCode;

use wpx_diagnostics::{render_json, render_text, Sources};
use wpx_driver::{analyze_project, build_project, check_project, package_project, scaffold_project, BuildOptions};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Text,
    Json,
}

struct Args {
    command: String,
    project: PathBuf,
    project_explicit: bool,
    update_lock: bool,
    write: bool,
    format: Format,
    force: bool,
    with_db: bool,
    dry_run: bool,
    wp_path: Option<PathBuf>,
    slug: Option<String>,
    tag: Option<String>,
    rest: Vec<String>,
}

enum Parsed {
    Run(Box<Args>),
    Exit(ExitCode),
}

fn parse_args(args: &[String]) -> Parsed {
    let mut command: Option<String> = None;
    let mut project: Option<PathBuf> = None;
    let mut force = false;
    let mut with_db = false;
    let mut dry_run = false;
    let mut wp_path: Option<PathBuf> = None;
    let mut slug: Option<String> = None;
    let mut tag: Option<String> = None;
    let mut rest: Vec<String> = Vec::new();
    let mut update_lock = false;
    let mut write = true;
    let mut format = Format::Text;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "build" | "check" | "package" | "analyze" | "new" | "lsp" | "map" | "watch" | "test" | "pack" | "add" | "clean" => {
                if command.is_some() {
                    return Parsed::Exit(usage(&format!("unexpected command `{arg}`")));
                }
                command = Some(arg.to_string());
                if arg == "check" {
                    write = false;
                }
            }
            "help" => {
                print_usage();
                return Parsed::Exit(ExitCode::SUCCESS);
            }
            "--project" => {
                i += 1;
                match args.get(i) {
                    Some(p) => project = Some(PathBuf::from(p)),
                    None => return Parsed::Exit(usage("--project needs a directory")),
                }
            }
            "--update-lock" => update_lock = true,
            "--force" => force = true,
            "--with-db" => with_db = true,
            "--dry-run" => dry_run = true,
            "--wp" => {
                i += 1;
                match args.get(i) {
                    Some(v) => wp_path = Some(PathBuf::from(v)),
                    None => return Parsed::Exit(usage("--wp needs a WordPress root path")),
                }
            }
            "--tag" => {
                i += 1;
                match args.get(i) {
                    Some(v) => tag = Some(v.clone()),
                    None => return Parsed::Exit(usage("--tag needs a value")),
                }
            }
            "--slug" => {
                i += 1;
                match args.get(i) {
                    Some(v) => slug = Some(v.clone()),
                    None => return Parsed::Exit(usage("--slug needs a value")),
                }
            }
            "--no-write" => write = false,
            "--json" => format = Format::Json,
            "--format" => {
                i += 1;
                match args.get(i).map(|s| s.as_str()) {
                    Some("json") => format = Format::Json,
                    Some("text") => format = Format::Text,
                    Some(other) => return Parsed::Exit(usage(&format!("unknown format `{other}` (expected json or text)"))),
                    None => return Parsed::Exit(usage("--format needs a value (json or text)")),
                }
            }
            "-h" | "--help" => {
                print_usage();
                return Parsed::Exit(ExitCode::SUCCESS);
            }
            "-V" | "--version" => {
                outln(&format!("wpx {}", env!("CARGO_PKG_VERSION")));
                return Parsed::Exit(ExitCode::SUCCESS);
            }
            other if other.starts_with('-') => {
                return Parsed::Exit(usage(&format!("unknown argument `{other}`")));
            }
            other => {
                // Positional: project directory (or map/add arguments).
                if matches!(command.as_deref(), Some("map") | Some("add")) {
                    rest.push(other.to_string());
                } else if project.is_some() {
                    return Parsed::Exit(usage(&format!("unexpected argument `{other}`")));
                } else {
                    project = Some(PathBuf::from(other));
                }
            }
        }
        i += 1;
    }
    let project_explicit = project.is_some();
    Parsed::Run(Box::new(Args {
        command: command.unwrap_or_else(|| "build".to_string()),
        project: project.unwrap_or_else(|| PathBuf::from(".")),
        project_explicit,
        update_lock,
        write,
        format,
        force,
        with_db,
        dry_run,
        wp_path,
        slug,
        tag,
        rest,
    }))
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = match parse_args(&argv) {
        Parsed::Exit(code) => return code,
        Parsed::Run(a) => *a,
    };
    let json = args.format == Format::Json;

    if args.command == "clean" {
        return match wpx_driver::clean_project(&args.project, args.wp_path.as_deref(), args.with_db, args.dry_run) {
            Ok(report) => {
                if !json {
                    for a in &report.actions {
                        eprintln!("clean: {a}");
                    }
                    eprintln!(
                        "cleaned {} from {} ({})",
                        report.slug,
                        report.wp_root.display(),
                        if report.with_db { "plugin + database" } else { "plugin only" }
                    );
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(2)
            }
        };
    }

    if args.command == "pack" {
        return match wpx_driver::pack::pack_library(&args.project) {
            Ok(path) => {
                eprintln!("packed library -> {}", path.display());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(2)
            }
        };
    }

    if args.command == "add" {
        let Some(source) = args.rest.first() else {
            return usage("add needs a source: wpx add <path|git-url> [--tag T]");
        };
        return match wpx_driver::pack::add_dependency(&args.project, source, args.tag.as_deref()) {
            Ok(id) => {
                eprintln!("added dependency \"{id}\"");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(2)
            }
        };
    }

    if args.command == "test" {
        let outcome = wpx_driver::run_test_gate(&args.project);
        print_diags(&outcome.diagnostics, json);
        if !json {
            for (name, ok, detail) in &outcome.steps {
                eprintln!("test: {} {} ({})", name, if *ok { "ok" } else { "FAIL" }, detail);
            }
            eprintln!("test: {}", if outcome.exit_code == 0 { "PASS" } else { "FAIL" });
        }
        return ExitCode::from(outcome.exit_code as u8);
    }

    if args.command == "watch" {
        let code = wpx_driver::watch_project(&args.project, std::time::Duration::from_millis(300), &mut |ev| {
            use wpx_driver::WatchEvent;
            match ev {
                WatchEvent::Built { files, optimizations } => {
                    eprintln!("rebuilt ok ({files} files{opt})", opt = if optimizations > 0 { format!(", {optimizations} optimizations") } else { String::new() });
                }
                WatchEvent::Failed { diagnostics } => {
                    eprintln!("rebuild failed ({diagnostics} diagnostic(s)) — fix and save to retry");
                }
            }
        });
        return ExitCode::from(code as u8);
    }

    if args.command == "map" {
        let (file, line) = match (args.rest.first(), args.rest.get(1)) {
            (Some(f), Some(l)) => (f.clone(), l.clone()),
            _ => return usage("map needs <generated.php> <line>"),
        };
        let line_no: u32 = match line.parse() {
            Ok(n) => n,
            Err(_) => return usage(&format!("invalid line number `{line}`")),
        };
        let root_arg = if args.project_explicit { Some(args.project.as_path()) } else { None };
        return match wpx_driver::sourcemap::lookup_command(root_arg, std::path::Path::new(&file), line_no) {
            Ok(site) => {
                println!("{site}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(2)
            }
        };
    }

    if args.command == "lsp" {
        return ExitCode::from(wpx_driver::lsp::run_stdio() as u8);
    }

    if args.command == "new" {
        if !args.project_explicit {
            return usage("new needs a target directory: wpx new <dir>");
        }
        return match scaffold_project(&args.project, args.slug.as_deref(), args.force) {
            Ok(dir) => {
                eprintln!("created {} at {}", args.project.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), dir.display());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(2)
            }
        };
    }

    if args.command == "analyze" {
        let outcome = analyze_project(&args.project);
        if outcome.exit_code != 0 {
            print_diags(&outcome.diagnostics, json);
            return ExitCode::from(outcome.exit_code as u8);
        }
        let report = outcome.report.expect("report on success");
        if json {
            println!("{}", wpx_driver::analyze::render_json(&report, &outcome.loc));
        } else {
            print!("{}", wpx_driver::analyze::render_text(&report, &outcome.loc));
        }
        return ExitCode::SUCCESS;
    }

    if args.command == "check" {
        let outcome = check_project(&args.project);
        print_diags(&outcome.diagnostics, json);
        if outcome.exit_code != 0 {
            return ExitCode::from(outcome.exit_code as u8);
        }
        if !json {
            if let Some(slug) = &outcome.slug {
                eprintln!("checked {} ({} source files, no output written)", slug, outcome.file_count);
            }
        }
        return ExitCode::SUCCESS;
    }

    let outcome = if args.command == "package" {
        package_project(&args.project, BuildOptions { update_lock: args.update_lock, write: args.write })
    } else {
        build_project(&args.project, BuildOptions { update_lock: args.update_lock, write: args.write })
    };
    print_diags(&outcome.diagnostics, json);
    if outcome.exit_code != 0 {
        return ExitCode::from(outcome.exit_code as u8);
    }
    if !json {
        match (&outcome.output_dir, &outcome.artifact) {
            (Some(dir), Some(artifact)) if args.write => {
                if args.command == "package" {
                    eprintln!(
                        "packaged {} ({} files) → {}",
                        artifact.slug,
                        artifact.files.len(),
                        dir.parent().map(|p| p.join(format!("{}.zip", artifact.slug))).unwrap_or_else(|| dir.clone()).display()
                    );
                } else {
                    eprintln!(
                        "built {} ({} files) → {}",
                        artifact.slug,
                        artifact.files.len(),
                        dir.display()
                    );
                }
            }
            (_, Some(artifact)) => {
                eprintln!("checked {} ({} files, no output written)", artifact.slug, artifact.files.len());
            }
            _ => {}
        }
        if outcome.lock_written {
            eprintln!("wrote wpx.lock");
        }
        if outcome.optimizations > 0 {
            eprintln!("optimized: {} transformation(s)", outcome.optimizations);
        }
    }
    ExitCode::SUCCESS
}

fn print_diags(diagnostics: &[wpx_diagnostics::Diagnostic], json: bool) {
    let sources = Sources::new();
    let text = if json {
        render_json(diagnostics, &sources)
    } else {
        render_text(diagnostics, &sources)
    };
    if !text.trim().is_empty() {
        if json {
            println!("{text}");
        } else {
            eprint!("{text}");
        }
    }
}

fn outln(line: &str) {
    use std::io::Write;
    let mut so = std::io::stdout().lock();
    let _ = writeln!(so, "{line}");
}

fn usage(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    print_usage();
    ExitCode::from(2)
}

fn print_usage() {
    outln(&format!("wpx {}", env!("CARGO_PKG_VERSION")));
    outln("usage: wpx <command> [DIR] [options]");
    outln("");
    outln("commands:");
    for (name, desc) in [
        ("build", "compile the project into dist/<slug>/ (default)"),
        ("check", "resolve + type-check only (no generation; CI/LSP fast path)"),
        ("package", "build and write the installable dist/<slug>.zip"),
        ("analyze", "static query analysis report (callsites, loop-nested findings)"),
        ("new", "scaffold a starter project at DIR"),
        ("lsp", "run the WPX language server over stdio"),
        ("map", "map a generated PHP line back to its WPX source"),
        ("watch", "rebuild on source changes until interrupted"),
        ("test", "check + build + lint generated PHP/JS"),
        ("pack", "pack a library project into dist/<slug>-<version>.zip"),
        ("add", "add a path/git dependency to wpx.toml"),
        ("clean", "uninstall the plugin from a WP site (--with-db drops its tables)"),
    ] {
        outln(&format!("  {name:<8} {desc}"));
    }
    outln("");
    outln("options:");
    outln("  --project DIR     project directory (or positional DIR)");
    outln("  --format FORMAT   text (default) or json diagnostics");
    outln("  --json            shorthand for --format json");
    outln("  --update-lock     rewrite wpx.lock");
    outln("  --no-write        do not write output (build behaves like check)");
    outln("  --force           scaffold into an existing non-empty directory (new)");
    outln("  --slug SLUG       override the derived slug (new)");
    outln("  --tag TAG         pin a git dependency by tag (add)");
    outln("  --wp PATH         WordPress root for clean (default: search upward)");
    outln("  --with-db         clean also drops plugin tables (clean)");
    outln("  --dry-run         print planned clean actions only (clean)");
    outln("  -h, --help        show this help");
    outln("  -V, --version     show version");
    outln("");
    outln("exit codes: 0 success · 1 diagnostics contained errors · 2 usage/IO failure");
}
