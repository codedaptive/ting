// codechi:test rit
//! Synthesis shares project configuration across files in one pass.

mod integration {
    use std::cell::Cell;
    use std::collections::BTreeSet;

    use super::super::{jsx::jsx_child_edges, synthesis_inputs, SynthesisGraph};
    use ::resolve_base::context::{MemoryContext, ResolutionContext};
    use ::resolve_base::test_support::node;
    use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};

    #[derive(Default)]
    struct Fixture {
        memory: MemoryContext,
        nodes: Vec<Node>,
        tsconfig_reads: Cell<usize>,
    }

    impl ResolutionContext for Fixture {
        fn get_nodes_in_file(&self, path: &str) -> Vec<Node> { self.memory.get_nodes_in_file(path) }
        fn get_nodes_by_name(&self, name: &str) -> Vec<Node> { self.memory.get_nodes_by_name(name) }
        fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> { self.memory.get_nodes_by_qualified_name(name) }
        fn get_node_by_id(&self, id: &str) -> Option<Node> { self.memory.get_node_by_id(id) }
        fn get_all_files(&self) -> Vec<String> { self.memory.get_all_files() }
        fn is_indexed_file(&self, path: &str) -> bool { self.memory.is_indexed_file(path) }
        fn read_file(&self, path: &str) -> Option<String> {
            if path == "tsconfig.json" { self.tsconfig_reads.set(self.tsconfig_reads.get() + 1); }
            self.memory.read_file(path)
        }
        fn file_exists(&self, path: &str) -> bool { self.memory.file_exists(path) }
        fn is_directory(&self, path: &str) -> bool { self.memory.is_directory(path) }
        fn list_directories(&self, path: &str) -> Vec<String> { self.memory.list_directories(path) }
        fn get_supertype_nodes(&self, id: &str) -> Vec<Node> { self.memory.get_supertype_nodes(id) }
        fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> { self.memory.get_unresolved_supertype_names(id) }
    }

    impl SynthesisGraph for Fixture {
        fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> {
            self.nodes.iter().filter(|n| n.kind == kind).cloned().collect()
        }
        fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> { vec![] }
        fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> { vec![] }
        fn node_by_id(&self, id: &str) -> Option<Node> { self.nodes.iter().find(|n| n.id == id).cloned() }
        fn nodes_by_name(&self, name: &str) -> Vec<Node> { self.nodes.iter().filter(|n| n.name == name).cloned().collect() }
        fn file_languages(&self) -> BTreeSet<Language> { self.nodes.iter().map(|n| n.language).collect() }
    }

    impl Fixture {
        fn add(&mut self, n: Node) {
            self.memory.add_node(n.clone());
            self.nodes.push(n);
        }

        fn file(&mut self, path: &str, text: &str, language: Language) {
            self.memory.add_file(path, text);
            let mut n = node(path, NodeKind::File, path, path, path, language, 1);
            n.end_line = u32::try_from(text.lines().count()).unwrap();
            self.add(n);
        }
    }

    fn fixture(workspace: bool) -> Fixture {
        let mut f = Fixture::default();
        if workspace {
            f.memory.add_disk_file("package.json", r#"{"workspaces":["packages/*"]}"#);
            f.memory.add_disk_file("packages/member/package.json", r#"{"name":"member"}"#);
            f.memory.add_disk_file("tsconfig.json", r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["src/*"]}}}"#);
        }
        let (cards, charts) = if workspace { ("@project/components", "@project/charts") } else { ("./components", "./charts") };
        for (path, parent, name) in [("src/A.tsx", "parent-a", "A"), ("src/B.tsx", "parent-b", "B")] {
            let text = format!("import {{ Card }} from '{cards}';\nconst Chart = lazy(() => import('{charts}'));\nfunction {name}() {{ return <><Card/><Chart/></>; }}");
            f.file(path, &text, Language::Tsx);
            let mut binding = node(&format!("binding-{name}"), NodeKind::Constant, "Chart", "Chart", path, Language::Tsx, 2);
            binding.start_column = 6;
            binding.end_line = 2;
            f.add(binding);
            let mut owner = node(parent, NodeKind::Function, name, name, path, Language::Tsx, 3);
            owner.end_line = 3;
            f.add(owner);
        }
        f.file("src/components/index.ts", "export { default as Card } from './Card';", Language::Typescript);
        f.file("src/components/Card.tsx", "export default function Card() {}", Language::Tsx);
        f.add(node("actual-card", NodeKind::Function, "Card", "Card", "src/components/Card.tsx", Language::Tsx, 1));
        f.file("src/charts/index.ts", "export { default } from './Chart';", Language::Typescript);
        f.file("src/charts/Chart.tsx", "export default function ChartPage() {}", Language::Tsx);
        f.add(node("actual-chart", NodeKind::Function, "ChartPage", "ChartPage", "src/charts/Chart.tsx", Language::Tsx, 1));
        f.file("src/decoy.tsx", "function Card() {}\nfunction ChartPage() {}", Language::Tsx);
        f.add(node("decoy-card", NodeKind::Function, "Card", "Card", "src/decoy.tsx", Language::Tsx, 1));
        f.add(node("decoy-chart", NodeKind::Function, "ChartPage", "ChartPage", "src/decoy.tsx", Language::Tsx, 2));
        f
    }

    fn rendered(f: &Fixture) -> Vec<(String, String, String)> {
        jsx_child_edges(f, f).into_iter().map(|edge| {
            (edge.source, edge.target, edge.metadata.unwrap()["via"].as_str().unwrap().to_string())
        }).collect()
    }

    fn expected_edges() -> Vec<(String, String, String)> {
        [("parent-a", "actual-card", "Card"), ("parent-a", "actual-chart", "Chart"),
         ("parent-b", "actual-card", "Card"), ("parent-b", "actual-chart", "Chart")]
            .into_iter().map(|(a, b, c)| (a.into(), b.into(), c.into())).collect()
    }

    fn expected_inputs() -> Vec<&'static str> {
        vec!["src/A.tsx", "src/charts/index.ts", "src/charts/Chart.tsx",
             "src/components/Card.tsx", "src/components/index.ts", "src/B.tsx"]
    }

    #[test]
    fn zit_jsx_workspace_alias_barrel_and_lazy_targets() {
        assert_eq!(rendered(&fixture(true)), expected_edges());
    }

    #[test]
    fn zit_jsx_no_workspace_relative_barrel_and_lazy_targets() {
        assert_eq!(rendered(&fixture(false)), expected_edges());
    }

    #[test]
    fn zit_inputs_workspace_alias_barrel_and_lazy_modules() {
        assert_eq!(synthesis_inputs(&fixture(true)), expected_inputs());
    }

    #[test]
    fn zit_inputs_no_workspace_relative_barrel_and_lazy_modules() {
        assert_eq!(synthesis_inputs(&fixture(false)), expected_inputs());
    }

    /// Root aliases load once per ProjectConfig; both files exercise lazy and tag imports, so one read proves reuse.
    #[test]
    fn zit_inputs_share_one_config_across_files() {
        let f = fixture(true);
        assert_eq!(synthesis_inputs(&f), expected_inputs());
        assert_eq!(f.tsconfig_reads.get(), 1);
    }

    /// Root aliases load once per ProjectConfig; both files render imported and lazy values, so one read proves reuse.
    #[test]
    fn zit_jsx_share_one_config_across_files() {
        let f = fixture(true);
        assert_eq!(rendered(&f), expected_edges());
        assert_eq!(f.tsconfig_reads.get(), 1);
    }
}
