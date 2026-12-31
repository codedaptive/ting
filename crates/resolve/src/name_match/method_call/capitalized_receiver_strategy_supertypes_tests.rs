// codechi:test rit
//! Inherited methods reached through a capitalized receiver.

use crate::name_match::ExactNameMemo;
use super::capitalized_receiver_strategy::capitalized_receiver_strategy;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

// Fork name-matcher.ts:23160-23162, 25278, 31104-31109; fork DB three.min.js
// resolves Sc::raycast to Lr::copy as instance-method at 0.8.
#[test]
fn zut_js_supertypes_capitalized_receiver_inherits_copy() {
    let mut ctx = MemoryContext::default();
    let file = "src/a.js";
    ctx.add_file(file, "class Lr { copy(e) {} }\nclass Fc extends Lr {}\n");
    ctx.add_node(node("base", NodeKind::Class, "Lr", "Lr", file, Language::Javascript, 1));
    ctx.add_node(node("copy", NodeKind::Method, "copy", "Lr::copy", file, Language::Javascript, 1));
    ctx.add_node(node("child", NodeKind::Class, "Fc", "Fc", file, Language::Javascript, 2));
    let r = uref("call", "fc.copy", EdgeKind::Calls.into(), file, Language::Javascript, 3);
    let result = capitalized_receiver_strategy("fc", "copy", &r, &ctx, &ExactNameMemo::default()).map(|m| {
        (ctx.get_node_by_id(&m.target_node_id).unwrap().qualified_name, m.confidence, m.resolved_by)
    });
    assert_eq!(result, Some(("Lr::copy".into(), 0.8, ResolvedBy::InstanceMethod)));
}
