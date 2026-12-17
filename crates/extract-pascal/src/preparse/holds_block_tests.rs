// codechi:test zut
use super::holds_block::holds_block;

fn block(s: &str) -> bool {
    let units: Vec<u16> = s.encode_utf16().collect();
    holds_block(&units, 0, units.len())
}

#[test]
fn a_begin_or_an_asm_word_is_a_block() {
    assert!(block(" var I: Integer; BEGIN"));
    assert!(block(" Asm nop"));
}

#[test]
fn words_in_comments_strings_or_longer_words_are_not() {
    assert!(!block(" { begin } 'asm' (* begin *) Beginning asms inline;"));
}
