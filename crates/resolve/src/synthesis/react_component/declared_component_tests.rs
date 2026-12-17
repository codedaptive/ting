// codechi:test rit
use super::declared_component;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_missing_value_returns_none() {
    // 4fdda779 frameworks/react.ts:690-691,728-731
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.tsx", "function Chart() {}");
    ctx.add_node(node("chart", NodeKind::Function, "Chart", "Chart", "src/App.tsx", Language::Tsx, 1));
    assert!(declared_component("Chart", "src/App.tsx", &ctx, &ProjectConfig::default()).is_none());
}

mod integration {
    use super::*;

    #[test]
    fn zit_lazy_declaration_resolves_default_export() {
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

    #[test]
    fn zit_observer_declaration_resolves_inner_function() {
        // 4fdda779 frameworks/react.ts:690-693,842-857
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/Settings.tsx", "const Settings = observer(function Settings() {});");
        let mut declaration = node("settings-binding", NodeKind::Constant, "Settings", "Settings", "src/Settings.tsx", Language::Tsx, 1);
        declaration.start_column = 6;
        declaration.end_line = 1;
        ctx.add_node(declaration);
        let mut inner = node("settings-function", NodeKind::Function, "Settings", "Settings::Settings", "src/Settings.tsx", Language::Tsx, 1);
        inner.end_line = 1;
        ctx.add_node(inner);
        let result = declared_component("Settings", "src/Settings.tsx", &ctx, &ProjectConfig::default()).unwrap();
        assert_eq!(result.declaration.id, "settings-binding");
        assert_eq!(result.component.map(|n| n.id).as_deref(), Some("settings-function"));
    }
}
