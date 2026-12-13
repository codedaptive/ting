//! `blank_c_cplusplus_guard_bodies`: the fork's `blankCCplusplusGuardBodies`.

use ::source_files::js::js_view;
use ::source_files::js::line_ranges;

/// Guards are tiny; a longer region is something else.
const MAX_BODY_LINES: usize = 40;

/// Blank the body of an `#ifdef __cplusplus … #endif` region in a C source (`extern "C" {`): it is not C, and a C
/// compiler never sees it. Only a region whose body holds no other directive and closes within 40 lines; the
/// directive lines stay, and every blanked unit becomes a space with `\r` kept.
pub(crate) fn blank_c_cplusplus_guard_bodies(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    let view = js_view(units);
    if !view.windows(11).any(|w| w == b"__cplusplus") {
        return out;
    }
    let ranges = line_ranges(&view);
    let line = |k: usize| {
        let (s, e) = ranges[k];
        view[s..e].strip_suffix(b"\r").unwrap_or(&view[s..e])
    };
    let mut i = 0;
    while i < ranges.len() {
        if !guard_open(line(i)) {
            i += 1;
            continue;
        }
        let mut end = None;
        let mut j = i + 1;
        while j < ranges.len() && j - i - 1 <= MAX_BODY_LINES {
            match directive_name(line(j)) {
                Some(name) if name.starts_with(b"endif") && !name.get(5).is_some_and(|&b| b.is_ascii_alphanumeric() || b == b'_') => {
                    end = Some(j);
                    break;
                }
                Some(_) => break,
                None => {}
            }
            j += 1;
        }
        let Some(end) = end else {
            i += 1;
            continue;
        };
        for k in i + 1..end {
            let (s, e) = ranges[k];
            out[s..e].iter_mut().filter(|u| **u != u16::from(b'\r')).for_each(|u| *u = u16::from(b' '));
        }
        i = end + 1;
    }
    out
}

/// The text after `#` (and its blanks) when `line` is a directive.
fn directive_name(line: &[u8]) -> Option<&[u8]> {
    let lead = line.iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    if line.get(lead) != Some(&b'#') {
        return None;
    }
    let rest = &line[lead + 1..];
    Some(&rest[rest.iter().take_while(|&&b| b == b' ' || b == b'\t').count()..])
}

/// `^[ \t]*#[ \t]*(?:ifdef[ \t]+__cplusplus\b|if[ \t]+defined[ \t]*\(?[ \t]*__cplusplus[ \t]*\)?)`.
fn guard_open(line: &[u8]) -> bool {
    let Some(d) = directive_name(line) else { return false };
    let blanks = |t: &[u8]| t.iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    if let Some(r) = d.strip_prefix(b"ifdef") {
        let n = blanks(r);
        if n > 0 {
            let r = &r[n..];
            return r.starts_with(b"__cplusplus") && !r.get(11).is_some_and(|&b| b.is_ascii_alphanumeric() || b == b'_');
        }
    }
    let Some(r) = d.strip_prefix(b"if") else { return false };
    let n = blanks(r);
    let Some(r) = r[n..].strip_prefix(b"defined").filter(|_| n > 0) else { return false };
    let mut r = &r[blanks(r)..];
    if r.first() == Some(&b'(') {
        r = &r[1..];
    }
    r[blanks(r)..].starts_with(b"__cplusplus")
}
