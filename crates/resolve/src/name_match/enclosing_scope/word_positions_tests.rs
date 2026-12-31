// codechi:test zut
use super::word_positions::word_positions;

// Fork name-matcher.ts:14224: `(?<![\w$])name(?![\w$])`, matched globally.
#[test]
fn zut_whole_words_only() {
    assert_eq!(word_positions("add(x); this.add(y); readd(); add_x; $add", "add"), vec![0, 13]);
}

#[test]
fn zut_dollar_is_a_word_character() {
    assert_eq!(word_positions("$s extends Lr", "Lr"), vec![11]);
    assert!(word_positions("a$Lr", "Lr").is_empty());
}

#[test]
fn zut_offsets_are_bytes_after_non_ascii_text() {
    assert_eq!(word_positions("é run()", "run"), vec![3]);
}

#[test]
fn zut_absent_word() {
    assert!(word_positions("class Owner {", "Base").is_empty());
}
