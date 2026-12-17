// codechi:test rit
use super::loaded_page_type::LoadedPage;
use super::value_loader::value_loader;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// 4fdda779 frameworks/react.ts:734-757.

fn loads(source: &str, name: &str) -> Option<LoadedPage> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.tsx", source);
    let mut value = node("v", NodeKind::Constant, name, name, "src/App.tsx", Language::Tsx, 1);
    value.end_line = 1;
    value.start_column = 6;
    value_loader(&value, &ctx)
}

fn page(spec: &str, member: &str) -> Option<LoadedPage> {
    Some(LoadedPage {
        spec: spec.into(),
        member: member.into(),
    })
}

#[test]
fn lazy_import_loads_the_default() {
    assert_eq!(loads("const Chart = lazy(() => import('./Chart'));", "Chart"), page("./Chart", "default"));
}

#[test]
fn then_picks_a_named_export() {
    let source = "const Bar = lazy(() => import('./charts').then((m) => ({ default: m.Bar })));";
    assert_eq!(loads(source, "Bar"), page("./charts", "Bar"));
}

#[test]
fn unread_expression_loader_loads_its_first_import() {
    assert_eq!(loads("const C = lazy(() => load(import('./x')));", "C"), page("./x", "default"));
}

#[test]
fn unread_block_loader_loads_nothing() {
    assert_eq!(loads("const C = lazy(() => { return load(import('./x')); });", "C"), None);
}

#[test]
fn value_that_loads_nothing() {
    assert_eq!(loads("const A = 1;", "A"), None);
}
