//! Decide whether style declarations hide text from a reader.

fn num_prefix(v: &str) -> Option<(f64, &str)> {
    let end = v
        .char_indices()
        .find(|(i, c)| !(c.is_ascii_digit() || *c == '.' || (*i == 0 && (*c == '-' || *c == '+'))))
        .map(|(i, _)| i)
        .unwrap_or(v.len());
    if end == 0 {
        return None;
    }
    v[..end].parse::<f64>().ok().map(|n| (n, v[end..].trim()))
}

/// Length in CSS pixels, roughly. Relative units use a 16px base.
pub fn px(v: &str) -> Option<f64> {
    let (n, unit) = num_prefix(v)?;
    match unit {
        "" | "px" => Some(n),
        "pt" => Some(n * 1.333),
        "em" | "rem" => Some(n * 16.0),
        "%" => Some(n * 0.16),
        "vw" | "vh" => Some(n * 10.0),
        _ => None,
    }
}

fn is_white(v: &str) -> bool {
    let s: String = v.chars().filter(|c| !c.is_whitespace()).collect();
    matches!(s.as_str(), "white" | "#fff" | "#ffffff" | "#ffff" | "#ffffffff")
        || s.starts_with("rgb(255,255,255")
        || s.starts_with("rgba(255,255,255")
}

/// `decls` are (name, value) pairs from a style attribute or presentation attributes.
pub fn hiding_reasons(decls: &[(String, String)]) -> Vec<String> {
    let mut why = Vec::new();
    for (k, v) in decls {
        let k = k.trim().to_ascii_lowercase();
        let v = v.trim().to_ascii_lowercase().replace("!important", "");
        let v = v.trim();
        match k.as_str() {
            "display" if v == "none" => why.push("display:none".to_string()),
            "visibility" if v == "hidden" || v == "collapse" => why.push(format!("visibility:{v}")),
            "opacity" | "fill-opacity" => {
                if let Ok(n) = v.parse::<f64>() {
                    if n <= 0.05 {
                        why.push(format!("{k}:{v}"));
                    }
                }
            }
            "font-size" => {
                if let Some(p) = px(v) {
                    if p <= 2.0 {
                        why.push(format!("tiny font-size:{v}"));
                    }
                }
            }
            "color" | "fill" if is_white(v) => why.push(format!("white text ({k}:{v}); check the background")),
            "text-indent" | "left" | "top" | "right" | "margin-left" | "margin-top" | "x" | "y" => {
                if let Some(p) = px(v) {
                    if p <= -999.0 {
                        why.push(format!("off-screen position ({k}:{v})"));
                    }
                }
            }
            _ => {}
        }
    }
    why
}

/// Split a style attribute value into declarations.
pub fn parse_style(style: &str) -> Vec<(String, String)> {
    style
        .split(';')
        .filter_map(|d| d.split_once(':'))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}
