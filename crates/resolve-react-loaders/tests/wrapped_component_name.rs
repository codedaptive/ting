use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::node;
use ::shared::{Language, Node, NodeKind};
use resolve_react_loaders::wrapped_component_name;

fn fixture(source: &str) -> (MemoryContext, Node) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.tsx", source);
    let mut wrapper = node("wrapper", NodeKind::Constant, "Wrapper", "Wrapper", "src/App.tsx", Language::Tsx, 1);
    wrapper.start_column = 6;
    wrapper.end_line = 1;
    (ctx, wrapper)
}

#[test]
fn styled_wrapper_names_its_component() {
    // 4fdda779 frameworks/react.ts:889-906
    let (ctx, wrapper) = fixture("const Wrapper = styled(ActionButton)`color: red`;");
    assert_eq!(wrapped_component_name(&wrapper, &ctx).as_deref(), Some("ActionButton"));
}

#[test]
fn memo_wrapper_names_its_component() {
    // 4fdda779 frameworks/react.ts:889-906
    let (ctx, wrapper) = fixture("const Wrapper = memo(Button);");
    assert_eq!(wrapped_component_name(&wrapper, &ctx).as_deref(), Some("Button"));
}

#[test]
fn styled_dom_element_has_no_component_name() {
    // 4fdda779 frameworks/react.ts:895-906
    let (ctx, wrapper) = fixture("const Wrapper = styled('a')`color: red`;");
    assert_eq!(wrapped_component_name(&wrapper, &ctx), None);
}
