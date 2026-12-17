//! Both Python dispatch shapes: getattr(...)(...) and an assigned callable invoked later.
use crate::{
    boundary_snippet, match_balanced_paren, record_boundary, single_string_literal, BoundaryMatch,
    MAX_MATCHES_PER_BODY,
};
use regex::Regex;
pub(super) fn scan_python_getattr(
    stripped: &str,
    original: &str,
    file_start_line: u32,
    out: &mut Vec<BoundaryMatch>,
) -> Result<(), regex::Error> {
    let getattr = Regex::new(r"(?-u:\b)getattr\s*\(")?;
    let assigned = Regex::new(r"([A-Za-z0-9_]+)\s*=\s*$")?;
    let immediate = Regex::new(r"^\s*\(")?;
    for m in getattr.find_iter(stripped) {
        if out.len() >= MAX_MATCHES_PER_BODY {
            break;
        }
        let open = m.end() - 1;
        let Some(close) = match_balanced_paren(stripped, open) else {
            continue;
        };
        let after = ::shared_text::utf16_prefix(&stripped[close + 1..], 7);
        let (form, label) = if immediate.is_match(after) {
            ("getattr-call", "getattr dispatch")
        } else {
            let line_start = stripped[..m.start()].rfind('\n').map_or(0, |at| at + 1);
            let Some(c) = assigned.captures(&stripped[line_start..m.start()]) else {
                continue;
            };
            let called = Regex::new(&format!(r"(?-u:\b){}\s*\(", regex::escape(&c[1])))?;
            if !called.is_match(&stripped[close + 1..]) {
                continue;
            }
            ("getattr-assign", "getattr dispatch (assigned, called later)")
        };
        let key = single_string_literal(&original[open + 1..close])?;
        record_boundary(
            out,
            BoundaryMatch {
                form: form.into(),
                label: label.into(),
                snippet: boundary_snippet(original, m.start()),
                line: file_start_line
                    .saturating_add(original[..m.start()].bytes().filter(|&b| b == b'\n').count() as u32),
                key,
                key_is_type: None,
                more_sites: None,
            },
        );
    }
    Ok(())
}
