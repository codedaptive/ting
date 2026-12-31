// codechi:test rit
use super::receiver_kind::ReceiverKind;
use super::scope_search::ScopeSearch;
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}};
use ::shared::{EdgeKind, Language, Node, NodeKind};

/// `Owner` implements `I` and extends `Base`, each in its own file.
fn ctx() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Owner.java", "class Owner extends Base implements I {}\n");
    ctx.add_node(node("owner", NodeKind::Class, "Owner", "Owner", "Owner.java", Language::Java, 1));
    ctx.add_node(node("iface", NodeKind::Interface, "I", "I", "I.java", Language::Java, 1));
    ctx.add_node(node("base", NodeKind::Class, "Base", "Base", "Base.java", Language::Java, 1));
    ctx.record_supertype("owner", "iface");
    ctx.record_supertype("owner", "base");
    ctx
}

fn through(candidates: &[Node], receiver: ReceiverKind) -> Option<String> {
    let ctx = ctx();
    let r = uref("caller", "save", EdgeKind::Calls.into(), "Owner.java", Language::Java, 1);
    let refs: Vec<&Node> = candidates.iter().collect();
    let owner = node("owner", NodeKind::Class, "Owner", "Owner", "Owner.java", Language::Java, 1);
    ScopeSearch::new(&r, &refs, &ctx, receiver).inherited_through(&owner).map(|n| n.id.clone())
}

fn method(id: &str, qn: &str, file: &str, is_abstract: bool) -> Node {
    let mut m = node(id, NodeKind::Method, "save", qn, file, Language::Java, 1);
    m.is_abstract = Some(is_abstract);
    m
}

// Fork name-matcher.ts:14321-14346.
#[test]
fn zut_interface_member_answers_when_no_class_implements() {
    let candidates = [method("i-save", "I::save", "I.java", false)];
    assert_eq!(through(&candidates, ReceiverKind::This), Some("i-save".into()));
}

#[test]
fn zut_class_member_beats_interface_member() {
    let candidates = [method("i-save", "I::save", "I.java", false), method("b-save", "Base::save", "Base.java", false)];
    assert_eq!(through(&candidates, ReceiverKind::This), Some("b-save".into()));
}

#[test]
fn zut_super_takes_no_interface_or_abstract_member() {
    let candidates = [method("i-save", "I::save", "I.java", false), method("b-save", "Base::save", "Base.java", true)];
    assert_eq!(through(&candidates, ReceiverKind::Super), None);
}

#[test]
fn zut_member_in_another_file_than_its_type_is_not_declared_by_it() {
    let candidates = [method("b-save", "Base::save", "Other.java", false)];
    assert_eq!(through(&candidates, ReceiverKind::This), None);
}
