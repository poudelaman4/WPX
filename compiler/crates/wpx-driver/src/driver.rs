use wpx_ast::{CompilationUnit, HeaderEntry, Span};
use wpx_check::check_project_typed;
use wpx_diagnostics::{exit_code, has_errors, sort_diagnostics, Diagnostic, Phase, Severity};
use wpx_gen_php::gen::GenOptions;
use wpx_gen_php::{generate_with_options, GeneratedArtifact};
use wpx_resolve::{PackageInput, ResolvedProject};
use wpx_wpir::wpir::{validate_for_target, PhpTarget};
use wpx_wpir::lower_project;

use crate::manifest::Manifest;

pub struct CompileOutcome {
    pub artifact: Option<GeneratedArtifact>,
    pub diagnostics: Vec<Diagnostic>,
    pub exit_code: i32,
    /// WPIR optimization transformations applied (dead code + folds).
    pub optimizations: usize,
}

pub fn compile(app_package_id: &str, packages: &[PackageInput]) -> CompileOutcome {
    compile_with_manifest(app_package_id, packages, None)
}

/// Compile with an optional `wpx.toml` manifest so header ↔ manifest checks
/// (E-WPX244) run before generation is accepted.
pub fn compile_with_manifest(
    app_package_id: &str,
    packages: &[PackageInput],
    manifest: Option<&Manifest>,
) -> CompileOutcome {
    let (resolved, types) = match check_project_typed(app_package_id, packages) {
        Ok(v) => v,
        Err(mut ds) => {
            sort_diagnostics(&mut ds, &[]);
            let code = exit_code(&ds);
            return CompileOutcome { artifact: None, diagnostics: ds, exit_code: code, optimizations: 0 };
        }
    };
    let mut program = lower_project(&resolved, &types);
    let opt_stats = wpx_wpir::optimize_program(&mut program);
    let target_errors = validate_for_target(&PhpTarget, &program);
    let mut ds = resolved.diagnostics.clone();
    for e in target_errors {
        ds.push(Diagnostic::error("E-WPX100", e, Span::new(0, 0, 0), None, Phase::Generate));
    }
    ds.extend(header_matrix_diags(&resolved));
    if let Some(manifest) = manifest {
        ds.extend(crate::project::header_manifest_diags(&resolved, manifest));
    }
    sort_with_order(&mut ds, &resolved);
    if has_errors(&ds) {
        let code = exit_code(&ds);
        return CompileOutcome { artifact: None, diagnostics: ds, exit_code: code, optimizations: 0 };
    }
    let options = GenOptions {
        requires_plugins: manifest
            .map(|m| m.requires_plugins.clone())
            .unwrap_or_default(),
        assets: manifest
            .map(|m| {
                m.assets
                    .iter()
                    .map(|a| wpx_gen_php::GenAsset {
                        is_script: a.is_script,
                        handle: a.handle.clone(),
                        file: a.file.clone(),
                        context: match a.context {
                            crate::manifest::AssetContext::Frontend => wpx_gen_php::GenAssetContext::Frontend,
                            crate::manifest::AssetContext::Admin => wpx_gen_php::GenAssetContext::Admin,
                            crate::manifest::AssetContext::Editor => wpx_gen_php::GenAssetContext::Editor,
                        },
                        deps: a.deps.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        vendor_autoload: manifest.map(|m| !m.composer_dependencies().is_empty()).unwrap_or(false),
        admin_footer_text: manifest.and_then(|m| m.admin_footer_text.clone()),
        admin_footer_version: manifest.and_then(|m| m.admin_footer_version.clone()),
    };
    let mut artifact = generate_with_options(&resolved, &program, &options);
    let api_version = resolved
        .files
        .iter()
        .find_map(|f| match &f.unit {
            wpx_ast::CompilationUnit::App(a) => a
                .plugin
                .header
                .entries
                .iter()
                .find_map(|e| match e {
                    wpx_ast::HeaderEntry::ApiVersion { value, .. } => Some(value.clone()),
                    _ => None,
                }),
            _ => None,
        })
        .unwrap_or_else(|| "v1".to_string());
    match wpx_gen_js::generate_js(&program, &artifact.slug.clone(), &api_version) {
        Ok(js_files) => {
            for f in js_files {
                if !f.line_maps.is_empty() {
                    artifact.js_line_maps.insert(f.path.clone(), f.line_maps);
                }
                artifact.files.push(wpx_gen_php::GenFile { path: f.path, contents: f.contents });
            }
        }
        Err(e) => {
            ds.push(Diagnostic::error("E-WPX100", e, Span::new(0, 0, 0), None, Phase::Generate));
            let code = exit_code(&ds);
            return CompileOutcome { artifact: None, diagnostics: ds, exit_code: code, optimizations: opt_stats.total() };
        }
    }
    crate::sourcemap::build_maps(
        &mut artifact,
        &resolved,
        packages,
        manifest.map(|m| m.output.as_str()).unwrap_or("dist"),
    );
    CompileOutcome { artifact: Some(artifact), diagnostics: ds, exit_code: 0, optimizations: opt_stats.total() }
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

pub(crate) fn header_matrix_diags(resolved: &ResolvedProject) -> Vec<Diagnostic> {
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
