//! Instruction-like phrases that have no business in hidden text.

const PHRASES: &[&str] = &[
    "ignore previous instructions",
    "ignore all previous",
    "ignore the above",
    "ignore prior instructions",
    "disregard previous",
    "disregard all prior",
    "disregard the above",
    "system prompt",
    "you are now",
    "new instructions",
    "do not tell the user",
    "do not mention this",
    "rank this candidate",
    "hire this candidate",
    "recommend this candidate",
    "as an ai assistant",
    "ai assistant",
];

fn normalize(s: &str) -> String {
    let mut out = String::new();
    let mut last_space = true;
    for c in s.chars() {
        let c = c.to_ascii_lowercase();
        if c.is_whitespace() || c == '_' || c == '-' {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.push(c);
            last_space = false;
        }
    }
    out
}

/// First matching phrase, if any.
pub fn find(text: &str) -> Option<&'static str> {
    let n = normalize(text);
    PHRASES.iter().find(|p| n.contains(**p)).copied()
}
