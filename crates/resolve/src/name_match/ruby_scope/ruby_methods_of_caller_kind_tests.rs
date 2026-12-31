// codechi:test rit
//! Fork `rubyMethodsOfCallerKind` (name-matcher.ts:8888-8902).

use super::ruby_fixture::{ruby_node, ruby_project};
use super::ruby_methods_of_caller_kind::ruby_methods_of_caller_kind;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn ruby_methods_of_caller_kind_splits_twins_by_the_callers_kind() {
    let ctx = ruby_project();
    let inst = ruby_node("inst", NodeKind::Method, "W::build", "w.rb", (1, 1), false);
    let stat = ruby_node("stat", NodeKind::Method, "W::build", "w.rb", (2, 2), true);
    let lone = ruby_node("lone", NodeKind::Method, "V::build", "v.rb", (1, 1), true);
    let all = vec![inst.clone(), stat.clone(), lone.clone()];
    for (caller, candidates, want) in [
        ("widget-run", all.clone(), vec!["inst", "lone"]),
        ("widget-go", all.clone(), vec!["stat", "lone"]),
        ("widget", all.clone(), vec!["inst", "stat", "lone"]),
        ("nobody", all.clone(), vec!["inst", "stat", "lone"]),
        ("widget-run", vec![stat.clone()], vec!["stat"]),
        ("widget-run", vec![stat.clone(), lone.clone()], vec!["stat", "lone"]),
    ] {
        let r = uref(caller, "build", EdgeKind::Calls.into(), "lib/base.rb", Language::Ruby, 21);
        let ids: Vec<String> = ruby_methods_of_caller_kind(candidates, &r, &ctx).into_iter().map(|n| n.id).collect();
        assert_eq!(ids, want, "{caller}");
    }
}
