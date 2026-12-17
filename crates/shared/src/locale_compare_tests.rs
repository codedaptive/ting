// codechi:test zut
//! `locale_compare`: the orders below were read from Node's `localeCompare` (ICU root).

use std::cmp::Ordering::{Greater, Less};

use super::locale_compare::locale_compare;

fn sorted(words: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    out.sort_by(|a, b| locale_compare(a, b));
    out
}

#[test]
fn ignores_case_first_then_puts_lowercase_first() {
    assert_eq!(locale_compare("apple", "Banana"), Less);
    assert_eq!(locale_compare("Banana", "apple"), Greater);
    assert_eq!(sorted(&["AB", "Ab", "aB", "ab"]), ["ab", "aB", "Ab", "AB"]);
}

#[test]
fn punctuation_in_icu_order_then_digits_then_letters() {
    let words = [
        "h/x.go",
        "a$b",
        "AB",
        "a1",
        "a/b",
        "a.b",
        "a-b",
        "a_b",
        "a b",
        "a",
        "ab",
        "aB",
        "Ab",
        "h_v2/x.go",
    ];
    assert_eq!(
        sorted(&words),
        [
            "a",
            "a b",
            "a_b",
            "a-b",
            "a.b",
            "a/b",
            "a$b",
            "a1",
            "ab",
            "aB",
            "Ab",
            "AB",
            "h_v2/x.go",
            "h/x.go"
        ]
    );
    let all: Vec<String> = "$~|>=<+^`%#&\\/*@}{][)(\"'.?!:;,-_"
        .chars()
        .map(String::from)
        .collect();
    let all: Vec<&str> = all.iter().map(String::as_str).collect();
    assert_eq!(sorted(&all).concat(), "_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$");
}

#[test]
fn non_ascii_sorts_after_ascii_letters_by_code_point() {
    // The documented limit, not ICU's order: Node puts ".é" beside ".e", before ".z" (parity known difference 12).
    assert_eq!(locale_compare(".é", ".z"), Greater);
    assert_eq!(sorted(&[".ü", ".é", ".z", ".e"]), [".e", ".z", ".é", ".ü"]);
}
