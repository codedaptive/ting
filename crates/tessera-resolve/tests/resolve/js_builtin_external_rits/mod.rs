//! Real extraction -> resolver driver -> Store outcomes for the JS built-in/external drop.
//! Six cases, fork 4fdda779 src/resolution/index.ts:3743–3771; no fabricated graph or resolver seam.
//! `new Map()` emits Instantiates, not Calls (fork src/extraction/tree-sitter.ts:6733–6740).

use crate::promoted_rits::fixture;

use ::shared_model::{EdgeKind, NodeKind};
use fixture::Indexed;

fn assert_dropped(index: &Indexed, file: &str, caller: &str, name: &str, kind: EdgeKind) {
    let source = index.named(file, caller);
    let failed = index
        .store
        .failed_references_from_nodes(&[source.id.as_str()], &[kind.into()])
        .unwrap();
    let matching: Vec<_> = failed
        .iter()
        .filter(|reference| reference.reference_name == name)
        .collect();
    assert_eq!(
        matching.len(),
        1,
        "the real extracted {name} was parked: {failed:?}"
    );
    assert_eq!(matching[0].file_path.as_deref(), Some(file));
    assert!(
        index
            .store
            .edges_out(&source.id, &[kind])
            .unwrap()
            .is_empty(),
        "{name} must not acquire a project {kind:?} edge"
    );
    assert_eq!(index.store.counts().unwrap().pending_references, 0);
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_console_log_does_not_bind_a_project_log_function", || {
        let file = "src/console.js";
        let index = Indexed::new(
            "js-builtin-console-14265",
            &[(
                file,
                "export function log(value) {}\nexport function run() { console.log(1); }\n",
            )],
        );
        assert_eq!(index.named(file, "log").kind, NodeKind::Function);
        assert_dropped(&index, file, "run", "console.log", EdgeKind::Calls);
    }),
    ("rit_unimported_map_constructor_does_not_bind_a_project_map_class", || {
        let file = "src/map.js";
        let index = Indexed::new(
            "js-builtin-map-14265",
            &[(
                file,
                "export class Map {}\nexport function run() { return new Map(); }\n",
            )],
        );
        assert_eq!(index.named(file, "Map").kind, NodeKind::Class);
        assert_dropped(&index, file, "run", "Map", EdgeKind::Instantiates);
    }),
    ("rit_imported_map_svelte_constructor_keeps_the_projects_binding", || {
        let file = "src/use.js";
        let component_file = "src/Map.svelte";
        let index = Indexed::new(
            "js-builtin-imported-map-14265",
            &[
                (
                    component_file,
                    "<script>export let value = 0;</script>\n<div>{value}</div>\n",
                ),
                (
                    file,
                    "import Map from './Map.svelte';\nexport function run() { return new Map(); }\n",
                ),
            ],
        );
        let target = index.named(component_file, "Map");
        let source = index.named(file, "run");
        let instantiations = index
            .store
            .edges_out(&source.id, &[EdgeKind::Instantiates])
            .unwrap();
        assert_eq!(
            instantiations.len(),
            1,
            "the imported runtime-global name is not dropped: {instantiations:?}"
        );
        assert_eq!(instantiations[0].target, target.id);
        assert_eq!(index.store.counts().unwrap().pending_references, 0);
    }),
    ("rit_react_use_state_does_not_bind_a_project_namesake", || {
        let file = "src/hooks.js";
        let index = Indexed::new(
            "js-builtin-react-hook-14265",
            &[(
                file,
                "export function useState(value) {}\nexport function run() { return useState(0); }\n",
            )],
        );
        assert_eq!(index.named(file, "useState").kind, NodeKind::Function);
        assert_dropped(&index, file, "run", "useState", EdgeKind::Calls);
    }),
    ("rit_extending_runtime_error_does_not_create_a_project_extends_edge", || {
        let file = "src/errors.js";
        let index = Indexed::new(
            "js-builtin-error-extends-14265",
            &[(
                file,
                "export class Error {}\nexport class E extends Error {}\n",
            )],
        );
        assert_eq!(index.named(file, "Error").kind, NodeKind::Class);
        assert_eq!(index.named(file, "E").kind, NodeKind::Class);
        assert_dropped(&index, file, "E", "Error", EdgeKind::Extends);
    }),
    ("rit_user_my_console_method_and_bare_log_still_bind", || {
        let file = "src/user.js";
        let index = Indexed::new(
            "js-builtin-user-control-14265",
            &[(file, "class MyConsole { log() {} }\nconst myConsole = new MyConsole();\nexport function log() {}\nexport function run() { myConsole.log(); log(); }\n")],
        );
        // There are two log declarations; select their literal qualified names instead of relying on name order.
        let nodes = index.store.nodes_by_file(file).unwrap();
        let target = |qualified: &str| {
            let matching: Vec<_> = nodes
                .iter()
                .filter(|node| node.qualified_name == qualified)
                .collect();
            assert_eq!(matching.len(), 1, "one {qualified}: {nodes:?}");
            matching[0].id.clone()
        };
        let mut wanted = vec![target("MyConsole::log"), target("log")];
        let source = index.named(file, "run");
        let mut got: Vec<_> = index
            .store
            .edges_out(&source.id, &[EdgeKind::Calls])
            .unwrap()
            .into_iter()
            .map(|edge| edge.target)
            .collect();
        wanted.sort();
        got.sort();
        assert_eq!(got, wanted);
    }),
];
