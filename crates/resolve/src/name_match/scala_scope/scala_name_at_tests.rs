// codechi:test zut
//! Fork `name-matcher.ts:7681`: the name's first standalone occurrence on the line.

use super::scala_name_at::scala_name_at;

#[test]
fn finds_a_standalone_name() {
    assert_eq!(scala_name_at("  opt.action(x)", "action"), Some(6));
}

#[test]
fn skips_a_longer_word_that_ends_with_the_name() {
    assert_eq!(scala_name_at("  reaction(x); action(y)", "action"), Some(15));
}

#[test]
fn skips_a_name_preceded_by_a_dollar() {
    assert_eq!(scala_name_at("$f(1); f(2)", "f"), Some(7));
}

#[test]
fn skips_a_longer_word_that_starts_with_the_name() {
    assert_eq!(scala_name_at("fooBar(1); foo(2)", "foo"), Some(11));
}

#[test]
fn none_when_the_name_is_only_inside_words() {
    assert_eq!(scala_name_at("reactions()", "action"), None);
}
