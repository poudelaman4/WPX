use wpx_ast::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Load,
    Lex,
    Parse,
    Resolve,
    Check,
    Lower,
    Generate,
    Assemble,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    pub spans: Vec<Span>,
    pub hint: Option<String>,
    pub phase: Phase,
}

impl Diagnostic {
    pub fn error(code: &str, message: String, span: Span, hint: Option<String>, phase: Phase) -> Self {
        Diagnostic {
            severity: Severity::Error,
            code: code.to_string(),
            message,
            spans: vec![span],
            hint,
            phase,
        }
    }

    pub fn warning(code: &str, message: String, span: Span, hint: Option<String>, phase: Phase) -> Self {
        Diagnostic {
            severity: Severity::Warning,
            code: code.to_string(),
            message,
            spans: vec![span],
            hint,
            phase,
        }
    }
}
