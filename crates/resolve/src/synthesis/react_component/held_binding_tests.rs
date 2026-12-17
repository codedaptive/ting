// codechi:test rit
use super::held_binding::held_binding;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// 4fdda779 frameworks/react.ts:860-871.

fn held(source: &str, name: &str) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.tsx", source);
    let mut value = node("v", NodeKind::Constant, name, name, "src/a.tsx", Language::Tsx, 1);
    value.end_line = 1;
    value.start_column = 6;
    held_binding(&value, &ctx)
}

#[test]
fn value_holding_a_binding() {
    assert_eq!(held("const Avatar = AvatarWithHoverCard;", "Avatar").as_deref(), Some("AvatarWithHoverCard"));
}

#[test]
fn binding_under_a_type_assertion() {
    assert_eq!(held("const Page = Inner as FC;", "Page").as_deref(), Some("Inner"));
}

#[test]
fn call_is_no_held_binding() {
    assert_eq!(held("const A = make();", "A"), None);
}

#[test]
fn own_name_is_no_held_binding() {
    assert_eq!(held("const A = A;", "A"), None);
}
