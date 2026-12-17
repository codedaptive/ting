// codechi:test rit
use super::declared_value::declared_value;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// 4fdda779 frameworks/react.ts:728-732: the `constant` or `variable` named `name` whose qualified name is the name.

fn ctx() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("fn", NodeKind::Function, "Chart", "Chart", "src/App.tsx", Language::Tsx, 1));
    ctx.add_node(node("inner", NodeKind::Constant, "Chart", "App::Chart", "src/App.tsx", Language::Tsx, 3));
    ctx.add_node(node("module", NodeKind::Variable, "Chart", "Chart", "src/App.tsx", Language::Tsx, 9));
    ctx
}

#[test]
fn module_level_value_is_found() {
    let found = declared_value("Chart", "src/App.tsx", &ctx());
    assert_eq!(found.map(|n| n.id).as_deref(), Some("module"));
}

#[test]
fn other_file_or_name_finds_nothing() {
    assert_eq!(declared_value("Chart", "src/Other.tsx", &ctx()), None);
    assert_eq!(declared_value("Table", "src/App.tsx", &ctx()), None);
}
