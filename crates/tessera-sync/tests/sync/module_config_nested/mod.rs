//! Nested module configs: index + resolve-base's nested config walk + resolver + persisted Store.
//! Sync-only cases add the nested config after the cold build, so cold stamping cannot satisfy them.

mod fixture;

use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;

use ::index_build::index_repo;
use ::index_engine::sync_paths;
use ::index_types::{IndexOptions, ResolutionOutcome};
use index_data::IndexPhase;
use ::index_search::NoSearchSink;
use ::index_sync::SyncResult;
use ::resolve_base_snapshot::MODULE_CONFIG_METADATA_KEY;
use ::shared_model::{Edge, EdgeKind};
use ::watcher_bursts::ChangeSet;
use fixture::Indexed;

const CONFIG: &str = "apps/web/tsconfig.json";
const BASE: &str = "apps/web/base.json";
const ROOT: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@local/*":["fallback/*"]}}}"#;
const NESTED: &str = r#"{"extends":"./base.json"}"#;
const A: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@local/*":["a/*"]}}}"#;
const B: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@local/*":["b/*"]}}}"#;
const STRICT: &str =
    r#"{"compilerOptions":{"baseUrl":".","paths":{"@local/*":["a/*"]},"strict":true}}"#;
const CHOICE: &str = "export function choose() {}\n";
const WEB: &str =
    "import { choose } from '@local/choice';\nexport function web() {\n choose();\n}\n";
const NOTHING: &str = "nothing changed: no file was written or removed and no module config moved";

fn options() -> IndexOptions<'static> {
    IndexOptions {
        threads: 1,
        indexed_at: Some(2_000),
        parallel_resolve: false,
        ..IndexOptions::default()
    }
}

fn indexed(label: &str, nested: bool) -> Indexed {
    let mut files = vec![
        ("tsconfig.json", ROOT),
        ("fallback/choice.ts", CHOICE),
        ("apps/web/a/choice.ts", CHOICE),
        ("apps/web/b/choice.ts", CHOICE),
        ("apps/web/main.ts", WEB),
    ];
    if nested {
        files.extend([(CONFIG, NESTED), (BASE, A)]);
    }
    let index = Indexed::new(label, &files);
    target(
        &index,
        "apps/web/main.ts",
        "web",
        if nested {
            "apps/web/a/choice.ts"
        } else {
            "fallback/choice.ts"
        },
    );
    index
}

fn raw(index: &Indexed) -> String {
    index
        .store
        .metadata(MODULE_CONFIG_METADATA_KEY)
        .unwrap()
        .expect("production snapshot stamp")
}

fn snapshot(index: &Indexed) -> BTreeMap<String, String> {
    serde_json::from_str(&raw(index)).unwrap()
}

fn target(index: &Indexed, file: &str, caller: &str, expected: &str) {
    let edges = index.outgoing(file, caller, EdgeKind::Calls);
    assert_eq!(edges.len(), 1, "{file}: {edges:?}");
    let (edge, node) = &edges[0];
    assert_eq!(
        (node.file_path.as_str(), node.qualified_name.as_str()),
        (expected, "choose")
    );
    let meta = edge.metadata.as_ref().expect("persisted resolver answer");
    assert_eq!(
        meta.get("resolvedBy").and_then(|v| v.as_str()),
        Some("import")
    );
    assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.9));
    assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some("choose"));
}

fn edges(index: &Indexed) -> Vec<Edge> {
    let caller = index.named("apps/web/main.ts", "web");
    let mut edges = index.store.edges_out(&caller.id, &[]).unwrap();
    edges.sort_by(|a, b| {
        (&a.source, &a.target, a.kind.as_str(), a.line, a.column).cmp(&(
            &b.source,
            &b.target,
            b.kind.as_str(),
            b.line,
            b.column,
        ))
    });
    assert!(
        !edges.is_empty(),
        "preservation has a real resolved-edge premise"
    );
    edges
}

mod edits;
use edits::*;

mod snapshots;
mod interrupted;
mod rebuild;

pub(crate) fn cases(cases: &mut crate::Cases) {
    snapshots::cases(cases);
    interrupted::cases(cases);
    rebuild::cases(cases);
}
