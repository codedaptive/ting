// codechi:test rit
use super::inherited_method::inherited_method;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, Node, NodeKind};

/// A one-line instance method `run` of the class declared in `file` at line 1.
fn run_in(qualified: &str, file: &str) -> Node {
    let mut m = node(qualified, NodeKind::Method, "run", qualified, file, Language::Javascript, 2);
    m.end_line = 2;
    m
}

/// Classes `L0`, `L1`, … each in its own (unread) file, `L<i>` extending `L<i+1>`; `with_run` lists the levels that
/// declare an instance `run`.
fn chain(levels: u32, with_run: &[u32]) -> (MemoryContext, Node) {
    let mut ctx = MemoryContext::default();
    for i in 0..levels {
        let name = format!("L{i}");
        let file = format!("l{i}.js");
        ctx.add_node(node(&name, NodeKind::Class, &name, &name, &file, Language::Javascript, 1));
        if with_run.contains(&i) {
            let qualified = format!("{name}::run");
            ctx.add_node(run_in(&qualified, &file));
        }
        if i + 1 < levels {
            ctx.record_supertype(&name, &format!("L{}", i + 1));
        }
    }
    let root = node("L0", NodeKind::Class, "L0", "L0", "l0.js", Language::Javascript, 1);
    (ctx, root)
}

fn found(ctx: &MemoryContext, cls: &Node, is_static: bool) -> Option<String> {
    inherited_method(cls, "run", is_static, ctx, &JsImportResolver::new()).map(|m| m.id)
}

#[test]
fn zut_nearest_ancestor_wins() {
    let (ctx, root) = chain(3, &[1, 2]);
    assert_eq!(found(&ctx, &root, false).as_deref(), Some("L1::run"));
}

#[test]
fn zut_own_method_is_not_inherited() {
    let (ctx, root) = chain(2, &[0]);
    assert_eq!(found(&ctx, &root, false), None);
}

// Fork js-super-calls.ts:24: MAX_ANCESTRY 8 levels, so the 8th ancestor is reached and the 9th is not.
#[test]
fn zut_eighth_ancestor_is_reached() {
    let (ctx, root) = chain(9, &[8]);
    assert_eq!(found(&ctx, &root, false).as_deref(), Some("L8::run"));
}

#[test]
fn zut_ninth_ancestor_is_not_reached() {
    let (ctx, root) = chain(10, &[9]);
    assert_eq!(found(&ctx, &root, false), None);
}

#[test]
fn zut_static_call_skips_instance_method() {
    let (ctx, root) = chain(2, &[1]);
    assert_eq!(found(&ctx, &root, true), None);
}

#[test]
fn zut_cycle_ends() {
    let (ctx, root) = chain(3, &[]);
    ctx.record_supertype("L2", "L0");
    assert_eq!(found(&ctx, &root, false), None);
}

#[test]
fn zut_first_parent_of_a_level_wins() {
    let mut ctx = MemoryContext::default();
    for (name, file) in [("C", "c.js"), ("P", "p.js"), ("Q", "q.js")] {
        ctx.add_node(node(name, NodeKind::Class, name, name, file, Language::Javascript, 1));
    }
    for (qualified, file) in [("P::run", "p.js"), ("Q::run", "q.js")] {
        ctx.add_node(run_in(qualified, file));
    }
    ctx.record_supertype("C", "Q");
    ctx.record_supertype("C", "P");
    let cls = node("C", NodeKind::Class, "C", "C", "c.js", Language::Javascript, 1);
    assert_eq!(found(&ctx, &cls, false).as_deref(), Some("Q::run"));
}
