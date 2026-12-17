// codechi:test zut
use super::closes_list::closes_list;

// The list's close of 4fdda779 name-matcher.ts:14066 with the return type of :13794: `\)\s*`, an optional
// `:(?:[^=;{}()\n]|PARAM_BRACE)*`, then `=>` or `{`; the match ends past that `=>` or `{`.

#[test]
fn body_or_arrow_after_the_close() {
    assert_eq!(closes_list(") {", 0), Some(3));
    assert_eq!(closes_list(") => 1", 0), Some(4));
}

#[test]
fn return_type_holding_an_object_type() {
    // name-matcher.ts:13781-13782: `delta(…): { removed: T[]; added: T[] } {`.
    assert_eq!(closes_list("): { removed: T[] } {", 0), Some(21));
}

#[test]
fn greedy_return_type_ends_at_its_last_body() {
    // The type is greedy: `{ a }` is read as an object type and the match ends past the second `{`, never the first.
    assert_eq!(closes_list("): { a } {", 0), Some(10));
    // `=` stops the type, so `: T => U {` ends past the `=>`.
    assert_eq!(closes_list("): T => U {", 0), Some(7));
}

#[test]
fn return_type_stays_on_its_line() {
    // name-matcher.ts:13779-13780: never a ternary's `: data.slice()` on the line below.
    assert_eq!(closes_list("): T\n{", 0), None);
}

#[test]
fn no_body_after_the_close() {
    assert_eq!(closes_list(");", 0), None);
}

#[test]
fn no_close_at_the_offset() {
    assert_eq!(closes_list("x) {", 0), None);
}
