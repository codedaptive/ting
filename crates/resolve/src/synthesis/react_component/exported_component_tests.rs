// codechi:test rit
use super::exported_component;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

mod integration {
    use super::*;

    #[test]
    fn zit_default_export_resolves_local_function() {
        // 4fdda779 frameworks/react.ts:524-526,553-560
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/Page.tsx", "function Page() {}\nexport default Page;");
        ctx.add_node(node("page", NodeKind::Function, "Page", "Page", "src/Page.tsx", Language::Tsx, 1));
        assert_eq!(exported_component("src/Page.tsx", "default", &ctx, &ProjectConfig::default(), &BTreeSet::new(), None).as_deref(), Some("page"));
    }

    #[test]
    fn zit_named_reexport_of_default_traverses_index_and_records_reads() {
        // 4fdda779 frameworks/react.ts:524-535,545-551,591-594
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/index.ts", "export { default as Card } from './Card';");
        ctx.add_file("src/Card.tsx", "export default function Card() {}");
        ctx.add_node(node("card", NodeKind::Function, "Card", "Card", "src/Card.tsx", Language::Tsx, 1));
        let mut reads = BTreeSet::new();
        assert_eq!(exported_component("src/index.ts", "Card", &ctx, &ProjectConfig::default(), &BTreeSet::new(), Some(&mut reads)).as_deref(), Some("card"));
        assert_eq!(reads, BTreeSet::from(["src/Card.tsx".to_string(), "src/index.ts".to_string()]));
    }

    #[test]
    fn zit_default_observer_export_resolves_local_function() {
        // 4fdda779 frameworks/react.ts:623-635,647-664
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/Login.tsx", "function Login() {}\nexport default observer(Login);");
        ctx.add_node(node("login", NodeKind::Function, "Login", "Login", "src/Login.tsx", Language::Tsx, 1));
        assert_eq!(exported_component("src/Login.tsx", "default", &ctx, &ProjectConfig::default(), &BTreeSet::new(), None).as_deref(), Some("login"));
    }

    #[test]
    fn zit_exported_constant_holding_another_component_resolves_that_component() {
        // 4fdda779 frameworks/react.ts:562-572,860-870
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/Avatar.tsx", "const Avatar = AvatarWithHoverCard;\nexport { Avatar };\nfunction AvatarWithHoverCard() {}");
        let mut value = node("avatar", NodeKind::Constant, "Avatar", "Avatar", "src/Avatar.tsx", Language::Tsx, 1);
        value.start_column = 6;
        value.end_line = 1;
        ctx.add_node(value);
        ctx.add_node(node("actual", NodeKind::Function, "AvatarWithHoverCard", "AvatarWithHoverCard", "src/Avatar.tsx", Language::Tsx, 3));
        assert_eq!(exported_component("src/Avatar.tsx", "Avatar", &ctx, &ProjectConfig::default(), &BTreeSet::new(), None).as_deref(), Some("actual"));
    }

    #[test]
    fn zit_wrapper_of_import_is_not_an_export_of_that_binding() {
        // 4fdda779 frameworks/react.ts:581-587
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/Protected.tsx", "import Page from './Page';\nexport default withAuth(Page);");
        ctx.add_file("src/Page.tsx", "export default function Page() {}");
        ctx.add_node(node("page", NodeKind::Function, "Page", "Page", "src/Page.tsx", Language::Tsx, 1));
        assert_eq!(exported_component("src/Protected.tsx", "default", &ctx, &ProjectConfig::default(), &BTreeSet::new(), None), None);
    }
}
