//! The reasons one text completeness line names (SPEC-ting-server rule 45).

/// What starts a completeness line that names reasons.
const MISSING: &str = "May be missing edges: ";

/// `Complete.`: no reasons; `May be missing edges: <reason>; <reason>`: each reason's words, in order; None for any
/// other line.
pub fn completeness_line_details(line: &str) -> Option<Vec<&str>> {
    if line == "Complete." {
        return Some(Vec::new());
    }
    line.strip_prefix(MISSING).map(|reasons| reasons.split("; ").collect())
}
