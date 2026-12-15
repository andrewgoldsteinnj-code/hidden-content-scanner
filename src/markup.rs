//! HC-004, HC-005, HC-006, HC-008 for HTML and SVG. A small tokenizer, not a full parser.

use crate::css;
use crate::model::{Finding, Lines, Severity, visible};
use crate::phrases;

struct Tag {
    name: String,
    attrs: Vec<(String, String)>,
    close: bool,
    self_closing: bool,
    end: usize,
}

const VOID: &[&str] = &[
    "br", "img", "hr", "input", "meta", "link", "area", "base", "col", "embed", "source", "track", "wbr",
];
const PRESENTATION: &[&str] = &[
    "display", "visibility", "opacity", "fill-opacity", "font-size", "fill", "color", "x", "y",
];

fn parse_tag(src: &str, start: usize) -> Option<Tag> {
    let b = src.as_bytes();
    let mut i = start + 1;
    let close = b.get(i) == Some(&b'/');
    if close {
        i += 1;
    }
    let ns = i;
    while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'>' && b[i] != b'/' {
        i += 1;
    }
    let name = src[ns..i].to_ascii_lowercase();
    if name.is_empty() || !name.as_bytes()[0].is_ascii_alphabetic() {
        return None;
    }
    let mut attrs = Vec::new();
    let mut self_closing = false;
    loop {
        while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b'/') {
            if b[i] == b'/' {
                self_closing = true;
            }
            i += 1;
        }
        if i >= b.len() {
            return None;
        }
        if b[i] == b'>' {
            i += 1;
            break;
        }
        self_closing = false;
        let an = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && !matches!(b[i], b'=' | b'>' | b'/') {
            i += 1;
        }
        let aname = src[an..i].to_ascii_lowercase();
        let mut j = i;
        while j < b.len() && b[j].is_ascii_whitespace() {
            j += 1;
        }
        let mut value = String::new();
        if j < b.len() && b[j] == b'=' {
            j += 1;
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < b.len() && (b[j] == b'"' || b[j] == b'\'') {
                let q = b[j];
                let vs = j + 1;
                let mut k = vs;
                while k < b.len() && b[k] != q {
                    k += 1;
                }
                value = src[vs..k.min(b.len())].to_string();
                j = (k + 1).min(b.len());
            } else {
                let vs = j;
                while j < b.len() && !b[j].is_ascii_whitespace() && b[j] != b'>' {
                    j += 1;
                }
                value = src[vs..j].to_string();
            }
            i = j;
        }
        if !aname.is_empty() {
            attrs.push((aname, value));
        }
    }
    Some(Tag { name, attrs, close, self_closing, end: i })
}

struct Hidden {
    byte: usize,
    why: Vec<String>,
    text: String,
}

fn emit_hidden(h: Hidden, src: &str, lines: &Lines, out: &mut Vec<Finding>) {
    let text = h.text.trim();
    if text.is_empty() {
        return;
    }
    let (line, col) = lines.locate(src, h.byte);
    out.push(Finding {
        rule: "HC-004",
        severity: Severity::Medium,
        line,
        col,
        message: format!("hidden text ({})", h.why.join(", ")),
        snippet: visible(text, 80),
    });
    if let Some(p) = phrases::find(text) {
        out.push(Finding {
            rule: "HC-008",
            severity: Severity::High,
            line,
            col,
            message: format!("hidden text contains the phrase \"{p}\""),
            snippet: visible(text, 80),
        });
    }
}

pub fn scan(src: &str, svg: bool, lines: &Lines, out: &mut Vec<Finding>) {
    let b = src.as_bytes();
    let mut i = 0;
    let mut stack: Vec<(String, Option<Hidden>)> = Vec::new();
    let mut meta_text: Option<(String, usize, String)> = None; // (tag, byte, text) for svg title/desc/metadata
    while i < b.len() {
        if b[i] != b'<' {
            let next = src[i..].find('<').map(|p| i + p).unwrap_or(b.len());
            let text = &src[i..next];
            if let Some((_, h)) = stack.iter_mut().rev().find(|(_, h)| h.is_some()) {
                if let Some(h) = h {
                    h.text.push_str(text);
                    h.text.push(' ');
                }
            }
            if let Some((_, _, t)) = meta_text.as_mut() {
                t.push_str(text);
                t.push(' ');
            }
            i = next;
            continue;
        }
        if src[i..].starts_with("<!--") {
            let end = src[i + 4..].find("-->").map(|p| i + 4 + p).unwrap_or(b.len());
            let body = &src[(i + 4).min(b.len())..end];
            if let Some(p) = phrases::find(body) {
                let (line, col) = lines.locate(src, i);
                out.push(Finding {
                    rule: "HC-005",
                    severity: Severity::High,
                    line,
                    col,
                    message: format!("comment contains the phrase \"{p}\""),
                    snippet: visible(body.trim(), 80),
                });
            }
            i = (end + 3).min(b.len());
            continue;
        }
        let Some(tag) = parse_tag(src, i) else {
            i += 1;
            continue;
        };
        if tag.close {
            if let Some(pos) = stack.iter().rposition(|(n, _)| *n == tag.name) {
                while stack.len() > pos {
                    if let Some((_, Some(h))) = stack.pop() {
                        emit_hidden(h, src, lines, out);
                    }
                }
            }
            if let Some((n, byte, text)) = meta_text.take() {
                if n == tag.name {
                    if let Some(p) = phrases::find(&text) {
                        let (line, col) = lines.locate(src, byte);
                        out.push(Finding {
                            rule: "HC-006",
                            severity: Severity::High,
                            line,
                            col,
                            message: format!("<{n}> contains the phrase \"{p}\""),
                            snippet: visible(text.trim(), 80),
                        });
                    }
                } else {
                    meta_text = Some((n, byte, text));
                }
            }
            i = tag.end;
            continue;
        }
        // Skip script and style bodies.
        if tag.name == "script" || tag.name == "style" {
            let closer = format!("</{}", tag.name);
            let lower = src[tag.end..].to_ascii_lowercase();
            i = lower.find(&closer).map(|p| tag.end + p).unwrap_or(b.len());
            continue;
        }
        let mut decls: Vec<(String, String)> = Vec::new();
        let mut hidden_attr = false;
        for (k, v) in &tag.attrs {
            if k == "style" {
                decls.extend(css::parse_style(v));
            } else if k == "hidden" {
                hidden_attr = true;
            } else if PRESENTATION.contains(&k.as_str()) && (svg || k != "x" && k != "y") {
                decls.push((k.clone(), v.clone()));
            }
        }
        // x and y only matter on SVG text.
        if !(svg && (tag.name == "text" || tag.name == "tspan")) {
            decls.retain(|(k, _)| !(k == "x" || k == "y"));
        }
        let mut why = css::hiding_reasons(&decls);
        if hidden_attr {
            why.push("hidden attribute".to_string());
        }
        let void = VOID.contains(&tag.name.as_str()) || tag.self_closing;
        if !void {
            let h = if why.is_empty() { None } else { Some(Hidden { byte: i, why, text: String::new() }) };
            stack.push((tag.name.clone(), h));
            if svg && matches!(tag.name.as_str(), "title" | "desc" | "metadata") && meta_text.is_none() {
                meta_text = Some((tag.name.clone(), i, String::new()));
            }
        }
        i = tag.end;
    }
    while let Some((_, h)) = stack.pop() {
        if let Some(h) = h {
            emit_hidden(h, src, lines, out);
        }
    }
}
