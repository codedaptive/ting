//! `blank_c_type_keyword_args`: the fork's `blankCTypeKeywordArgs`.

use super::blank_code_points;
use ::source_files::cpp::RawStrings;
use ::source_files::js::is_word;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// Heads whose type argument parses natively, or that are no call.
const EXCLUDED: &[&[u8]] = &[
    b"sizeof", b"alignof", b"_Alignof", b"typeof", b"__typeof__", b"__typeof", b"offsetof", b"_Generic", b"va_arg",
    b"if", b"while", b"for", b"switch", b"case",
];

/// How far past the `(` an argument list is scanned.
const SCAN_CAP: usize = 600;

/// Blank the `struct`/`union`/`enum` keyword of a bare type argument of a macro call (`kzalloc_obj(struct
/// bpf_mount_opts)`, `DEFINE_PER_CPU(struct task_struct *, ksoftirqd)`, whose stars blank too): a bare type is no C
/// expression. Not after a type (a wrapped prototype `int wf(struct a, struct b);`, `return` aside), not for the
/// excluded heads, and only an argument that is exactly `struct T` or `struct T *`. Raw strings are masked.
///
/// The fork edits an array of the source's code points at UTF-16 offsets (`[...source]`), so after a character
/// outside the BMP the blank lands one character later per such character; this keeps that, so the kernel reads the
/// fork's text. C only.
pub(crate) fn blank_c_type_keyword_args(units: &[u16]) -> Vec<u16> {
    let raw = RawStrings::mask(units);
    let source = js_view(&raw.masked);
    if !has_type_keyword(&source) {
        return units.to_vec();
    }
    let mut blanks: Vec<usize> = Vec::new();
    let mut at = 0;
    while at < source.len() {
        let starts = (source[at].is_ascii_alphabetic() || source[at] == b'_') && (at == 0 || !is_word(source[at - 1]));
        if !starts {
            at += 1;
            continue;
        }
        let head_end = word_end(&source, at);
        let open = head_end + source[head_end..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
        if source.get(open) != Some(&b'(') {
            at = head_end;
            continue;
        }
        let next = open + 1;
        if !EXCLUDED.contains(&&source[at..head_end]) && !after_type(&source, at) {
            scan_arguments(&source, open, &mut blanks);
        }
        at = next;
    }
    if blanks.is_empty() {
        return units.to_vec();
    }
    raw.restore(blank_code_points(&raw.masked, &blanks))
}

/// `\b(?:struct|union|enum)[ \t\r\n]`.
fn has_type_keyword(source: &[u8]) -> bool {
    [&b"struct"[..], b"union", b"enum"].iter().any(|kw| {
        source.windows(kw.len() + 1).enumerate().any(|(i, w)| {
            w.starts_with(kw) && matches!(w[kw.len()], b' ' | b'\t' | b'\r' | b'\n') && (i == 0 || !is_word(source[i - 1]))
        })
    })
}

/// An identifier or `*` right before the head (a declaration), unless that word is `return`.
fn after_type(source: &[u8], head: usize) -> bool {
    let Some(j) = (0..head).rev().find(|&j| source[j] != b' ' && source[j] != b'\t') else { return false };
    if !(is_word(source[j]) || source[j] == b'*') {
        return false;
    }
    let w = (0..=j).rev().take_while(|&k| is_word(source[k])).count();
    &source[j + 1 - w..=j] != b"return"
}

/// The scan over one argument list from its `(`: the offsets to blank.
fn scan_arguments(source: &[u8], open: usize, blanks: &mut Vec<usize>) {
    let (mut depth, mut at_arg_start) = (1, true);
    let mut k = open + 1;
    while k < source.len() && k - open <= SCAN_CAP {
        let ch = source[k];
        if ch == b'"' || ch == b'\'' {
            k += 1;
            while k < source.len() && source[k] != ch {
                k += if source[k] == b'\\' { 2 } else { 1 };
            }
            at_arg_start = false;
        } else if matches!(ch, b' ' | b'\t' | b'\n' | b'\r') {
        } else if ch == b'(' {
            depth += 1;
            at_arg_start = false;
        } else if ch == b')' {
            depth -= 1;
            if depth == 0 {
                return;
            }
            at_arg_start = false;
        } else if matches!(ch, b';' | b'{' | b'}') {
            return;
        } else if ch == b',' {
            if depth == 1 {
                at_arg_start = true;
            }
        } else {
            if depth == 1 && at_arg_start {
                if let Some((kw_len, stars, len)) = opener(&source[k..source.len().min(k + 160)]) {
                    blanks.extend(k..k + kw_len);
                    blanks.extend(stars.map(|s| k + s));
                    k += len - 1;
                }
            }
            at_arg_start = false;
        }
        k += 1;
    }
}

/// `^(struct|union|enum)([ \t\r\n]+)([A-Za-z_]\w*)([ \t\r\n]*\*+)?(?=[ \t\r\n]*[,)])` on `text`: the keyword's
/// length, the stars' offsets (relative), and the match's length.
fn opener(text: &[u8]) -> Option<(usize, std::ops::Range<usize>, usize)> {
    let space = |b: u8| matches!(b, b' ' | b'\t' | b'\r' | b'\n');
    let kw = [&b"struct"[..], b"union", b"enum"].into_iter().find(|kw| text.starts_with(kw))?.len();
    let name = kw + text[kw..].iter().take_while(|&&b| space(b)).count();
    if name == kw || !text.get(name).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_') {
        return None;
    }
    let name_end = word_end(text, name);
    let pad = name_end + text[name_end..].iter().take_while(|&&b| space(b)).count();
    let stars_end = pad + text[pad..].iter().take_while(|&&b| b == b'*').count();
    let closes = |i: usize| matches!(text.get(i + text[i..].iter().take_while(|&&b| space(b)).count()), Some(b',' | b')'));
    if stars_end > pad && closes(stars_end) {
        return Some((kw, pad..stars_end, stars_end));
    }
    closes(name_end).then_some((kw, 0..0, name_end))
}
