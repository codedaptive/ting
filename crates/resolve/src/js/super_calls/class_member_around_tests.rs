// codechi:test rit
use super::class_member_around::class_member_around;
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, Node, NodeKind};

fn add(ctx: &mut MemoryContext, kind: NodeKind, qualified: &str, file: &str, lines: (u32, u32)) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    let mut n = node(qualified, kind, name, qualified, file, Language::Typescript, lines.0);
    n.end_line = lines.1;
    ctx.add_node(n.clone());
    n
}

fn placed(caller: Node, ctx: &MemoryContext) -> Option<(String, String)> {
    class_member_around(caller, ctx).map(|(member, cls)| (member.id, cls.id))
}

fn shop() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, NodeKind::Class, "Shop", "s.ts", (1, 20));
    ctx
}

#[test]
fn zut_method_is_its_own_member() {
    let mut ctx = shop();
    let run = add(&mut ctx, NodeKind::Method, "Shop::run", "s.ts", (2, 4));
    assert_eq!(placed(run, &ctx), Some(("Shop::run".into(), "Shop".into())));
}

// `handler = () => super.run()`: the class field is the member.
#[test]
fn zut_class_field_is_a_member() {
    let mut ctx = shop();
    let field = add(&mut ctx, NodeKind::Property, "Shop::handler", "s.ts", (5, 5));
    assert_eq!(placed(field, &ctx), Some(("Shop::handler".into(), "Shop".into())));
}

#[test]
fn zut_arrows_climb_to_their_member() {
    let mut ctx = shop();
    add(&mut ctx, NodeKind::Method, "Shop::later", "s.ts", (6, 10));
    add(&mut ctx, NodeKind::Function, "Shop::later::go", "s.ts", (7, 9));
    let inner = add(&mut ctx, NodeKind::Function, "Shop::later::go::step", "s.ts", (8, 8));
    assert_eq!(placed(inner, &ctx), Some(("Shop::later".into(), "Shop".into())));
}

// Fork js-super-calls.ts:71: four arrow levels are climbed, a fifth is not.
#[test]
fn zut_arrows_deeper_than_four_are_not_placed() {
    let mut ctx = shop();
    add(&mut ctx, NodeKind::Method, "Shop::m", "s.ts", (2, 19));
    let mut path = String::from("Shop::m");
    let mut last = None;
    for depth in 0..5u32 {
        path.push_str(&format!("::f{depth}"));
        last = Some(add(&mut ctx, NodeKind::Function, &path, "s.ts", (3 + depth, 18 - depth)));
    }
    assert_eq!(last.and_then(|caller| placed(caller, &ctx)), None);
}

#[test]
fn zut_top_level_function_is_not_placed() {
    let mut ctx = shop();
    let free = add(&mut ctx, NodeKind::Function, "helper", "s.ts", (30, 32));
    assert_eq!(placed(free, &ctx), None);
}

#[test]
fn zut_owner_in_another_file_or_lines_is_not_the_owner() {
    let mut ctx = shop();
    let elsewhere = add(&mut ctx, NodeKind::Method, "Shop::run", "other.ts", (2, 4));
    let below = add(&mut ctx, NodeKind::Method, "Shop::late", "s.ts", (25, 26));
    assert_eq!(placed(elsewhere, &ctx), None);
    assert_eq!(placed(below, &ctx), None);
}

#[test]
fn zut_member_of_a_non_class_is_not_placed() {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, NodeKind::Interface, "Shape", "s.ts", (1, 5));
    let area = add(&mut ctx, NodeKind::Method, "Shape::area", "s.ts", (2, 2));
    assert_eq!(placed(area, &ctx), None);
}
