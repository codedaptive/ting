// codechi:test rit
use super::match_enclosing_scope_member::match_enclosing_scope_member;
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}, types::UnresolvedRef};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn setup(language: Language, receiver: &str) -> (MemoryContext, UnresolvedRef, Vec<Node>) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("app", &format!("class Owner extends Base {{\n  run() {{ {receiver} }}\n}}\n"));
    let mut owner = node("owner", NodeKind::Class, "Owner", "Owner", "app", language, 1);
    owner.end_line = 3;
    ctx.add_node(owner);
    ctx.add_node(node("caller", NodeKind::Method, "run", "Owner::run", "app", language, 2));
    let mut r = uref("caller", "save", EdgeKind::Calls.into(), "app", language, 2);
    r.column = 10;
    let own = node("own", NodeKind::Method, "save", "Owner::save", "app", language, 1);
    let other = node("other", NodeKind::Method, "save", "Other::save", "app", language, 2);
    (ctx, r, vec![other, own])
}

fn picked(ctx: &MemoryContext, r: &UnresolvedRef, candidates: &[Node]) -> Option<String> {
    let refs: Vec<&Node> = candidates.iter().collect();
    match_enclosing_scope_member(r, &refs, ctx).map(|n| n.id)
}

// Fork name-matcher.ts:14251-14305 and :14387-14414.
#[test]
fn zut_this_selects_own_class_member() {
    let (ctx, r, candidates) = setup(Language::Javascript, "this.save()");
    assert_eq!(picked(&ctx, &r, &candidates), Some("own".into()));
}

#[test]
fn zut_javascript_bare_call_does_not_select_member() {
    let (ctx, r, candidates) = setup(Language::Javascript, "save()");
    assert_eq!(picked(&ctx, &r, &candidates), None);
}

#[test]
fn zut_java_bare_call_selects_own_member() {
    let (ctx, r, candidates) = setup(Language::Java, "save()");
    assert_eq!(picked(&ctx, &r, &candidates), Some("own".into()));
}

#[test]
fn zut_python_self_selects_own_member() {
    let (ctx, r, candidates) = setup(Language::Python, "self.save()");
    assert_eq!(picked(&ctx, &r, &candidates), Some("own".into()));
}

#[test]
fn zut_super_skips_own_member_and_selects_resolved_base() {
    // Fork name-matcher.ts:14319-14345 and :14401-14411.
    let (mut ctx, r, mut candidates) = setup(Language::Java, "super.save()");
    ctx.add_file("base", "class Base { void save() {} }");
    ctx.add_node(node("base", NodeKind::Class, "Base", "Base", "base", Language::Java, 1));
    ctx.record_supertype("owner", "base");
    candidates.push(node("base-save", NodeKind::Method, "save", "Base::save", "base", Language::Java, 1));
    assert_eq!(picked(&ctx, &r, &candidates), Some("base-save".into()));
}

#[test]
fn zut_concrete_ancestor_beats_nearer_interface_declaration() {
    // Fork name-matcher.ts:14326-14345 retains an interface only until a class implementation is found.
    let (mut ctx, r, _) = setup(Language::Java, "this.save()");
    ctx.add_file("iface", "interface I { void save(); }");
    ctx.add_file("mid", "class Mid extends Base implements I {}");
    ctx.add_file("base", "class Base { void save() {} }");
    ctx.add_node(node("iface", NodeKind::Interface, "I", "I", "iface", Language::Java, 1));
    ctx.add_node(node("mid", NodeKind::Class, "Mid", "Mid", "mid", Language::Java, 1));
    ctx.add_node(node("base", NodeKind::Class, "Base", "Base", "base", Language::Java, 1));
    ctx.record_supertype("owner", "iface");
    ctx.record_supertype("owner", "mid");
    ctx.record_supertype("mid", "base");
    let candidates = vec![
        node("interface-save", NodeKind::Method, "save", "I::save", "iface", Language::Java, 1),
        node("base-save", NodeKind::Method, "save", "Base::save", "base", Language::Java, 1),
    ];
    assert_eq!(picked(&ctx, &r, &candidates), Some("base-save".into()));
}
