// codechi:test zut
use super::js_words::js_words;

#[test]
fn zut_words_with_their_offsets() {
    assert_eq!(js_words("class A extends $b_1 {"), vec![(0, "class"), (6, "A"), (8, "extends"), (16, "$b_1")]);
}

#[test]
fn zut_dot_and_punctuation_split_words() {
    assert_eq!(js_words("ns.Base<T>(x)"), vec![(0, "ns"), (3, "Base"), (8, "T"), (11, "x")]);
}

// The fork's `\w` is ASCII-only, so a non-ASCII letter ends a word; offsets stay byte offsets.
#[test]
fn zut_non_ascii_letter_is_no_word_character() {
    assert_eq!(js_words("caf\u{e9} ok"), vec![(0, "caf"), (6, "ok")]);
}

#[test]
fn zut_text_without_words() {
    assert!(js_words(" {}().; ").is_empty());
}
