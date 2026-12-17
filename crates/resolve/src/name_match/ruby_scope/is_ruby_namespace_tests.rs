// codechi:test rit
//! Fork `isRubyNamespace` (name-matcher.ts:9022-9024).

use super::is_ruby_namespace::is_ruby_namespace;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn is_ruby_namespace_is_a_ruby_class_or_module() {
    for (kind, language, want) in [
        (NodeKind::Class, Language::Ruby, true),
        (NodeKind::Module, Language::Ruby, true),
        (NodeKind::Method, Language::Ruby, false),
        (NodeKind::Class, Language::Python, false),
    ] {
        assert_eq!(is_ruby_namespace(&node("n", kind, "A", "A", "a.rb", language, 1)), want, "{kind:?} {language:?}");
    }
}
