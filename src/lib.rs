//! Hidden-content scanner. Reads bytes, never runs anything it reads.
//! Standard library only.

pub mod chars;
pub mod css;
pub mod demo;
pub mod markup;
pub mod model;
pub mod pdf;
pub mod phrases;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use model::{Finding, Kind, Severity, MAX_FINDINGS, MAX_INPUT, RULES};

pub struct Report {
    pub kind: Kind,
    pub bytes: usize,
    pub findings: Vec<Finding>,
    pub truncated: bool,
}

impl Report {
    pub fn worst(&self) -> Option<Severity> {
        self.findings.iter().map(|f| f.severity).max()
    }
    /// True when something at medium or above was found.
    pub fn flagged(&self) -> bool {
        self.worst().map(|s| s >= Severity::Medium).unwrap_or(false)
    }

    pub fn to_json(&self) -> String {
        let mut s = String::from("{");
        s.push_str(&format!("\"kind\":{},\"bytes\":{},\"truncated\":{},", model::json_str(self.kind.name()), self.bytes, self.truncated));
        s.push_str(&format!("\"worst\":{},\"findings\":[", model::json_str(self.worst().map(|w| w.name()).unwrap_or("none"))));
        for (i, f) in self.findings.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"rule\":{},\"severity\":{},\"line\":{},\"col\":{},\"message\":{},\"snippet\":{}}}",
                model::json_str(f.rule),
                model::json_str(f.severity.name()),
                f.line,
                f.col,
                model::json_str(&f.message),
                model::json_str(&f.snippet)
            ));
        }
        s.push_str("]}");
        s
    }
}

/// Scan bytes as the given kind. Returns Err for input that is too large.
pub fn scan(bytes: &[u8], kind: Kind) -> Result<Report, String> {
    if bytes.len() > MAX_INPUT {
        return Err(format!("input is larger than {MAX_INPUT} bytes"));
    }
    if kind == Kind::Pdf && !bytes.starts_with(b"%PDF-") {
        return Err("not a PDF (missing %PDF- header)".to_string());
    }
    let src = String::from_utf8_lossy(bytes);
    let lines = model::Lines::new(&src);
    let mut findings = Vec::new();
    match kind {
        Kind::Text => chars::scan(&src, &lines, &mut findings),
        Kind::Html => {
            chars::scan(&src, &lines, &mut findings);
            markup::scan(&src, false, &lines, &mut findings);
        }
        Kind::Svg => {
            chars::scan(&src, &lines, &mut findings);
            markup::scan(&src, true, &lines, &mut findings);
        }
        Kind::Pdf => pdf::scan(&src, &lines, &mut findings),
    }
    findings.sort_by(|a, b| (a.line, a.col, a.rule).cmp(&(b.line, b.col, b.rule)));
    let truncated = findings.len() > MAX_FINDINGS;
    findings.truncate(MAX_FINDINGS);
    Ok(Report { kind, bytes: bytes.len(), findings, truncated })
}
