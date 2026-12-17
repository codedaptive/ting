//! Cold index -> resolve-base config snapshot -> real sync -> Store, cases 1 and 3–5.

use std::collections::BTreeMap;

use super::{fixture::Indexed, symbol};
use ::index_project::sync_project_with_store;
use ::index_types::{IndexOptions, ResolutionOutcome};
use ::index_sync::SyncResult;
use ::resolve_base_snapshot::MODULE_CONFIG_METADATA_KEY;
use ::shared_model::{Edge, EdgeKind};
use ::watcher_bursts::ChangeSet;

const ROOT: &str = r#"{"extends":"./tsconfig.base.json"}"#;
const BASE_A: &str =
    r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/a/*"]}}}"#;
const BASE_A_STRICT: &str =
    r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/a/*"]},"strict":true}}"#;
const BASE_B: &str =
    r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/b/*"]}}}"#;
const OUTSIDE_A: &str =
    r#"{"compilerOptions":{"baseUrl":"../repo","paths":{"@project/*":["packages/a/*"]}}}"#;
const OUTSIDE_B: &str =
    r#"{"compilerOptions":{"baseUrl":"../repo","paths":{"@project/*":["packages/b/*"]}}}"#;
const LOGGER: &str = "export class Logger { info() {} }\n";
const CALLER: &str = "import { Logger } from '@project/logger';\nexport function run() {\n const logger = new Logger();\n logger.info();\n}\n";
const NOTHING_CHANGED: &str =
    "nothing changed: no file was written or removed and no module config moved";

fn indexed(label: &str, outside: bool) -> Indexed {
    let (root, base, text) = if outside {
        (
            r#"{"extends":"../shared/base.json"}"#,
            "../shared/base.json",
            OUTSIDE_A,
        )
    } else {
        (ROOT, "tsconfig.base.json", BASE_A)
    };
    Indexed::new(
        label,
        &[
            (
                "package.json",
                r#"{"private":true,"workspaces":["packages/*"]}"#,
            ),
            ("packages/a/package.json", r#"{"name":"a"}"#),
            ("packages/b/package.json", r#"{"name":"b"}"#),
            ("packages/a/logger.ts", LOGGER),
            ("packages/b/logger.ts", LOGGER),
            ("src/use.ts", CALLER),
            ("src/use.js", CALLER),
            ("tsconfig.json", root),
            (base, text),
        ],
    )
}

fn snapshot(index: &Indexed) -> BTreeMap<String, String> {
    let raw = index
        .store
        .metadata(MODULE_CONFIG_METADATA_KEY)
        .unwrap()
        .expect("production snapshot stamp");
    serde_json::from_str(&raw).expect("snapshot is a JSON object of string entries")
}

fn assert_digest(value: &str) {
    assert_eq!(value.len(), 16);
    assert!(value.bytes().all(|byte| byte.is_ascii_hexdigit()));
}

fn callers(index: &Indexed) -> Vec<Edge> {
    let ids: Vec<_> = ["src/use.ts", "src/use.js"]
        .into_iter()
        .map(|file| symbol(index, file, "run").id)
        .collect();
    let borrowed: Vec<_> = ids.iter().map(String::as_str).collect();
    let mut edges = index.store.edges_out_of(&borrowed, &[]).unwrap();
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
        "real caller edges exist before checking preservation"
    );
    edges
}

fn assert_targets(index: &Indexed, target: &str) {
    for file in ["src/use.ts", "src/use.js"] {
        let caller = symbol(index, file, "run");
        let edges = index
            .store
            .edges_out(&caller.id, &[EdgeKind::Calls])
            .unwrap();
        let targets: Vec<_> = edges
            .iter()
            .map(|edge| index.store.node_by_id(&edge.target).unwrap().unwrap())
            .filter(|node| node.name == "info")
            .map(|node| (node.file_path, node.qualified_name))
            .collect();
        assert_eq!(
            targets,
            [(target.to_string(), "Logger::info".into())],
            "{file}"
        );
        assert_eq!(
            std::fs::read_to_string(index.root.join(file)).unwrap(),
            CALLER
        );
    }
}

fn sync(index: &Indexed, changed: &str) -> SyncResult {
    let result = sync_project_with_store(
        &index.root,
        &index.store,
        &mut None,
        &ChangeSet {
            changed: vec![changed.into()],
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
    assert!(result.success, "{result:?}");
    assert!(!result.cancelled);
    assert!(result.failed.is_empty(), "{result:?}");
    assert!(
        result.added.is_empty() && result.modified.is_empty() && result.removed.is_empty(),
        "config-only sync must not re-extract caller source: {result:?}"
    );
    assert_eq!(result.extraction.files_indexed, 0);
    result
}

fn assert_not_reopened(result: &SyncResult) {
    assert_eq!(
        result.extraction.resolution,
        ResolutionOutcome::NotRun {
            reason: NOTHING_CHANGED.into()
        }
    );
    assert_eq!(result.references_resurrected, 0);
    assert_eq!(result.edges_reattached, 0);
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_cold_index_stamps_both_extended_configs_and_an_absent_jsconfig", || {
        let index = indexed("config-snapshot-cold-14043", false);
        assert_targets(&index, "packages/a/logger.ts");
        let entries = snapshot(&index);
        assert_eq!(
            entries.keys().map(String::as_str).collect::<Vec<_>>(),
            [
                "Cargo.toml",
                "build/compile_commands.json",
                "cmake-build-debug/compile_commands.json",
                "cmake-build-release/compile_commands.json",
                "compile_commands.json",
                "go.mod",
                "jsconfig.json",
                "out/compile_commands.json",
                "tsconfig.base.json",
                "tsconfig.json",
            ]
        );
        assert_eq!(entries["jsconfig.json"], "absent");
        assert_digest(&entries["tsconfig.json"]);
        assert_digest(&entries["tsconfig.base.json"]);
    }),
    ("rit_strict_only_config_edit_does_not_reopen_or_change_stored_caller_edges", || {
        let index = indexed("config-strict-only-14043", false);
        assert_targets(&index, "packages/a/logger.ts");
        assert_eq!(index.store.counts().unwrap().pending_references, 0);
        let before_snapshot = snapshot(&index);
        let before_edges = callers(&index);
        index.write("tsconfig.base.json", BASE_A_STRICT);
        assert_ne!(BASE_A, BASE_A_STRICT);
        let result = sync(&index, "tsconfig.base.json");
        assert_not_reopened(&result);
        assert_eq!(snapshot(&index), before_snapshot);
        assert_eq!(callers(&index), before_edges);
        assert_targets(&index, "packages/a/logger.ts");
        assert_eq!(index.store.counts().unwrap().pending_references, 0);
    }),
    ("rit_outside_root_extends_paths_edit_rebinds_unchanged_ts_and_js_callers", || {
        // Indexed owns the parent TempDir; ../shared is outside the repo, but still inside this fixture's directory.
        let index = indexed("config-outside-base-14043", true);
        assert_targets(&index, "packages/a/logger.ts");
        let before = snapshot(&index);
        assert_digest(&before["../shared/base.json"]);
        index.write("../shared/base.json", OUTSIDE_B);
        let result = sync(&index, "../shared/base.json");
        let ResolutionOutcome::Ran(resolution) = result.extraction.resolution else {
            panic!("outside-root config change must run resolution: {result:?}");
        };
        assert!(resolution.stats.resolved > 0);
        assert_targets(&index, "packages/b/logger.ts");
        let after = snapshot(&index);
        assert_ne!(after["../shared/base.json"], before["../shared/base.json"]);
        assert_eq!(after["tsconfig.json"], before["tsconfig.json"]);
        assert_eq!(after["jsconfig.json"], "absent");
    }),
    ("rit_legacy_index_first_sync_stamps_the_new_snapshot_without_reopening", || {
        let index = indexed("config-legacy-stamp-14043", false);
        assert_targets(&index, "packages/a/logger.ts");
        assert_eq!(index.store.counts().unwrap().pending_references, 0);
        let old_snapshot = snapshot(&index);
        let old_edges = callers(&index);
        // Fixture migration setup only: preserve every extracted graph row and omit exactly the not-yet-existing key.
        // Store has no public delete-metadata operation; SQL uses its public path and the existing rusqlite dependency.
        let database = rusqlite::Connection::open(index.store.path()).unwrap();
        assert_eq!(
            database
                .execute(
                    "DELETE FROM project_metadata WHERE key = ?1",
                    [MODULE_CONFIG_METADATA_KEY]
                )
                .unwrap(),
            1
        );
        drop(database);
        assert_eq!(
            index.store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap(),
            None
        );
        index.write("tsconfig.base.json", BASE_B);
        let result = sync(&index, "tsconfig.base.json");
        assert_not_reopened(&result);
        let stamped = snapshot(&index);
        assert_digest(&stamped["tsconfig.base.json"]);
        assert_ne!(
            stamped["tsconfig.base.json"],
            old_snapshot["tsconfig.base.json"]
        );
        assert_eq!(stamped["tsconfig.json"], old_snapshot["tsconfig.json"]);
        assert_eq!(stamped["jsconfig.json"], "absent");
        assert_eq!(callers(&index), old_edges);
        assert_targets(&index, "packages/a/logger.ts");
        assert_eq!(index.store.counts().unwrap().pending_references, 0);
    }),
];
