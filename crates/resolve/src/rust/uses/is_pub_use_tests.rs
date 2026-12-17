// codechi:test zut
use super::is_pub_use::is_pub_use;

fn at_use(text: &str) -> bool {
    is_pub_use(text, text.rfind("use").unwrap_or(0))
}

#[test]
fn pub_of_any_reach_passes_a_use_on() {
    for text in ["pub use a;", "pub(crate) use a;", "pub (in crate::x) use a;", "x;\npub  use a;"] {
        assert!(at_use(text), "{text}");
    }
}

#[test]
fn a_private_use_or_a_word_ending_in_pub_is_none() {
    for text in ["use a;", "nopub use a;", "f(x) use a;", "pub((x)) use a;"] {
        assert!(!at_use(text), "{text}");
    }
}
