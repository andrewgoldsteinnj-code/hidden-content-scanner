//! HC-007, HC-008, HC-009 for PDF. Reads only content streams that are not compressed.

use crate::model::{Finding, Lines, Severity, visible};
use crate::phrases;

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Str(String),
    Op(String),
    Num(f64),
    Other,
}

fn tokenize(src: &str) -> Vec<(usize, Tok)> {
    let b = src.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c == b'%' {
            while i < b.len() && b[i] != b'\n' && b[i] != b'\r' {
                i += 1;
            }
        } else if c == b'(' {
            let start = i;
            let mut depth = 1;
            let mut s = Vec::new();
            i += 1;
            while i < b.len() && depth > 0 {
                match b[i] {
                    b'\\' if i + 1 < b.len() => {
                        s.push(b[i + 1]);
                        i += 1;
                    }
                    b'(' => {
                        depth += 1;
                        s.push(b'(');
                    }
                    b')' => {
                        depth -= 1;
                        if depth > 0 {
                            s.push(b')');
                        }
                    }
                    x => s.push(x),
                }
                i += 1;
            }
            out.push((start, Tok::Str(String::from_utf8_lossy(&s).into_owned())));
        } else if c == b'<' && b.get(i + 1) != Some(&b'<') {
            let start = i;
            i += 1;
            let hs = i;
            while i < b.len() && b[i] != b'>' {
                i += 1;
            }
            let hex: String = src[hs..i.min(b.len())].chars().filter(|c| c.is_ascii_hexdigit()).collect();
            let bytes: Vec<u8> = hex.as_bytes().chunks(2).filter(|p| p.len() == 2).filter_map(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok()).collect();
            out.push((start, Tok::Str(String::from_utf8_lossy(&bytes).into_owned())));
            i += 1;
        } else if matches!(c, b'[' | b']' | b'{' | b'}') || (c == b'<' || c == b'>') {
            i += 1;
        } else {
            let start = i;
            while i < b.len() && !b[i].is_ascii_whitespace() && !matches!(b[i], b'(' | b'[' | b']' | b'<' | b'>' | b'%' | b'/') {
                i += 1;
            }
            if i == start {
                // a name like /F1: take the slash and the name
                i += 1;
                while i < b.len() && !b[i].is_ascii_whitespace() && !matches!(b[i], b'(' | b'[' | b']' | b'<' | b'>' | b'%' | b'/') {
                    i += 1;
                }
                out.push((start, Tok::Other));
                continue;
            }
            let word = &src[start..i];
            if let Ok(n) = word.parse::<f64>() {
                out.push((start, Tok::Num(n)));
            } else {
                out.push((start, Tok::Op(word.to_string())));
            }
        }
    }
    out
}

fn printable(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect()
}

pub fn scan(src: &str, lines: &Lines, out: &mut Vec<Finding>) {
    // HC-009: count streams that carry a filter.
    let mut filtered = 0;
    let mut rest = src;
    while let Some(p) = rest.find("stream") {
        let before = &rest[..p];
        if !before.ends_with("end") {
            let dict_start = before.rfind("obj").unwrap_or(0);
            if before[dict_start..].contains("/Filter") {
                filtered += 1;
            }
        }
        rest = &rest[p + 6..];
    }
    if filtered > 0 {
        out.push(Finding {
            rule: "HC-009",
            severity: Severity::Info,
            line: 1,
            col: 1,
            message: format!("{filtered} stream(s) use a filter (such as compression) and were not inspected. Hidden text inside them is not reported."),
            snippet: String::new(),
        });
    }

    let toks = tokenize(src);
    let mut render_mode = 0.0;
    let mut white = false;
    let mut font_size = 12.0;
    let mut operands: Vec<&Tok> = Vec::new();
    let mut pending: Vec<&str> = Vec::new();
    for (pos, t) in &toks {
        match t {
            Tok::Str(s) => pending.push(s.as_str()),
            Tok::Num(_) | Tok::Other => operands.push(t),
            Tok::Op(op) => {
                let nums: Vec<f64> = operands
                    .iter()
                    .filter_map(|t| if let Tok::Num(n) = t { Some(*n) } else { None })
                    .collect();
                match op.as_str() {
                    "Tr" => render_mode = nums.last().copied().unwrap_or(0.0),
                    "g" => white = nums.last().map(|n| *n >= 0.95).unwrap_or(false),
                    "rg" => white = nums.len() == 3 && nums.iter().all(|n| *n >= 0.95),
                    "k" => white = nums.len() == 4 && nums.iter().all(|n| *n <= 0.05),
                    "Tf" => font_size = nums.last().copied().unwrap_or(font_size),
                    "Tj" | "TJ" | "'" | "\"" => {
                        let text: String = pending.iter().map(|s| printable(s)).collect::<Vec<_>>().join("");
                        let mut why = Vec::new();
                        if render_mode == 3.0 {
                            why.push("render mode 3 (invisible; scanned documents also use this for their text layer)");
                        }
                        if white {
                            why.push("white fill color (check the background)");
                        }
                        if font_size.abs() <= 2.0 {
                            why.push("font size 2 or smaller");
                        }
                        if !why.is_empty() && !text.trim().is_empty() {
                            let (line, col) = lines.locate(src, *pos);
                            out.push(Finding {
                                rule: "HC-007",
                                severity: Severity::Medium,
                                line,
                                col,
                                message: format!("text shown with: {}", why.join("; ")),
                                snippet: visible(text.trim(), 80),
                            });
                            if let Some(p) = phrases::find(&text) {
                                out.push(Finding {
                                    rule: "HC-008",
                                    severity: Severity::High,
                                    line,
                                    col,
                                    message: format!("hidden text contains the phrase \"{p}\""),
                                    snippet: visible(text.trim(), 80),
                                });
                            }
                        }
                    }
                    _ => {}
                }
                operands.clear();
                pending.clear();
            }
        }
    }
}
