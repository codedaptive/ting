// codechi:test rit
use super::wrapped_component::wrapped_component;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

// 4fdda779 frameworks/react.ts:842-858: an inner component qualified under the value, with its name or, when the
// only one, ending where the value ends; with no inner one, the component a wrapper call hands over.

fn value(name: &str, end_line: u32) -> Node {
    let mut v = node("value", NodeKind::Constant, name, name, "src/a.tsx", Language::Tsx, 1);
    v.end_line = end_line;
    v.start_column = 6;
    v
}

fn inner(id: &str, name: &str, qualified: &str, start: u32, end: u32) -> Node {
    let mut n = node(id, NodeKind::Function, name, qualified, "src/a.tsx", Language::Tsx, start);
    n.end_line = end;
    n
}

fn wrapped(source: &str, v: &Node, nodes: Vec<Node>) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.tsx", source);
    for n in nodes {
        ctx.add_node(n);
    }
    wrapped_component(v, &ctx).map(|n| n.id)
}

#[test]
fn inner_function_with_the_value_name() {
    let v = value("Application", 3);
    let held = inner("held", "Application", "Application::Application", 1, 2);
    assert_eq!(wrapped("", &v, vec![held]).as_deref(), Some("held"));
}

#[test]
fn only_inner_function_ending_with_the_value() {
    let v = value("Page", 3);
    let only = inner("only", "Page_", "Page::Page_", 1, 3);
    assert_eq!(wrapped("", &v, vec![only]).as_deref(), Some("only"));
}

#[test]
fn helper_inside_is_never_it() {
    let v = value("Dialog", 5);
    let helper = inner("helper", "load", "Dialog::load", 2, 3);
    assert_eq!(wrapped("const Dialog = withFallback(Inner);", &v, vec![helper]), None);
}

#[test]
fn no_inner_node_reads_the_wrapper_call() {
    let v = value("TableView", 1);
    let target = inner("target", "TableViewInner", "TableViewInner", 3, 5);
    assert_eq!(wrapped("const TableView = observer(TableViewInner);", &v, vec![target]).as_deref(), Some("target"));
}
