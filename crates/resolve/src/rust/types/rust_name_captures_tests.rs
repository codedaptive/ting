// codechi:test zut
//! A name-built pattern is built only for a text that holds the name, and gets the name escaped.

use super::rust_name_captures::rust_name_captures;
use std::cell::Cell;

#[test]
fn zut_rust_name_captures_builds_only_for_a_text_holding_the_name() {
    for (name, text, expected, built) in [
        ("Foo", "type Foo = u8;", Some(vec!["type Foo", "Foo"]), true),
        ("Foo", "type Bar = u8;", None, false),
        ("a.b", "type aXb = u8;", None, false),
        ("a.b", "type aXb = a.b;", None, true),
        ("Foo", "type FooBar = u8;", None, true),
    ] {
        let calls = Cell::new(0);
        let got = rust_name_captures(name, text, |n| {
            calls.set(calls.get() + 1);
            format!(r"type ({n})\b")
        });
        let expected = expected.map(|v| v.into_iter().map(String::from).collect::<Vec<_>>());
        assert_eq!(got, expected, "{name:?} {text:?}");
        assert_eq!(calls.get(), usize::from(built), "{name:?} {text:?}");
    }
}
