//! Shared types and output helpers.

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
}

impl Severity {
    pub fn name(self) -> &'static str {
        match self {
            Severity::Info => "info",
            Severity::Low => "low",
            Severity::Medium => "medium",
            Severity::High => "high",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Text,
    Html,
    Svg,
    Pdf,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Html => "html",
            Kind::Svg => "svg",
            Kind::Pdf => "pdf",
        }
    }
    pub fn from_code(c: u32) -> Option<Kind> {
        match c {
            0 => Some(Kind::Text),
            1 => Some(Kind::Html),
            2 => Some(Kind::Svg),
            3 => Some(Kind::Pdf),
            _ => None,
        }
    }
    /// Guess from a file name, then from the first bytes.
    pub fn detect(name: &str, head: &[u8]) -> Kind {
        let n = name.to_ascii_lowercase();
        if head.starts_with(b"%PDF-") || n.ends_with(".pdf") {
            Kind::Pdf
        } else if n.ends_with(".svg") {
            Kind::Svg
        } else if n.ends_with(".html") || n.ends_with(".htm") || n.ends_with(".xhtml") {
            Kind::Html
        } else {
            Kind::Text
        }
    }
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub rule: &'static str,
    pub severity: Severity,
    pub line: usize,
    pub col: usize,
    pub message: String,
    pub snippet: String,
}

pub const MAX_FINDINGS: usize = 200;
pub const MAX_INPUT: usize = 5_000_000;

/// Rule list. The README must have a row for each id (a test checks it).
pub const RULES: &[(&str, &str)] = &[
    ("HC-001", "Invisible characters in ordinary text"),
    ("HC-002", "Unicode tag characters carrying a hidden message"),
    ("HC-003", "Bidirectional control characters"),
    ("HC-004", "Text hidden with CSS or SVG attributes"),
    ("HC-005", "Instruction-like text in an HTML comment"),
    ("HC-006", "Instruction-like text in SVG title, desc or metadata"),
    ("HC-007", "PDF text that is invisible, white or tiny"),
    ("HC-008", "Instruction-like phrase inside hidden text"),
    ("HC-009", "PDF streams that were not inspected"),
];

/// Printable form of untrusted text: ASCII stays, everything else becomes <U+XXXX>.
pub fn visible(s: &str, max: usize) -> String {
    let mut out = String::new();
    let mut n = 0;
    for c in s.chars() {
        if n >= max {
            out.push_str("...");
            break;
        }
        if (' '..='~').contains(&c) {
            out.push(c);
        } else if c == '\n' || c == '\r' || c == '\t' {
            out.push(' ');
        } else {
            out.push_str(&format!("<U+{:04X}>", c as u32));
        }
        n += 1;
    }
    out
}

/// JSON string escape. Anything outside printable ASCII is written as \uXXXX.
pub fn json_str(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            ' '..='~' => o.push(c),
            _ => {
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf) {
                    o.push_str(&format!("\\u{:04x}", u));
                }
            }
        }
    }
    o.push('"');
    o
}

/// Line starts for turning a byte offset into line and column.
pub struct Lines {
    starts: Vec<usize>,
}

impl Lines {
    pub fn new(src: &str) -> Lines {
        let mut starts = vec![0];
        for (i, b) in src.bytes().enumerate() {
            if b == b'\n' {
                starts.push(i + 1);
            }
        }
        Lines { starts }
    }
    pub fn locate(&self, src: &str, byte: usize) -> (usize, usize) {
        let line = match self.starts.binary_search(&byte) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let start = self.starts[line];
        let end = byte.min(src.len());
        let col = src.get(start..end).map(|s| s.chars().count()).unwrap_or(0);
        (line + 1, col + 1)
    }
}
