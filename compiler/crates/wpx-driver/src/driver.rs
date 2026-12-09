use wpx_ast::{CompilationUnit, Span};
use wpx_check::check_project_typed;
use wpx_diagnostics::{exit_code, sort_diagnostics, Diagnostic};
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
    if !target_errors.is_empty() {
        let mut ds: Vec<Diagnostic> = resolved.diagnostics.clone();
        for e in target_errors {
            ds.push(Diagnostic::error("E-WPX100", e, Span::new(0, 0, 0), None, wpx_diagnostics::Phase::Generate));
        }
        sort_with_order(&mut ds, &resolved);
        let code = exit_code(&ds);
        return CompileOutcome { artifact: None, diagnostics: ds, exit_code: code };
    }
    let artifact = generate(&resolved, &program);
    let mut ds = resolved.diagnostics.clone();
    sort_with_order(&mut ds, &resolved);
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
