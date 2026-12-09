use std::collections::HashMap;

use wpx_ast::Span;

use crate::diagnostic::{Diagnostic, Phase, Severity};

pub type Sources = HashMap<u32, (String, String)>;

pub fn severity_str(s: Severity) -> &'static str {
    match s {
        Severity::Error => "error",
        Severity::Warning => "warning",
    }
}

pub fn phase_str(p: Phase) -> &'static str {
    match p {
        Phase::Load => "load",
        Phase::Lex => "lex",
        Phase::Parse => "parse",
        Phase::Resolve => "resolve",
        Phase::Check => "check",
        Phase::Lower => "lower",
        Phase::Generate => "generate",
        Phase::Assemble => "assemble",
    }
}

pub fn has_errors(diags: &[Diagnostic]) -> bool {
    diags.iter().any(|d| d.severity == Severity::Error)
}

pub fn exit_code(diags: &[Diagnostic]) -> i32 {
    if has_errors(diags) { 1 } else { 0 }
}

pub fn sort_diagnostics(diags: &mut Vec<Diagnostic>, file_order: &[u32]) {
    diags.sort_by(|a, b| {
        let fa = a.spans.first().map(|s| s.file_id).unwrap_or(0);
        let fb = b.spans.first().map(|s| s.file_id).unwrap_or(0);
        let oa = order_index(file_order, fa);
        let ob = order_index(file_order, fb);
        oa.cmp(&ob)
            .then_with(|| a.spans.first().map(|s| s.start).unwrap_or(0).cmp(&b.spans.first().map(|s| s.start).unwrap_or(0)))
            .then_with(|| a.code.cmp(&b.code))
    });
}

fn order_index(order: &[u32], file_id: u32) -> usize {
    order.iter().position(|&f| f == file_id).unwrap_or(usize::MAX)
}

pub struct Located {
    pub path: String,
    pub line: usize,
    pub col: usize,
    pub line_text: String,
    pub caret_len: usize,
}

pub fn locate(sources: &Sources, span: Span) -> Option<Located> {
    let (path, source) = sources.get(&span.file_id)?;
    let (line, col, line_text, line_start_byte) = line_col(source, span.start as usize);
    let line_end = line_text_end(source, span.start as usize);
    let span_end = (span.end as usize).min(line_end).max(span.start as usize);
    let caret_source = &source[span.start as usize..span_end];
    let caret_len = caret_source.chars().count().max(1);
    let _ = line_start_byte;
    Some(Located { path: path.clone(), line, col, line_text, caret_len })
}

fn line_col(source: &str, byte_pos: usize) -> (usize, usize, String, usize) {
    let pos = byte_pos.min(source.len());
    let prefix = &source[..floor_char_boundary(source, pos)];
    let line_no = prefix.matches('\n').count() + 1;
    let line_start = prefix.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let col = prefix[line_start..].chars().count() + 1;
    let line_text = line_text_at(source, pos).to_string();
    (line_no, col, line_text, line_start)
}

fn floor_char_boundary(s: &str, mut pos: usize) -> usize {
    if pos >= s.len() {
        return s.len();
    }
    while !s.is_char_boundary(pos) {
        pos -= 1;
    }
    pos
}

fn line_text_at(source: &str, byte_pos: usize) -> &str {
    let pos = byte_pos.min(source.len());
    let start = source[..floor_char_boundary(source, pos)].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = source[pos..].find('\n').map(|i| pos + i).unwrap_or(source.len());
    let text = &source[start..end];
    text.strip_suffix('\r').unwrap_or(text)
}

fn line_text_end(source: &str, byte_pos: usize) -> usize {
    let pos = byte_pos.min(source.len());
    source[pos..].find('\n').map(|i| pos + i).unwrap_or(source.len())
}

pub fn render_text(diags: &[Diagnostic], sources: &Sources) -> String {
    let mut out = String::new();
    for (idx, d) in diags.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        out.push_str(&format!("{}[{}]: {}\n", severity_str(d.severity), d.code, d.message));
        if let Some(primary) = d.spans.first() {
            match locate(sources, *primary) {
                Some(loc) => {
                    out.push_str(&format!("  --> {}:{}:{}\n", loc.path, loc.line, loc.col));
                    let width = loc.line.to_string().len();
                    let pad = " ".repeat(width);
                    out.push_str(&format!("{} |\n", pad));
                    out.push_str(&format!("{} | {}\n", loc.line, loc.line_text));
                    let caret_pad = " ".repeat(loc.col - 1);
                    let carets = "^".repeat(loc.caret_len);
                    out.push_str(&format!("{} | {}{}\n", pad, caret_pad, carets));
                }
                None => {
                    out.push_str(&format!("  --> file#{}:{}-{}\n", primary.file_id, primary.start, primary.end));
                }
            }
            for related in d.spans.iter().skip(1) {
                match locate(sources, *related) {
                    Some(loc) => out.push_str(&format!("  ::: {}:{}:{}\n", loc.path, loc.line, loc.col)),
                    None => out.push_str(&format!("  ::: file#{}:{}-{}\n", related.file_id, related.start, related.end)),
                }
            }
        }
        if let Some(hint) = &d.hint {
            out.push_str(&format!("  = hint: {}\n", hint));
        }
    }
    out
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn render_json(diags: &[Diagnostic], sources: &Sources) -> String {
    let mut out = String::from("[");
    for (idx, d) in diags.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"severity\":\"{}\",\"code\":\"{}\",\"message\":\"{}\",\"spans\":[",
            severity_str(d.severity),
            escape_json(&d.code),
            escape_json(&d.message)
        ));
        for (si, sp) in d.spans.iter().enumerate() {
            if si > 0 {
                out.push(',');
            }
            match locate(sources, *sp) {
                Some(loc) => out.push_str(&format!(
                    "{{\"file\":\"{}\",\"file_id\":{},\"line\":{},\"col\":{},\"start\":{},\"end\":{}}}",
                    escape_json(&loc.path),
                    sp.file_id,
                    loc.line,
                    loc.col,
                    sp.start,
                    sp.end
                )),
                None => out.push_str(&format!(
                    "{{\"file\":null,\"file_id\":{},\"line\":null,\"col\":null,\"start\":{},\"end\":{}}}",
                    sp.file_id, sp.start, sp.end
                )),
            }
        }
        out.push_str("],\"hint\":");
        match &d.hint {
            Some(h) => out.push_str(&format!("\"{}\"", escape_json(h))),
            None => out.push_str("null"),
        }
        out.push_str(&format!(",\"phase\":\"{}\"}}", phase_str(d.phase)));
    }
    out.push(']');
    out
}
