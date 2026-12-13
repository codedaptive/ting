use super::comments::skip_trivia;
use super::conditionals::ConditionalGroup;
use super::fields::scan_property_override;
use super::headers::{blank_conditionals_after_header, semicolon_end, MAX_HEADER_PART_LENGTH};
use super::loops::scan_for_in_variable;
use super::parameters::scan_parameter_list;
use super::records::scan_anonymous_record;
use super::units::{unit_at, DOT, GT, LF, LPAREN, LT, RPAREN, SEMI};
use super::words::{class_before, is_ident_start, is_routine_keyword, lower_slice, word_end};
use std::collections::HashMap;

/// At the word from `i` to `e`, read a routine header (its parameters' attributes, then the conditionals after it),
/// a property override, an anonymous record or a for-in variable, pushing what to blank onto `ranges` and `words`.
/// Returns the index to resume scanning from, or `None` when the word starts none of these.
pub(crate) fn scan_declaration(
    s: &[u16],
    i: usize,
    e: usize,
    group_at: &HashMap<usize, &ConditionalGroup>,
    ranges: &mut Vec<(usize, usize)>,
    words: &mut Vec<(usize, usize, &'static str)>,
) -> Option<usize> {
    let len = e - i;
    // The keywords read here are 6 to 11 units long, `for` aside.
    let word = if (6..=11).contains(&len) { lower_slice(s, i, e) } else { String::new() };
    // `operator` is no reserved word in Delphi (a call `Operator([1, 2])` is code), so it starts a header only after
    // `class`.
    if is_routine_keyword(&word) && (word != "operator" || class_before(s, i).is_some()) {
        let open = skip_trivia(s, routine_name_end(s, e));
        let next = if unit_at(s, open) == LPAREN { scan_parameter_list(s, open, ranges) } else { e };
        if !group_at.is_empty() {
            if let Some(header_end) = semicolon_end(s, next, MAX_HEADER_PART_LENGTH) {
                blank_conditionals_after_header(s, header_end, group_at, ranges);
            }
        }
        return Some(next);
    }
    match word.as_str() {
        "property" => Some(scan_property_override(s, i, e, ranges)),
        "record" => Some(scan_anonymous_record(s, i, e, ranges, words)),
        _ if len == 3 && lower_slice(s, i, e) == "for" => Some(scan_for_in_variable(s, e, ranges)),
        _ => None,
    }
}

/// The index after a routine's name (`Name`, `TFoo.Bar`, `TFoo<T>.Bar<U>`, `Get<T: class, constructor>`) read from
/// `i`, or `i` itself with trivia skipped when no name starts there (`procedure(…) of object`). A `<` whose list meets
/// a `;`, a parenthesis or a line feed before it closes is no generic parameter list, and the name ends before it.
pub(crate) fn routine_name_end(s: &[u16], mut i: usize) -> usize {
    loop {
        i = skip_trivia(s, i);
        if !is_ident_start(unit_at(s, i)) {
            return i;
        }
        i = word_end(s, i + 1);
        let mut j = skip_trivia(s, i);
        if unit_at(s, j) == LT {
            let mut depth = 0i32;
            while j < s.len() {
                match s[j] {
                    LT => depth += 1,
                    GT => {
                        depth -= 1;
                        if depth == 0 {
                            j += 1;
                            break;
                        }
                    }
                    SEMI | LPAREN | RPAREN | LF => return i,
                    _ => {}
                }
                j += 1;
            }
            i = j;
            j = skip_trivia(s, i);
        }
        if unit_at(s, j) != DOT {
            return i;
        }
        i = j + 1;
    }
}
