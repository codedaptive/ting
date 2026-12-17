// codechi:test zut
//! Backwards receiver reading removes arguments and macro markers without inventing an owner.

use super::rust_call_receiver_name;

#[test]
fn u3_receiver_names_keep_paths_and_chain_words_without_arguments() {
    assert_eq!(
        rust_call_receiver_name("let v = Command::new(\"x\").short_flag('f')."),
        "Command::new.short_flag"
    );
    assert_eq!(rust_call_receiver_name("arg!(nested(a, b))."), "arg");
    assert_eq!(
        rust_call_receiver_name("let value = cache[index(a)].get()."),
        "cache.get"
    );
    assert_eq!(
        rust_call_receiver_name("(&Thing { value: make() })."),
        "Thing"
    );
}

#[test]
fn u3_unbalanced_receiver_arguments_supply_no_owner_word() {
    assert_eq!(rust_call_receiver_name("flag(a))."), "");
    assert_eq!(rust_call_receiver_name("   "), "");
    assert_eq!(
        rust_call_receiver_name("::module::Pool::new()."),
        "module::Pool::new"
    );
}

#[test]
fn u3_review_whitespace_a_space_after_the_receiver_word_ends_the_receiver() {
    // fork name-matcher.ts:5927-5953 (rustGoReceiverName): the backward reading breaks at a space and names no
    // receiver. Only an actual dot suffix consumes surrounding whitespace; whitespace on its own remains.
    assert_eq!(rust_call_receiver_name("pool "), "");
    assert_eq!(rust_call_receiver_name("pool() "), "");
}

#[test]
fn u3_review_whitespace_a_word_with_no_space_before_the_dot_is_the_receiver() {
    // Positive control, fork name-matcher.ts:5927: the same word with no space is the receiver.
    assert_eq!(rust_call_receiver_name("pool()"), "pool");
}

#[test]
fn u3_review_whitespace_only_an_actual_dot_suffix_consumes_whitespace() {
    assert_eq!(rust_call_receiver_name("pool() .  "), "pool");
    assert_eq!(rust_call_receiver_name("pool()  "), "");
    assert_eq!(rust_call_receiver_name("pool() . trailing "), "");
}
