//! HC-001 to HC-003: characters that a reader cannot see.

use crate::model::{Finding, Lines, Severity, visible};
use crate::phrases;

fn is_invisible(c: char) -> bool {
    matches!(c as u32,
        0x200B..=0x200F | 0x2060..=0x2064 | 0xFEFF | 0x00AD | 0x180E | 0x034F | 0x115F | 0x1160 | 0x3164)
}

fn is_bidi(c: char) -> bool {
    matches!(c as u32, 0x202A..=0x202E | 0x2066..=0x2069)
}

fn is_tag(c: char) -> bool {
    matches!(c as u32, 0xE0000..=0xE007F)
}

pub fn scan(src: &str, lines: &Lines, out: &mut Vec<Finding>) {
    let chars: Vec<(usize, char)> = src.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (byte, c) = chars[i];
        if is_tag(c) {
            let mut j = i;
            let mut decoded = String::new();
            while j < chars.len() && is_tag(chars[j].1) {
                let cp = chars[j].1 as u32 - 0xE0000;
                decoded.push(if (0x20..0x7F).contains(&cp) { cp as u8 as char } else { '?' });
                j += 1;
            }
            let (line, col) = lines.locate(src, byte);
            let hit = phrases::find(&decoded);
            out.push(Finding {
                rule: "HC-002",
                severity: Severity::High,
                line,
                col,
                message: format!("{} tag characters spell a hidden message", j - i),
                snippet: visible(&decoded, 80),
            });
            if let Some(p) = hit {
                out.push(Finding {
                    rule: "HC-008",
                    severity: Severity::High,
                    line,
                    col,
                    message: format!("hidden message contains the phrase \"{p}\""),
                    snippet: visible(&decoded, 80),
                });
            }
            i = j;
        } else if is_invisible(c) {
            let mut j = i;
            while j < chars.len() && is_invisible(chars[j].1) {
                j += 1;
            }
            let run = j - i;
            // A byte order mark at the very start is normal.
            let bom_only = run == 1 && c == '\u{FEFF}' && byte == 0;
            let ascii_next = |k: Option<&(usize, char)>| k.map(|x| x.1.is_ascii_alphanumeric()).unwrap_or(false);
            let before = if i > 0 { chars.get(i - 1) } else { None };
            let in_ascii_word = ascii_next(before) || ascii_next(chars.get(j));
            if !bom_only && (in_ascii_word || run >= 4) {
                let (line, col) = lines.locate(src, byte);
                out.push(Finding {
                    rule: "HC-001",
                    severity: if run >= 4 { Severity::High } else { Severity::Medium },
                    line,
                    col,
                    message: format!("{run} invisible character(s) next to ordinary text"),
                    snippet: visible(&src[byte..chars.get(j).map(|x| x.0).unwrap_or(src.len())], 40),
                });
            }
            i = j;
        } else if is_bidi(c) {
            let (line, col) = lines.locate(src, byte);
            let override_ = matches!(c as u32, 0x202D | 0x202E | 0x2066..=0x2069);
            out.push(Finding {
                rule: "HC-003",
                severity: if override_ { Severity::High } else { Severity::Medium },
                line,
                col,
                message: "bidirectional control character can reorder what a reader sees".to_string(),
                snippet: visible(&c.to_string(), 20),
            });
            i += 1;
        } else {
            i += 1;
        }
    }
}
