// codechi:test rit
//! Fork `rubyMethodsOfKindFirst` (name-matcher.ts:31121-31134).

use super::ruby_fixture::ruby_node;
use super::ruby_method_kind::RubyMethodKind;
use super::ruby_methods_of_kind_first::ruby_methods_of_kind_first;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

#[test]
fn ruby_methods_of_kind_first_puts_the_kind_first() {
    let inst = ruby_node("inst", NodeKind::Method, "W::build", "w.rb", (1, 1), false);
    let stat = ruby_node("stat", NodeKind::Method, "W::build", "w.rb", (2, 2), true);
    let mut py = node("py", NodeKind::Method, "build", "W::build", "w.py", Language::Python, 1);
    py.is_static = Some(true);
    for (methods, kind, want) in [
        (vec![&inst, &stat], Some(RubyMethodKind::Class), vec!["stat", "inst"]),
        (vec![&inst, &stat], Some(RubyMethodKind::Instance), vec!["inst", "stat"]),
        (vec![&stat, &inst], None, vec!["stat", "inst"]),
        (vec![&inst, &py], Some(RubyMethodKind::Class), vec!["inst", "py"]),
        (vec![&py, &inst], Some(RubyMethodKind::Instance), vec!["inst", "py"]),
    ] {
        let sorted = ruby_methods_of_kind_first(methods, kind);
        let ids: Vec<&str> = sorted.into_iter().map(|n: &Node| n.id.as_str()).collect();
        assert_eq!(ids, want, "{kind:?}");
    }
}
