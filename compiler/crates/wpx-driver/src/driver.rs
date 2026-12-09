use wpx_ast::{CompilationUnit, HeaderEntry, Span};
use wpx_check::check_project_typed;
use wpx_diagnostics::{exit_code, has_errors, sort_diagnostics, Diagnostic, Phase, Severity};
use wpx_gen_php::{generate, GeneratedArtifact};
use wpx_resolve::{PackageInput, ResolvedProject};
use wpx_wpir::wpir::{validate_for_target, PhpTarget};
use wpx_wpir::lower_project;

pub struct CompileOutcome {
    pub artifact: Option<GeneratedArtifact>,
    pub diagnostics: Vec<Diagnostic>,
    pub exit_code: i32,
}

pub fn compile(app_package_id: &str, packages: &[PackageInput]) -> CompileOutcome {
    let (resolved, types) = match check_project_typed(app_package_id, packages) {
        Ok(v) => v,
        Err(mut ds) => {
            sort_diagnostics(&mut ds, &[]);
            let code = exit_code(&ds);
            return CompileOutcome { artifact: None, diagnostics: ds, exit_code: code };
        }
    };
    let program = lower_project(&resolved, &types);
    let target_errors = validate_for_target(&PhpTarget, &program);
    let mut ds = resolved.diagnostics.clone();
    for e in target_errors {
        ds.push(Diagnostic::error("E-WPX100", e, Span::new(0, 0, 0), None, Phase::Generate));
    }
    ds.extend(header_matrix_diags(&resolved));
    sort_with_order(&mut ds, &resolved);
    if has_errors(&ds) {
        let code = exit_code(&ds);
        return CompileOutcome { artifact: None, diagnostics: ds, exit_code: code };
    }
    let artifact = generate(&resolved, &program);
    CompileOutcome { artifact: Some(artifact), diagnostics: ds, exit_code: 0 }
}

fn sort_with_order(diags: &mut Vec<Diagnostic>, resolved: &ResolvedProject) {
    let order: Vec<u32> = resolved.files.iter().map(|f| unit_file_id(&f.unit)).collect();
    sort_diagnostics(diags, &order);
}

fn unit_file_id(unit: &CompilationUnit) -> u32 {
    match unit {
        CompilationUnit::App(a) => a.span.file_id,
        CompilationUnit::Module(m) => m.span.file_id,
    }
}

fn header_matrix_diags(resolved: &ResolvedProject) -> Vec<Diagnostic> {
    let mut out: Vec<Diagnostic> = Vec::new();
    for f in &resolved.files {
        let CompilationUnit::App(a) = &f.unit else { continue };
        for e in &a.plugin.header.entries {
            let HeaderEntry::Requires { requirements, span } = e else { continue };
            for r in requirements {
                let Some((major, minor)) = first_version(&r.constraint) else { continue };
                let (below, above): ((u32, u32), (u32, u32)) = match r.target.as_str() {
                    "php" => ((8, 3), (8, 5)),
                    "wordpress" => ((6, 5), (7, 2)),
                    _ => continue,
                };
                if (major, minor) < below {
                    out.push(Diagnostic { severity: Severity::Error, code: "E-WPX267".to_string(), message: format!("{} requirement {} is below the technical minimum {}.{}", r.target, r.constraint, below.0, below.1), spans: vec![*span], hint: None, phase: Phase::Load });
                } else if (major, minor) > above {
                    out.push(Diagnostic { severity: Severity::Warning, code: "E-WPX267".to_string(), message: format!("{} requirement {} is above the tested ceiling {}.{}", r.target, r.constraint, above.0, above.1), spans: vec![*span], hint: None, phase: Phase::Load });
                }
            }
        }
        break;
    }
    out
}

fn first_version(constraint: &str) -> Option<(u32, u32)> {
    let chars: Vec<char> = constraint.chars().collect();
    let mut i = 0;
    while i < chars.len() && !chars[i].is_ascii_digit() {
        i += 1;
    }
    if i >= chars.len() {
        return None;
    }
    let start = i;
    while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
        i += 1;
    }
    let text: String = chars[start..i].iter().collect();
    let mut parts = text.split('.');
    let major: u32 = parts.next()?.parse().ok()?;
    let minor: u32 = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    Some((major, minor))
}
