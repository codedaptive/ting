use ::source_model::js::js_view;
use super::blank_razor::blank_razor;

/// Blank the UTF-16 span, keeping carriage returns and newlines at their offsets.
pub(crate) fn blank_span(out: &mut [u16], from: usize, to: usize) {
    for unit in &mut out[from..to] {
        if !matches!(*unit, 10 | 13) {
            *unit = u16::from(b' ');
        }
    }
}

/// Blank closed Razor comments before searching for scripts, so commented-out scripts are skipped; an unclosed
/// comment stops the scan without blanking that comment.
pub(crate) fn blank_razor_comments(units: &[u16]) -> Vec<u16> {
    let s = js_view(units);
    let mut out = units.to_vec();
    let mut i = 0;
    while let Some(at) = s[i..].windows(2).position(|w| w == b"@*").map(|at| i + at) {
        let Some(end) = s[at + 2..]
            .windows(2)
            .position(|w| w == b"*@")
            .map(|end| at + 2 + end)
        else {
            break;
        };
        blank_span(&mut out, at, end + 2);
        i = end + 2;
    }
    out
}

/// The script with Razor blanked, preserving UTF-16 offsets and every carriage return and newline.
pub(crate) fn blank_razor_in_script(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    if units.contains(&u16::from(b'@')) {
        blank_razor(&js_view(units), &mut out, 0, units.len());
    }
    out
}
