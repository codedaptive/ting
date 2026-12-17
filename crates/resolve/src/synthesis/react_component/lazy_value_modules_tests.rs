// codechi:test rit
use super::lazy_value_modules;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_lazy_import_records_module_and_forwarded_barrel_target_in_order() {
        // 4fdda779 frameworks/react.ts:710-725,485-490,545-551
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/App.tsx", "const Chart = lazy(() => import('./charts'));");
        ctx.add_file("src/charts/index.ts", "export { default } from './Chart';");
        ctx.add_file("src/charts/Chart.tsx", "export default function ChartPage() {}");
        let mut declaration = node("chart-binding", NodeKind::Constant, "Chart", "Chart", "src/App.tsx", Language::Tsx, 1);
        declaration.start_column = 6;
        declaration.end_line = 1;
        ctx.add_node(declaration);
        ctx.add_node(node("chart-page", NodeKind::Function, "ChartPage", "ChartPage", "src/charts/Chart.tsx", Language::Tsx, 1));
        assert_eq!(lazy_value_modules("src/App.tsx", &ctx, &ProjectConfig::default()), vec!["src/charts/index.ts", "src/charts/Chart.tsx"]);
    }
}
