//! Real extract/resolve/Store configuration reuse, sync refresh, and cold JSX synthesis.
//! Counts are context-read outcomes, never timing measures.

use crate::promoted_rits::fixture;

use std::cell::Cell;
use std::path::PathBuf;

use crate::support::pending_index::PendingIndex;
use ::index_project::sync_project_with_store;
use ::index_types::IndexOptions;
use ::resolve_driver::ReferenceResolver;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_store::StoreContext;
use ::shared_model::{EdgeKind, Node, ReferenceKind};
use ::graph_data::StoreBatch;
use ::watcher_bursts::ChangeSet;
use fixture::Indexed;

/// A transparent observer, not a replacement reader: every answer comes from the real StoreContext.
struct CountedContext<'a> {
    store: StoreContext<'a>,
    root_config_reads: Cell<usize>,
}

impl ResolutionContext for CountedContext<'_> {
    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        self.store.get_nodes_in_file(path)
    }
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.store.get_nodes_by_name(name)
    }
    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.store.get_nodes_by_qualified_name(name)
    }
    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.store.get_node_by_id(id)
    }
    fn get_all_files(&self) -> Vec<String> {
        self.store.get_all_files()
    }
    fn is_indexed_file(&self, path: &str) -> bool {
        self.store.is_indexed_file(path)
    }
    fn read_file(&self, path: &str) -> Option<String> {
        if path == "tsconfig.json" {
            self.root_config_reads.set(self.root_config_reads.get() + 1);
        }
        self.store.read_file(path)
    }
    fn file_exists(&self, path: &str) -> bool {
        self.store.file_exists(path)
    }
    fn is_directory(&self, path: &str) -> bool {
        self.store.is_directory(path)
    }
    fn list_directories(&self, path: &str) -> Vec<String> {
        self.store.list_directories(path)
    }
    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.store.get_supertype_nodes(id)
    }
    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.store.get_unresolved_supertype_names(id)
    }
    fn project_root(&self) -> Option<PathBuf> {
        self.store.project_root()
    }
}

const LOGGER: &str = "export class Logger { info() {} }\n";
const ROOT_PACKAGE: &str =
    r#"{"private":true,"workspaces":["packages/*"],"dependencies":{"pino":"1"}}"#;

fn method_targets(index: &Indexed, file: &str, name: &str) -> Vec<(String, String)> {
    let mut targets: Vec<_> = index
        .outgoing(file, name, EdgeKind::Calls)
        .into_iter()
        .map(|(_, target)| (target.file_path, target.qualified_name))
        .collect();
    targets.sort();
    targets
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_project_config_store_typed_monorepo_calls_share_one_config_per_run", || {
        let mut files = vec![
            ("packages/logging/logger.ts".to_string(), LOGGER.to_string()),
            ("packages/decoy/logger.ts".to_string(), LOGGER.to_string()),
            (
                "types/pino.d.ts".to_string(),
                "declare module 'pino' {\n export class Logger { info(): void; }\n}\n".to_string(),
            ),
        ];
        let mut expected = Vec::new();
        for n in 0..8 {
            for (label, import, target) in [
                ("alias", "@project/logger", "packages/logging/logger.ts"),
                ("ambient", "pino", "types/pino.d.ts"),
            ] {
                let path = format!("src/{label}_{n}.ts");
                files.push((path.clone(), format!("import {{ Logger }} from '{import}';\nexport function run{n}() {{\n const logger = new Logger();\n logger.info();\n}}\n")));
                expected.push((path, target.to_string(), "Logger::info".to_string()));
            }
        }
        expected.sort();
        let borrowed: Vec<_> = files
            .iter()
            .map(|(path, source)| (path.as_str(), source.as_str()))
            .collect();
        let index = PendingIndex::new(&borrowed);
        std::fs::write(index.root.join("package.json"), ROOT_PACKAGE).unwrap();
        std::fs::write(
            index.root.join("packages/logging/package.json"),
            r#"{"name":"logging"}"#,
        )
        .unwrap();
        std::fs::write(
            index.root.join("packages/decoy/package.json"),
            r#"{"name":"decoy"}"#,
        )
        .unwrap();
        std::fs::write(
            index.root.join("tsconfig.json"),
            r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/logging/*"]}}}"#,
        )
        .unwrap();
        let references: Vec<_> = files
            .iter()
            .filter(|(path, _)| path.starts_with("src/"))
            .flat_map(|(path, _)| index.pending_in(path))
            .filter(|reference| {
                reference.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
                    && reference.reference_name == "logger.info"
            })
            .collect();
        assert_eq!(
            references.len(),
            16,
            "all typed calls must really be extracted"
        );
        let context = CountedContext {
            store: StoreContext::new(&index.store, index.root.clone()),
            root_config_reads: Cell::new(0),
        };
        let mut resolver = ReferenceResolver::new(&context);
        for run in 1..=2 {
            if run == 2 {
                resolver.clear_caches();
            }
            let result = resolver.resolve_all(&references);
            assert_eq!(
                (
                    result.stats.total,
                    result.stats.resolved,
                    result.stats.unresolved
                ),
                (16, 16, 0)
            );
            assert_eq!(
                context.root_config_reads.get(),
                run,
                "one root config request per resolver run"
            );
            let edges = resolver.create_edges(&result.resolved);
            assert_eq!(edges.len(), 16);
            for answer in &result.resolved {
                assert_eq!(answer.confidence, 0.9);
                assert_eq!(
                    answer.resolved_by,
                    ::resolve_base_model::types::ResolvedBy::InstanceMethod
                );
            }
            index
                .store
                .write_batch(&StoreBatch {
                    nodes: &[],
                    edges: &edges,
                    references: &[],
                    files: &[],
                })
                .unwrap();
            let source_ids: Vec<_> = references
                .iter()
                .map(|reference| reference.from_node_id.as_str())
                .collect();
            let mut stored: Vec<_> = index
                .store
                .edges_out_of(&source_ids, &[EdgeKind::Calls])
                .unwrap()
                .into_iter()
                .map(|edge| {
                    let source = index.store.node_by_id(&edge.source).unwrap().unwrap();
                    let target = index.store.node_by_id(&edge.target).unwrap().unwrap();
                    (source.file_path, target.file_path, target.qualified_name)
                })
                .collect();
            stored.sort();
            assert_eq!(stored, expected);
        }
    }),
    ("rit_project_config_sync_rebinds_typed_call_after_only_tsconfig_changes", || {
        const SOURCE: &str = "import { Logger } from '@project/logger';\nexport function run() {\n const logger = new Logger();\n logger.info();\n}\n";
        let index = Indexed::new(
            "config-alias-sync",
            &[
                ("package.json", ROOT_PACKAGE),
                ("packages/a/package.json", r#"{"name":"a"}"#),
                ("packages/b/package.json", r#"{"name":"b"}"#),
                ("packages/a/logger.ts", LOGGER),
                ("packages/b/logger.ts", LOGGER),
                (
                    "tsconfig.json",
                    r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/a/*"]}}}"#,
                ),
                ("src/use.ts", SOURCE),
            ],
        );
        assert_eq!(
            method_targets(&index, "src/use.ts", "run"),
            [("packages/a/logger.ts".into(), "Logger::info".into())]
        );
        index.write(
            "tsconfig.json",
            r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/b/*"]}}}"#,
        );
        let mut search = None;
        sync_project_with_store(
            &index.root,
            &index.store,
            &mut search,
            &ChangeSet {
                changed: vec!["tsconfig.json".into()],
                ..ChangeSet::default()
            },
            &IndexOptions {
                threads: 1,
                indexed_at: Some(2_000),
                ..IndexOptions::default()
            },
            &mut |_| {},
            None,
        )
        .unwrap();
        assert_eq!(
            std::fs::read_to_string(index.root.join("src/use.ts")).unwrap(),
            SOURCE
        );
        assert_eq!(
            method_targets(&index, "src/use.ts", "run"),
            [("packages/b/logger.ts".into(), "Logger::info".into())]
        );
    }),
    ("rit_project_config_cold_jsx_synthesis_keeps_alias_barrel_lazy_edges_and_input_rows", || {
        let index = Indexed::new("config-cold-jsx", &[
            ("package.json", ROOT_PACKAGE),
            ("packages/member/package.json", r#"{"name":"member"}"#),
            ("tsconfig.json", r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["src/*"]}}}"#),
            ("src/A.tsx", "import { Card } from '@project/components';\nconst Chart = lazy(() => import('@project/charts'));\nexport function A() { return <><Card/><Chart/></>; }\n"),
            ("src/B.tsx", "import { Card } from '@project/components';\nconst Chart = lazy(() => import('@project/charts'));\nexport function B() { return <><Card/><Chart/></>; }\n"),
            ("src/components/index.ts", "export { default as Card } from './Card';\n"),
            ("src/components/Card.tsx", "export default function Card() {}\n"),
            ("src/charts/index.ts", "export { default } from './Chart';\n"),
            ("src/charts/Chart.tsx", "export default function ChartPage() {}\n"),
            ("src/decoy.tsx", "export function Card() {}\nexport function ChartPage() {}\n"),
        ]);
        let context = StoreContext::new(&index.store, index.root.clone());
        let mut rendered = Vec::new();
        for file in context.get_all_files() {
            for (edge, target) in index.edges(&file, EdgeKind::Calls) {
                if edge
                    .metadata
                    .as_ref()
                    .and_then(|metadata| metadata.get("synthesizedBy"))
                    .and_then(|value| value.as_str())
                    != Some("jsx-render")
                {
                    continue;
                }
                let source = index.store.node_by_id(&edge.source).unwrap().unwrap();
                rendered.push((source.file_path, source.name, target.file_path, target.name));
            }
        }
        rendered.sort();
        assert_eq!(
            rendered,
            [
                (
                    "src/A.tsx".into(),
                    "A".into(),
                    "src/charts/Chart.tsx".into(),
                    "ChartPage".into()
                ),
                (
                    "src/A.tsx".into(),
                    "A".into(),
                    "src/components/Card.tsx".into(),
                    "Card".into()
                ),
                (
                    "src/B.tsx".into(),
                    "B".into(),
                    "src/charts/Chart.tsx".into(),
                    "ChartPage".into()
                ),
                (
                    "src/B.tsx".into(),
                    "B".into(),
                    "src/components/Card.tsx".into(),
                    "Card".into()
                ),
            ]
        );
        let inputs: Vec<_> = context
            .get_all_files()
            .into_iter()
            .filter(|file| index.store.was_synthesis_input(file).unwrap())
            .collect();
        assert_eq!(
            inputs,
            [
                "src/A.tsx",
                "src/B.tsx",
                "src/charts/Chart.tsx",
                "src/charts/index.ts",
                "src/components/Card.tsx",
                "src/components/index.ts"
            ]
        );
    }),
];
