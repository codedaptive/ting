use super::Completeness;

pub fn completeness_line(c: &Completeness) -> String {
    if c.is_complete() {
        return "Complete.".to_string();
    }
    let mut reasons: Vec<_> = c.reasons.iter().collect();
    reasons.sort_by_key(|reason| reason.kind);
    let details: Vec<&str> = reasons.iter().map(|reason| reason.detail.as_str()).collect();
    format!("May be missing edges: {}", details.join("; "))
}
