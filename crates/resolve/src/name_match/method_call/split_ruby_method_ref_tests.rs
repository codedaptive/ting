// codechi:test zut
//! A Ruby member call's receiver and method. Expected values from fork name-matcher.ts:24400-24406.

use super::split_ruby_method_ref::split_ruby_method_ref;

#[test]
fn zut_split_ruby_method_ref() {
    for (name, split) in [
        ("writer.flush!", Some(("writer", "flush!", true))),
        ("options.key?", Some(("options", "key?", true))),
        ("self.class.ready?", Some(("self.class", "ready?", true))),
        ("request.raw_body", Some(("request", "raw_body", true))),
        ("HashConversions::to_params", Some(("HashConversions", "to_params", false))),
        // `\w+[!?]` needs a word before its one mark, and nothing after it.
        ("writer.!", None),
        ("writer.flush!?", None),
        ("writer.fl!ush", None),
        (".key?", None),
        ("a(b).key?", None),
    ] {
        assert_eq!(split_ruby_method_ref(name), split, "{name}");
    }
}
