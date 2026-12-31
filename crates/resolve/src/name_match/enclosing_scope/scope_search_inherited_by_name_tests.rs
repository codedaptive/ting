// codechi:test rit
use super::receiver_kind::ReceiverKind;
use super::scope_search::ScopeSearch;
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn by_name(ctx: &MemoryContext, candidates: &[Node], receiver: ReceiverKind, supers: &[&str]) -> Option<String> {
    let r = uref("caller", "save", EdgeKind::Calls.into(), "app/Owner.scala", Language::Scala, 1);
    let refs: Vec<&Node> = candidates.iter().collect();
    let supers: Vec<String> = supers.iter().map(|s| (*s).to_owned()).collect();
    ScopeSearch::new(&r, &refs, ctx, receiver).inherited_by_name(&supers, "Owner").map(|n| n.id.clone())
}

fn method(id: &str, qn: &str, file: &str, language: Language) -> Node {
    node(id, NodeKind::Method, "save", qn, file, language, 1)
}

// Fork name-matcher.ts:14376-14380: overloads in one file answer with the first.
#[test]
fn zut_overloads_in_one_file() {
    let candidates = [method("a", "Base::save", "lib/Base.scala", Language::Scala), method("b", "Base::save", "lib/Base.scala", Language::Scala)];
    assert_eq!(by_name(&MemoryContext::default(), &candidates, ReceiverKind::This, &["Base"]), Some("a".into()));
}

#[test]
fn zut_copies_in_several_files_need_the_callers() {
    let copies = [method("x", "Base::save", "x/Base.scala", Language::Scala), method("own", "Base::save", "app/Owner.scala", Language::Scala)];
    assert_eq!(by_name(&MemoryContext::default(), &copies, ReceiverKind::This, &["Base"]), Some("own".into()));
    let elsewhere = [method("x", "Base::save", "x/Base.scala", Language::Scala), method("y", "Base::save", "y/Base.scala", Language::Scala)];
    assert_eq!(by_name(&MemoryContext::default(), &elsewhere, ReceiverKind::This, &["Base"]), None);
}

// Fork name-matcher.ts:14366-14372: the caller's language's type of the name rules out another language's.
#[test]
fn zut_own_language_type_excludes_other_language() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("results", NodeKind::Class, "Results", "Results", "lib/Results.scala", Language::Scala, 1));
    let candidates = [method("java", "Results::save", "lib/Results.java", Language::Java)];
    assert_eq!(by_name(&ctx, &candidates, ReceiverKind::This, &["Results"]), None);
}

// Fork name-matcher.ts:14373-14375: `super` never takes an interface's declaration.
#[test]
fn zut_super_skips_interface_member() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("iface", NodeKind::Interface, "Base", "Base", "lib/Base.scala", Language::Scala, 1));
    let candidates = [method("i", "Base::save", "lib/Base.scala", Language::Scala)];
    assert_eq!(by_name(&ctx, &candidates, ReceiverKind::Super, &["Base"]), None);
    assert_eq!(by_name(&ctx, &candidates, ReceiverKind::This, &["Base"]), Some("i".into()));
}

// Fork name-matcher.ts:14361-14364: later levels come from the supertypes' own supertype names.
#[test]
fn zut_climbs_to_a_grandparent() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("mid", NodeKind::Class, "Mid", "Mid", "lib/Mid.scala", Language::Scala, 1));
    ctx.add_node(node("top", NodeKind::Class, "Top", "Top", "lib/Top.scala", Language::Scala, 1));
    ctx.record_supertype("mid", "top");
    let candidates = [method("t", "Top::save", "lib/Top.scala", Language::Scala)];
    assert_eq!(by_name(&ctx, &candidates, ReceiverKind::This, &["Mid"]), Some("t".into()));
}
