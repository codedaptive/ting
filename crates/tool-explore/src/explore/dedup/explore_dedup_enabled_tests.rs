// codechi:test zut
use super::*;
#[test]
fn disabled_without_explicit_opt_in() {
    for x in [None, Some(""), Some("0"), Some("false")] {
        assert!(!explore_dedup_enabled(x));
    }
    for x in ["1", " TRUE ", "on", "yes"] {
        assert!(explore_dedup_enabled(Some(x)));
    }
}

/// Every character of JavaScript's `\s` class, the set `String.prototype.trim` removes at both ends.
fn javascript_whitespace() -> Vec<char> {
    ('\t'..='\r')
        .chain([' ', '\u{A0}', '\u{1680}'])
        .chain('\u{2000}'..='\u{200A}')
        .chain(['\u{2028}', '\u{2029}', '\u{202F}', '\u{205F}', '\u{3000}', '\u{FEFF}'])
        .collect()
}

#[test]
fn an_unset_value_is_off() {
    assert!(!explore_dedup_enabled(None));
}

#[test]
fn the_four_words_are_on_in_any_case() {
    for word in ["1", "true", "on", "yes", "TRUE", "True", "On", "YES", "yEs"] {
        assert!(explore_dedup_enabled(Some(word)), "{word}");
    }
}

#[test]
fn every_javascript_whitespace_character_is_trimmed_around_an_accepted_word() {
    for ws in javascript_whitespace() {
        let padded = format!("{ws}on{ws}");
        assert!(explore_dedup_enabled(Some(padded.as_str())), "U+{:04X}", ws as u32);
    }
}

#[test]
fn an_empty_or_all_whitespace_value_is_off() {
    for raw in ["", " ", "\t\n", "\u{FEFF}", "\u{3000}\u{A0}"] {
        assert!(!explore_dedup_enabled(Some(raw)), "{raw:?}");
    }
}

#[test]
fn zero_false_and_other_values_are_off() {
    for raw in [
        "0", "00", "2", "false", "FALSE", "off", "no", "n", "t", "y", "enabled", "onn", "xtrue", "truee", "1x", "true1",
        "ontrue",
    ] {
        assert!(!explore_dedup_enabled(Some(raw)), "{raw}");
    }
}

#[test]
fn whitespace_inside_a_value_is_not_removed() {
    for raw in ["o n", "tr ue", "1 1", "1\t1", "t\true", "yes please", "on\n1"] {
        assert!(!explore_dedup_enabled(Some(raw)), "{raw:?}");
    }
}

#[test]
fn unicode_whitespace_that_javascript_does_not_trim_is_off() {
    for raw in ["\u{0085}1", "1\u{0085}", "\u{180E}on", "on\u{180E}", "\u{200B}yes", "yes\u{200B}"] {
        assert!(!explore_dedup_enabled(Some(raw)), "{raw:?}");
    }
}

#[test]
fn unicode_case_is_lowered_not_folded() {
    // U+017F (long s) folds to `s` under case folding, but JavaScript's toLowerCase leaves it as it is.
    assert!(!explore_dedup_enabled(Some("ye\u{17F}")));
    assert!(!explore_dedup_enabled(Some("\u{FF34}RUE")));
}
