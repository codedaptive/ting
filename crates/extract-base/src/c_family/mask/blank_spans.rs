//! `blank_spans`: the fork's `blankCppSpans`.

use ::source_model::js::blank_units;

/// `units` with each `[start, end)` span turned to spaces, line endings kept. The fork also blanks its memoized
/// mask the same way; `mask_cpp_code` recomputes the mask instead.
pub fn blank_spans(units: &[u16], spans: &[(usize, usize)]) -> Vec<u16> {
    let mut out = units.to_vec();
    for &(start, end) in spans {
        blank_units(&mut out, start, end, b"\r\n");
    }
    out
}
