pub use diagnostic::{Diagnostic, Phase, Severity};
pub use render::{exit_code, has_errors, locate, phase_str, render_json, render_text, sort_diagnostics, severity_str, Located, Sources};

mod diagnostic;
pub mod render;
