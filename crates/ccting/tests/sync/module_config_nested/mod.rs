// codechi:test rit
//! Nested module configs: index + resolve-base's nested config walk + resolver + persisted Store.
//! Sync-only cases add the nested config after the cold build, so cold stamping cannot satisfy them.

#[rustfmt::skip]
#[path = "../../resolve/promoted_rits/fixture.rs"]
mod fixture;

use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;

use ::index::{
    index_repo, sync_paths, IndexOptions, IndexPhase, NoSearchSink, ResolutionOutcome, SyncResult,
};
use ::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY;
use ::shared::{Edge, EdgeKind};
use ::watcher::ChangeSet;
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

fn sync(index: &Indexed, paths: &[&str]) -> SyncResult {
    let changes = ChangeSet {
        changed: paths.iter().map(|s| (*s).into()).collect(),
        ..ChangeSet::default()
    };
    let result = sync_paths(
        &index.root,
        &index.store,
        &changes,
        &options(),
        None,
        &mut NoSearchSink,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert!(
        result.success && !result.cancelled && result.failed.is_empty(),
        "{result:?}"
    );
    assert_eq!(index.store.counts().unwrap().pending_references, 0);
    result
}

fn not_reopened(result: &SyncResult) {
    assert_eq!(
        result.extraction.resolution,
        ResolutionOutcome::NotRun {
            reason: NOTHING.into()
        }
    );
    assert_eq!(result.references_resurrected, 0);
    assert_eq!(result.edges_reattached, 0);
    assert_eq!(result.extraction.files_indexed, 0);
}

fn add_nested(index: &Indexed) {
    assert!(
        !snapshot(index).contains_key(CONFIG),
        "cold build did not already stamp this key"
    );
    index.write(CONFIG, NESTED);
    index.write(BASE, A);
}

fn resolved_after_cold(label: &str) -> Indexed {
    let index = indexed(label, false);
    add_nested(&index);
    index.write(
        "apps/web/main.ts",
        &format!("{WEB}// force importer resolution after adding the config\n"),
    );
    let result = sync(&index, &[CONFIG, BASE, "apps/web/main.ts"]);
    assert_eq!(result.modified, ["apps/web/main.ts"]);
    assert!(
        matches!(result.extraction.resolution, ResolutionOutcome::Ran(ref run) if run.stats.resolved > 0),
        "{result:?}"
    );
    target(&index, "apps/web/main.ts", "web", "apps/web/a/choice.ts");
    let entries = snapshot(&index);
    for key in [CONFIG, BASE] {
        assert_ne!(entries.get(key).map(String::as_str), Some("absent"));
        assert_eq!(entries.get(key).expect("post-sync nested key").len(), 16);
    }
    index
}

#[test]
fn rit_cold_index_resolver_stamps_nested_extends_and_first_sync_reopens_nothing() {
    let index = indexed("nested-cold-14292", true);
    let before = raw(&index);
    let entries = snapshot(&index);
    for key in [CONFIG, BASE] {
        assert_eq!(
            entries
                .get(key)
                .expect("cold build stamps the nested alias walk")
                .len(),
            16
        );
    }
    let before_edges = edges(&index);
    not_reopened(&sync(&index, &[]));
    assert_eq!(raw(&index), before);
    assert_eq!(edges(&index), before_edges);
}

#[test]
fn rit_sync_resolver_adds_nested_snapshot_keys_that_the_cold_index_never_saw() {
    let index = resolved_after_cold("nested-post-sync-14292");
    let before = raw(&index);
    let before_edges = edges(&index);
    not_reopened(&sync(&index, &[]));
    assert_eq!(raw(&index), before);
    assert_eq!(edges(&index), before_edges);
}

#[test]
fn rit_nested_paths_edit_reopens_the_language_and_rebinds_the_unchanged_importer() {
    let index = resolved_after_cold("nested-paths-14292");
    let source = std::fs::read_to_string(index.root.join("apps/web/main.ts")).unwrap();
    let before = snapshot(&index);
    index.write(BASE, B);
    let result = sync(&index, &[BASE]);
    assert!(
        result.added.is_empty() && result.modified.is_empty() && result.removed.is_empty(),
        "{result:?}"
    );
    assert_eq!(result.extraction.files_indexed, 0);
    assert!(
        matches!(result.extraction.resolution, ResolutionOutcome::Ran(ref run) if run.stats.resolved > 0),
        "{result:?}"
    );
    target(&index, "apps/web/main.ts", "web", "apps/web/b/choice.ts");
    assert_eq!(
        std::fs::read_to_string(index.root.join("apps/web/main.ts")).unwrap(),
        source
    );
    assert_ne!(snapshot(&index)[BASE], before[BASE]);
    assert_eq!(snapshot(&index)[CONFIG], before[CONFIG]);
}

#[test]
fn rit_nested_strict_edit_preserves_the_snapshot_and_real_resolved_edges() {
    let index = resolved_after_cold("nested-strict-14292");
    let before = raw(&index);
    let before_edges = edges(&index);
    index.write(BASE, STRICT);
    not_reopened(&sync(&index, &[BASE]));
    assert_eq!(raw(&index), before);
    assert_eq!(edges(&index), before_edges);
    target(&index, "apps/web/main.ts", "web", "apps/web/a/choice.ts");
}

#[test]
fn rit_new_admin_jsconfig_is_post_stamped_without_reopening_existing_web_edges() {
    let index = resolved_after_cold("nested-admin-14292");
    let before_edges = edges(&index);
    assert!(!snapshot(&index).contains_key("apps/admin/jsconfig.json"));
    // Reuse an existing declaration: adding another `choose` would independently exercise symbol-name rebind.
    index.write(
        "apps/admin/jsconfig.json",
        r#"{"compilerOptions":{"baseUrl":".","paths":{"@local/*":["../web/b/*"]}}}"#,
    );
    index.write(
        "apps/admin/main.js",
        "import { choose } from '@local/choice';\nexport function admin() {\n choose();\n}\n",
    );
    let result = sync(&index, &["apps/admin/jsconfig.json", "apps/admin/main.js"]);
    assert_eq!(
        result.references_resurrected, 0,
        "a new config is not a pre-resolution language change: {result:?}"
    );
    assert_eq!(result.edges_reattached, 0);
    assert_eq!(edges(&index), before_edges);
    target(
        &index,
        "apps/admin/main.js",
        "admin",
        "apps/web/b/choice.ts",
    );
    assert_eq!(
        snapshot(&index)
            .get("apps/admin/jsconfig.json")
            .expect("new nested jsconfig stamped")
            .len(),
        16
    );
}

#[test]
fn rit_cancelled_sync_does_not_spend_a_new_nested_config_snapshot() {
    let index = indexed("nested-cancel-14292", false);
    let before = raw(&index);
    add_nested(&index);
    let cancel = AtomicBool::new(true);
    let changes = ChangeSet {
        changed: vec![CONFIG.into(), BASE.into()],
        ..ChangeSet::default()
    };
    let result = sync_paths(
        &index.root,
        &index.store,
        &changes,
        &options(),
        None,
        &mut NoSearchSink,
        &mut |_| {},
        Some(&cancel),
    )
    .unwrap();
    assert!(result.cancelled && !result.success, "{result:?}");
    assert!(matches!(
        result.extraction.resolution,
        ResolutionOutcome::NotRun { .. }
    ));
    assert_eq!(raw(&index), before);
    target(&index, "apps/web/main.ts", "web", "fallback/choice.ts");
}

#[test]
fn rit_resolution_off_sync_does_not_spend_a_new_nested_config_snapshot() {
    let index = indexed("nested-off-14292", false);
    let before = raw(&index);
    add_nested(&index);
    let changes = ChangeSet {
        changed: vec![CONFIG.into(), BASE.into()],
        ..ChangeSet::default()
    };
    let options = IndexOptions {
        resolve: false,
        ..options()
    };
    let result = sync_paths(
        &index.root,
        &index.store,
        &changes,
        &options,
        None,
        &mut NoSearchSink,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    assert!(matches!(
        result.extraction.resolution,
        ResolutionOutcome::NotRun { .. }
    ));
    assert_eq!(raw(&index), before);
    target(&index, "apps/web/main.ts", "web", "fallback/choice.ts");
}

#[test]
fn rit_failed_real_resolution_does_not_post_stamp_the_new_nested_config() {
    let index = indexed("nested-failure-14292", false);
    let before = raw(&index);
    add_nested(&index);
    index.write(
        "apps/web/main.ts",
        &format!("{WEB}// force a real resolution write\n"),
    );
    // Fault only this fixture's actual SQLite persistence at the public resolving boundary. No graph rows are invented.
    let db = rusqlite::Connection::open(index.store.path()).unwrap();
    let mut injected = false;
    let mut progress = |p: &::index::IndexProgress| {
        if p.phase == IndexPhase::Resolving && !injected {
            db.execute_batch("CREATE TRIGGER rit_reject_nested_call BEFORE INSERT ON edges WHEN NEW.kind = 'calls' BEGIN SELECT RAISE(ABORT, 'rit nested resolution refused'); END;").unwrap();
            injected = true;
        }
    };
    let changes = ChangeSet {
        changed: vec![CONFIG.into(), BASE.into(), "apps/web/main.ts".into()],
        ..ChangeSet::default()
    };
    let result = sync_paths(
        &index.root,
        &index.store,
        &changes,
        &options(),
        None,
        &mut NoSearchSink,
        &mut progress,
        None,
    )
    .unwrap();
    assert!(injected, "failure reached actual resolver persistence");
    assert!(!result.cancelled && !result.success, "{result:?}");
    assert!(
        matches!(result.extraction.resolution, ResolutionOutcome::Failed { ref error } if error.contains("rit nested resolution refused")),
        "{result:?}"
    );
    assert_eq!(raw(&index), before);
    assert!(
        index.store.counts().unwrap().pending_references > 0,
        "failed real references remain retryable"
    );
}

#[test]
fn rit_rebuild_retains_a_deleted_nested_config_key_as_absent() {
    let index = indexed("nested-deleted-rebuild-14292", true);
    assert_eq!(
        snapshot(&index)
            .get(CONFIG)
            .expect("present before deletion")
            .len(),
        16
    );
    std::fs::remove_file(index.root.join(CONFIG)).unwrap();
    let result = index_repo(
        &index.root,
        &index.store,
        &options(),
        &mut NoSearchSink,
        &mut |_| {},
        None,
    )
    .unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    assert_eq!(result.files_errored, 0);
    assert_eq!(
        snapshot(&index).get(CONFIG).map(String::as_str),
        Some("absent")
    );
    // index_repo builds over the existing Store without deleting its old graph rows (its public contract).
    // The old A edge therefore remains; this build must also persist the newly resolved root-fallback edge.
    let calls = index.outgoing("apps/web/main.ts", "web", EdgeKind::Calls);
    let mut targets: Vec<_> = calls
        .iter()
        .map(|(_, node)| (node.file_path.as_str(), node.qualified_name.as_str()))
        .collect();
    targets.sort();
    assert_eq!(
        targets,
        [
            ("apps/web/a/choice.ts", "choose"),
            ("fallback/choice.ts", "choose")
        ]
    );
    let (edge, _) = calls
        .iter()
        .find(|(_, node)| node.file_path == "fallback/choice.ts")
        .expect("the rebuild resolved the new root alias");
    let meta = edge.metadata.as_ref().expect("persisted rebuild answer");
    assert_eq!(
        meta.get("resolvedBy").and_then(|v| v.as_str()),
        Some("import")
    );
    assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.9));
    assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some("choose"));
    assert_eq!(index.store.counts().unwrap().pending_references, 0);
}
