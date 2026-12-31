// codechi:test rit
use std::collections::BTreeSet;
use super::imported_tag_modules;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_imported_tag_reads_barrel_and_component_but_not_the_source_file() {
        // 4fdda779 callback-synthesizer.ts:2115-2133
        let mut ctx = MemoryContext::default();
        let source = "import { Card } from './components';\nfunction App() { return <Card/>; }";
        ctx.add_file("src/App.jsx", source);
        ctx.add_file("src/components/index.ts", "export { default as Card } from './Card';");
        ctx.add_file("src/components/Card.tsx", "export default function Card() {}");
        ctx.add_node(node("index", NodeKind::File, "index.ts", "index.ts", "src/components/index.ts", Language::Typescript, 1));
        ctx.add_node(node("card-file", NodeKind::File, "Card.tsx", "Card.tsx", "src/components/Card.tsx", Language::Tsx, 1));
        ctx.add_node(node("card", NodeKind::Function, "Card", "Card", "src/components/Card.tsx", Language::Tsx, 1));
        assert_eq!(imported_tag_modules(&ctx, &ProjectConfig::default(), "src/App.jsx", source), BTreeSet::from([
            "src/components/Card.tsx".to_string(), "src/components/index.ts".to_string(),
        ]));
    }
}
