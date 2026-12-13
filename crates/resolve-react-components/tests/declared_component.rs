use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use resolve_react_components::declared_component;

#[test]
fn lazy_declaration_resolves_default_export() {
    // 4fdda779 frameworks/react.ts:685-697,747-756
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.tsx", "const Chart = lazy(() => import('./Chart'));");
    ctx.add_file("src/Chart.tsx", "export default function ChartPage() {}");
    let mut declaration = node("chart-binding", NodeKind::Constant, "Chart", "Chart", "src/App.tsx", Language::Tsx, 1);
    declaration.start_column = 6;
    declaration.end_line = 1;
    ctx.add_node(declaration);
    ctx.add_node(node("chart-page", NodeKind::Function, "ChartPage", "ChartPage", "src/Chart.tsx", Language::Tsx, 1));
    let result = declared_component("Chart", "src/App.tsx", &ctx, &ProjectConfig::default()).unwrap();
    assert_eq!(result.declaration.id, "chart-binding");
    assert_eq!(result.component.map(|n| n.id).as_deref(), Some("chart-page"));
}
