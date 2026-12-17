// codechi:test rit
use super::handed_component::handed_component;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

// 4fdda779 frameworks/react.ts:873-886: the PascalCase component, function or class of the value's file a wrapper
// call hands over, by name and qualified name.

fn handed(source: &str, name: &str, others: Vec<Node>) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.tsx", source);
    for other in others {
        ctx.add_node(other);
    }
    let mut value = node("v", NodeKind::Constant, name, name, "src/a.tsx", Language::Tsx, 1);
    value.end_line = 1;
    value.start_column = 6;
    let nodes = ctx.get_nodes_in_file("src/a.tsx");
    handed_component(&value, &ctx, &nodes).map(|n| n.id)
}

fn function(id: &str, name: &str, qualified: &str) -> Node {
    node(id, NodeKind::Function, name, qualified, "src/a.tsx", Language::Tsx, 3)
}

#[test]
fn wrapped_component_of_the_file() {
    let inner = function("inner", "TableViewInner", "TableViewInner");
    assert_eq!(handed("const TableView = observer(TableViewInner);", "TableView", vec![inner]).as_deref(), Some("inner"));
}

#[test]
fn nested_function_of_that_name_is_not_it() {
    let nested = function("nested", "TableViewInner", "Other::TableViewInner");
    assert_eq!(handed("const TableView = observer(TableViewInner);", "TableView", vec![nested]), None);
}

#[test]
fn own_name_or_lower_case_hands_nothing() {
    let card = function("card", "Card", "Card");
    assert_eq!(handed("const Card = memo(Card);", "Card", vec![card]), None);
    let inner = function("inner", "inner", "inner");
    assert_eq!(handed("const T = observer(inner);", "T", vec![inner]), None);
}
