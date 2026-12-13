use super::comments::{comment_or_string_end, skip_trivia};
use super::headers::semicolon_end;
use super::units::{is_space, unit_at, COLON, EQ, LBRACKET, LPAREN, QUOTE, RBRACKET, RPAREN};
use super::words::{class_before, is_ident_start, lower_slice, word_end};

/// An anonymous record longer than this, `record` to `end`, is left alone.
const MAX_RECORD_LENGTH: usize = 20000;

/// The index after the `end` closing a record whose fields start at `i`, or `None` when they hold what a record's
/// fields can't, or no `end` starts within `MAX_RECORD_LENGTH` units. A word like `procedure` or `object` is part of a
/// field's type after `:`, `of` or `to` (`OnIdle: procedure of object`, `Get: reference to function: Integer`, `Args:
/// array of const`), and words in brackets are a routine type's parameters.
pub(crate) fn record_end(s: &[u16], mut i: usize) -> Option<usize> {
    let limit = s.len().min(i + MAX_RECORD_LENGTH);
    let mut depth = 1u32;
    let mut brackets = 0i32;
    let mut prev = String::new(); // the token before: a word lowercased, or its character
    while i < limit {
        if let Some(k) = comment_or_string_end(s, i) {
            if s[i] == QUOTE {
                prev = "'".to_string();
            }
            i = k;
            continue;
        }
        let c = s[i];
        if is_ident_start(c) {
            let e = word_end(s, i + 1);
            let word = lower_slice(s, i, e);
            if brackets == 0 {
                match word.as_str() {
                    "end" => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(e);
                        }
                    }
                    "record" => depth += 1,
                    w if not_in_record_fields(w) && !matches!(prev.as_str(), ":" | "of" | "to") => return None,
                    _ => {}
                }
            }
            prev = word;
            i = e;
            continue;
        }
        match c {
            LPAREN | LBRACKET => brackets += 1,
            RPAREN | RBRACKET => brackets -= 1,
            EQ if brackets == 0 => return None,
            _ => {}
        }
        if !is_space(c) {
            prev = String::from_utf16_lossy(&[c]);
        }
        i += 1;
    }
    None
}

/// Whether the lowercased `word` is one an anonymous record's fields can't hold, so a `record` before it is something
/// else.
pub(crate) fn not_in_record_fields(word: &str) -> bool {
    matches!(
        word,
        "begin"
            | "class"
            | "object"
            | "interface"
            | "implementation"
            | "procedure"
            | "function"
            | "constructor"
            | "destructor"
            | "property"
            | "type"
            | "var"
            | "const"
            | "private"
            | "protected"
            | "public"
            | "published"
            | "strict"
    )
}

/// A property override longer than this, up to its `;`, is not one.
const MAX_OVERRIDE_LENGTH: usize = 500;

/// After a `property` keyword running from `start` to `property_end`, recognize a property override, which names an
/// inherited property without its type to publish it or change a specifier (`property OwnsObjects;`, `property
/// Cursor default crIBeam;`, `property Color stored IsColorStored;`), and push its range, keyword (or the `class`
/// before it) to `;`, onto `ranges`. A name followed by `:` or by an index list (`property Items[Index: Integer]: T`)
/// declares a property the grammar knows. Returns the index to resume scanning from.
pub(crate) fn scan_property_override(
    s: &[u16],
    start: usize,
    property_end: usize,
    ranges: &mut Vec<(usize, usize)>,
) -> usize {
    let name_start = skip_trivia(s, property_end);
    if !is_ident_start(unit_at(s, name_start)) {
        return property_end;
    }
    let i = skip_trivia(s, word_end(s, name_start + 1));
    let next = unit_at(s, i);
    if next == COLON || next == LBRACKET {
        return property_end;
    }
    let Some(end) = semicolon_end(s, i, MAX_OVERRIDE_LENGTH) else {
        return property_end;
    };
    ranges.push((class_before(s, start).unwrap_or(start), end));
    end
}
