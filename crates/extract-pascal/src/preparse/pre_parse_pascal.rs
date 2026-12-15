use super::branches::blank_duplicate_begins;
use super::conditionals::{conditional_groups, ConditionalGroup};
use super::scan_source::scan_source;
use super::units::{CR, DOLLAR, LBRACE, LBRACKET, LF, SPACE};
use super::wrap_alternative_statements::wrap_alternative_statements;
use extract_base::is_js_whitespace;
use std::collections::HashMap;

/// The source the Pascal grammar parses: `source` with what the grammar can't parse blanked, every offset and length
/// the same in UTF-16 units as the fork computes them (a blanked unit of a surrogate pair is a space of its own).
/// Returns the source unchanged when there is nothing to blank.
pub fn pre_parse_pascal(source: &str) -> String {
    let s: Vec<u16> = source.encode_utf16().collect();
    if !may_need_fixes(&s) {
        return source.to_string();
    }
    let directives = s.windows(2).any(|w| w == [LBRACE, DOLLAR]);
    let groups = if directives { conditional_groups(&s) } else { Vec::new() };
    let group_at: HashMap<usize, &ConditionalGroup> = groups.iter().map(|g| (g.bounds[0], g)).collect();
    let (mut ranges, mut words) = (Vec::new(), Vec::new());
    let label = scan_source(&s, &group_at, &mut ranges, &mut words);
    if !groups.is_empty() {
        blank_duplicate_begins(&s, &groups, &mut ranges);
        if !label.is_empty() {
            wrap_alternative_statements(&s, &groups, &label, &ranges, &mut words);
        }
    }
    String::from_utf16_lossy(&apply_edits(&s, &ranges, &words))
}

/// Whether `s` can hold anything to fix at all (the scan decides): a directive (`{$`), an attribute (`[`), a `for var`
/// loop, a property override, an anonymous record, a re-raise or a label (only a `goto` needs one). This is the
/// fork's `/\{\$|\[|\bfor\s+var\b|\bproperty\b|\brecord\b|\braise\b|\bgoto\b/i`: without the `u` flag, `\b` and the
/// case folding are ASCII only (a whole word is a maximal run of `[A-Za-z0-9_]`), and `\s` is JavaScript's whitespace.
pub(crate) fn may_need_fixes(s: &[u16]) -> bool {
    if s.contains(&LBRACKET) || s.windows(2).any(|w| w == [LBRACE, DOLLAR]) {
        return true;
    }
    let mut i = 0;
    let mut previous_for = None; // the end of the last word when it was `for`
    while i < s.len() {
        if !is_word(s[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < s.len() && is_word(s[i]) {
            i += 1;
        }
        let word = String::from_utf16_lossy(&s[start..i]).to_ascii_lowercase();
        if matches!(word.as_str(), "property" | "record" | "raise" | "goto") {
            return true;
        }
        if word == "var" && previous_for.is_some_and(|end| start > end && spaces(&s[end..start])) {
            return true;
        }
        previous_for = (word == "for").then_some(i);
    }
    false
}

/// JavaScript's `\w` without the `u` flag.
fn is_word(c: u16) -> bool {
    u8::try_from(c).is_ok_and(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Whether every unit of `gap` is one JavaScript's `\s` matches.
fn spaces(gap: &[u16]) -> bool {
    gap.iter().all(|&c| char::from_u32(u32::from(c)).is_some_and(is_js_whitespace))
}

/// `s` with every `[from, to)` range in `ranges` blanked to spaces, line feeds and carriage returns kept, and every
/// `[from, to, word]` in `words` written over by its word, padded with spaces. Edits apply in order of their start,
/// words before ranges at the same start; where one overlaps an earlier one, only its part past the earlier one's end
/// is blanked, and its word is written only when it starts there and fits.
pub(crate) fn apply_edits(s: &[u16], ranges: &[(usize, usize)], words: &[(usize, usize, &'static str)]) -> Vec<u16> {
    let mut edits = words.to_vec();
    edits.extend(ranges.iter().map(|&(from, to)| (from, to, "")));
    edits.sort_by_key(|&(start, _, _)| start);
    let mut out = Vec::with_capacity(s.len());
    let mut last = 0;
    for (start, to, word) in edits {
        let to = to.min(s.len());
        let from = start.max(last);
        if to <= from {
            continue;
        }
        let written: Vec<u16> =
            if from == start && word.len() <= to - from { word.encode_utf16().collect() } else { Vec::new() };
        out.extend_from_slice(&s[last..from]);
        out.extend_from_slice(&written);
        out.extend(s[from + written.len()..to].iter().map(|&c| if c == LF || c == CR { c } else { SPACE }));
        last = to;
    }
    out.extend_from_slice(&s[last..]);
    out
}
