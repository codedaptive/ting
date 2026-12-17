//! Exact-name matching: the Scala bare-call member scope filter.

use ::resolve_context_memory::MemoryContext;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_scala_scope::scala_exact_name_filter;
use resolve_base_model::context::ResolutionContext;
use resolve_name_memo::ExactNameMemo;

fn target(
    language: Language,
    source: &str,
    line: u32,
    name: &str,
    kind: EdgeKind,
    nodes: Vec<Node>,
    other_files: &[(&str, &str)],
) -> Option<String> {
    let file = match language {
        Language::Scala => "main.scala",
        _ => unreachable!(),
    };
    let mut ctx: MemoryContext = context_of(nodes);
    ctx.add_file(file, source);
    for (path, text) in other_files {
        ctx.add_file(path, text);
    }
    let mut r = uref("caller", name, kind.into(), file, language, line);
    r.column = u32::try_from(source.lines().nth((line - 1) as usize).unwrap().find(name).unwrap()).unwrap();
    let candidates = ctx.shared_nodes_by_name(&r.reference_name);
    let memo = ExactNameMemo::default();
    let admits = scala_exact_name_filter(&r, &ctx, &memo).expect("bare Scala call");
    let mut kept = candidates.iter().filter(|node| admits(node));
    let first = kept.next().map(|node| node.id.clone());
    assert!(kept.next().is_none(), "a namesake escaped the scope filter");
    first
}

fn member(id: &str, kind: NodeKind, name: &str, qualified: &str, file: &str, lang: Language) -> Node {
    node(id, kind, name, qualified, file, lang, 2)
}

#[test]
fn scala_chain_rejects_unrelated_router_action() {
    let n = member("router-action", NodeKind::Method, "action", "Router::action", "router.scala", Language::Scala);
    assert_eq!(target(Language::Scala, "def run() = {\n  opt[Int](\"n\").action(x)\n}\n", 2, "action", EdgeKind::Calls, vec![n], &[]), None);
}

#[test]
fn scala_chain_keeps_matching_opt_action() {
    let n = member("opt-action", NodeKind::Method, "action", "Opt::action", "opt.scala", Language::Scala);
    assert_eq!(target(Language::Scala, "def run() = {\n  opt[Int](\"n\").action(x)\n}\n", 2, "action", EdgeKind::Calls, vec![n], &[]), Some("opt-action".into()));
}

#[test]
fn scala_wildcard_import_keeps_utils_bar() {
    let b = node("b", NodeKind::Class, "B", "B", "main.scala", Language::Scala, 2);
    let bar = member("utils-bar", NodeKind::Method, "bar", "Utils::bar", "utils.scala", Language::Scala);
    assert_eq!(target(Language::Scala, "import Utils._\nclass B {\n  def run() = bar()\n}\n", 3, "bar", EdgeKind::Calls, vec![b, bar], &[]), Some("utils-bar".into()));
}

#[test]
fn scala_without_import_rejects_utils_bar() {
    let b = node("b", NodeKind::Class, "B", "B", "main.scala", Language::Scala, 1);
    let bar = member("utils-bar", NodeKind::Method, "bar", "Utils::bar", "utils.scala", Language::Scala);
    assert_eq!(target(Language::Scala, "class B {\n  def run() = bar()\n}\n", 2, "bar", EdgeKind::Calls, vec![b, bar], &[]), None);
}
