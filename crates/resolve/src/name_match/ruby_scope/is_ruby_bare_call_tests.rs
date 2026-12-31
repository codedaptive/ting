// codechi:test rit
//! Fork `rubyBare` (name-matcher.ts:14557).

use super::is_ruby_bare_call::is_ruby_bare_call;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn is_ruby_bare_call_is_a_ruby_call_by_a_plain_name() {
    for (name, kind, language, want) in [
        ("http", EdgeKind::Calls, Language::Ruby, true),
        ("valid?", EdgeKind::Calls, Language::Ruby, true),
        ("save!", EdgeKind::Calls, Language::Ruby, true),
        ("_x1", EdgeKind::Calls, Language::Ruby, true),
        ("x?!", EdgeKind::Calls, Language::Ruby, false),
        ("?", EdgeKind::Calls, Language::Ruby, false),
        ("a.b", EdgeKind::Calls, Language::Ruby, false),
        ("Foo::bar", EdgeKind::Calls, Language::Ruby, false),
        ("9x", EdgeKind::Calls, Language::Ruby, false),
        ("http", EdgeKind::References, Language::Ruby, false),
        ("http", EdgeKind::Calls, Language::Python, false),
    ] {
        let r = uref("caller", name, kind.into(), "a.rb", language, 1);
        assert_eq!(is_ruby_bare_call(&r), want, "{name} {kind:?} {language:?}");
    }
}
