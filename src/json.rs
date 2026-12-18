
//! Minimal JSON field extraction (stdlib only, flat objects).
pub fn get_str(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = body.find(&pat)? + pat.len();
    let rest = body[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}
pub fn get_num(body: &str, key: &str, default: f64) -> f64 {
    let pat = format!("\"{}\"", key);
    if let Some(i) = body.find(&pat) {
        let rest = body[i + pat.len()..].trim_start().trim_start_matches(':').trim_start();
        let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-' || *c == 'e' || *c == 'E' || *c == '+').collect();
        if let Ok(v) = num.parse::<f64>() { return v; }
    }
    default
}
pub fn objects(body: &str) -> Vec<String> {
    let mut out = Vec::new(); let mut depth = 0; let mut start = None;
    for (i, c) in body.char_indices() {
        match c { '{' => { if depth == 0 { start = Some(i); } depth += 1; }
                  '}' => { depth -= 1; if depth == 0 { if let Some(s) = start { out.push(body[s..=i].to_string()); } } }
                  _ => {} }
    }
    out
}
