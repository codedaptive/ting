//! The normaliser's regex literals: every match of a `\R` regex becomes the token taken literally; every match of a
//! `\X` regex becomes the token with its groups expanded.
use crate::normalise_text::normalise_text;

fn zut_row_22_regex_mappings_replace_all_matches_with_literal_tokens() {
    let cases = [
        ("all matches", "a b12 b3", "X", "a X X\n"),
        ("literal token", "b12 b3", "$1", "$1 $1\n"),
        ("no match", "a b", "X", "a b\n"),
    ];
    let mut failures = Vec::new();
    for (name, input, token, expected) in cases {
        let got = normalise_text(input, &[(r"\Rb[0-9]+".into(), token.into())]);
        if got != expected {
            failures.push((name, got, expected));
        }
    }
    assert_eq!(failures, vec![]);
}

fn zut_expanding_regex_literals_carry_the_first_group_into_the_token() {
    let cases = [
        ("group carried", "a b12 b3", "<${1}>", "a <12> <3>\n"),
        ("no match", "a b", "<${1}>", "a b\n"),
    ];
    let mut failures = Vec::new();
    for (name, input, token, expected) in cases {
        let got = normalise_text(input, &[(r"\Xb([0-9]+)".into(), token.into())]);
        if got != expected {
            failures.push((name, got, expected));
        }
    }
    assert_eq!(failures, vec![]);
}

case_table! {
    zut_row_22_regex_mappings_replace_all_matches_with_literal_tokens,
    zut_expanding_regex_literals_carry_the_first_group_into_the_token,
}
