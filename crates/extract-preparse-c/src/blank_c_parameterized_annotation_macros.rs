//! `blank_c_parameterized_annotation_macros`: the fork's `blankCParameterizedAnnotationMacros`.

use ::source_files::cpp::RawStrings;
use ::source_files::js::blank_units;
use ::source_files::js::is_word;
use ::source_files::js::js_view;
use ::source_files::js::paren_group_end;

/// Annotations that take arguments, longest first as the fork's alternation tries them.
const ANNOTATIONS: &[&[u8]] = &[
    b"__counted_by_le", b"__counted_by_be", b"__pt_guarded_by", b"__assume_aligned", b"__bpf_md_ptr",
    b"__counted_by", b"__guarded_by", b"__must_hold", b"__acquires", b"__releases", b"__cleanup", b"__aligned",
    b"__section", b"__printf", b"__scanf", b"__free",
];

/// Blank a curated parameterized sparse or compiler annotation whole, name and arguments (`struct file *f
/// __free(fput) = NULL;`, `static void __printf(4, 0) log_it(…)`, `} owners[] __counted_by(count);`), one level of
/// nested parentheses allowed, newlines kept. When the annotation is the whole line (`__bpf_md_ptr(struct x *,
/// meta);` as a field), its `;` goes too. Raw strings are masked. C only.
pub(crate) fn blank_c_parameterized_annotation_macros(units: &[u16]) -> Vec<u16> {
    if !units.windows(2).any(|w| w == [u16::from(b'_'); 2]) {
        return units.to_vec();
    }
    let raw = RawStrings::mask(units);
    let source = js_view(&raw.masked);
    let mut out = raw.masked.clone();
    let mut at = 0;
    while at < source.len() {
        if !is_word(source[at]) || (at > 0 && is_word(source[at - 1])) {
            at += 1;
            continue;
        }
        let Some(m_end) = ANNOTATIONS.iter().find_map(|name| annotation_end(&source, at, name)) else {
            at += 1;
            continue;
        };
        let mut end = m_end;
        let line_start = source[..at].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        if source[line_start..at].iter().all(|&b| b == b' ' || b == b'\t') {
            let pad = source[end..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
            if source.get(end + pad) == Some(&b';') {
                end += pad + 1;
            }
        }
        blank_units(&mut out, at, end, b"\n\r");
        at = m_end;
    }
    raw.restore(out)
}

/// `name[ \t]*\((?:[^()]|\([^()]*\))*\)` at `at`.
fn annotation_end(source: &[u8], at: usize, name: &[u8]) -> Option<usize> {
    if !source[at..].starts_with(name) {
        return None;
    }
    let open = at + name.len() + source[at + name.len()..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    paren_group_end(source, open, 2)
}
