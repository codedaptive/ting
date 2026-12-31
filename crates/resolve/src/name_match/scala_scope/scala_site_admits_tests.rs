// codechi:test rit
//! Fork `name-matcher.ts:7677-7728`: a chain link, a bare name and an unread line each decide a candidate their way.

use crate::name_match::ExactNameMemo;
use super::scala_site::ScalaSite;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// A context holding `main.scala` with `source` and a class `B` over lines 2-12 of it.
fn context(source: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.scala", source);
    ctx.add_node(node("b", NodeKind::Class, "B", "B", "main.scala", Language::Scala, 2));
    ctx
}

fn admits(ctx: &MemoryContext, line: u32, n: &Node) -> bool {
    let r = uref("caller", &n.name, EdgeKind::Calls.into(), "main.scala", Language::Scala, line);
    ScalaSite::new(&r, ctx, &ExactNameMemo::default()).admits(n)
}

fn member(qualified: &str, file: &str) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    node("m", NodeKind::Method, name, qualified, file, Language::Scala, 2)
}

#[test]
fn a_chain_link_keeps_what_its_receiver_names() {
    let ctx = context("\nclass B {\n  opt[Int](\"n\").action(x)\n}\n");
    assert!(admits(&ctx, 3, &member("Opt::action", "opt.scala")));
    assert!(!admits(&ctx, 3, &member("Router::action", "router.scala")));
}

#[test]
fn a_line_that_does_not_write_the_name_keeps_everything() {
    let ctx = context("\nclass B {\n  other()\n}\n");
    assert!(admits(&ctx, 3, &member("Utils::bar", "utils.scala")));
}

#[test]
fn a_bare_name_keeps_only_what_is_in_scope() {
    let ctx = context("\nclass B {\n  def run() = bar()\n}\n");
    assert!(!admits(&ctx, 3, &member("Utils::bar", "utils.scala")));
    assert!(admits(&ctx, 3, &member("B::bar", "b.scala")));
}
