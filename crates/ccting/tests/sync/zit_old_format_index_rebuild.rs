// codechi:test zit

use ::store::{location::database_path, schema::STORE_KIT_ID, Store};
use serde_json::json;

use crate::builder_per_repo_runners::hold_cold_builds;
use crate::builder_service_support::{in_process_with, EVENT_HANG_GUARD};
use crate::support::{temp_tree, write};

macro_rules! old_format_case {
    ($name:ident, $version:expr) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let folder = tree.root.join("plain");
            write(&folder, "file.rs", "pub fn fixture() {}\n");
            let db = database_path(&folder);
            let store = Store::open_writer(&db).unwrap();
            store.finish_index_job(&Default::default(), &[], 1).unwrap();
            store.close().unwrap();
            let connection = rusqlite::Connection::open(&db).unwrap();
            assert_eq!(connection.execute(
                "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
                rusqlite::params![$version, STORE_KIT_ID],
            ).unwrap(), 1);
            drop(connection);
            let root = folder.to_str().unwrap();
            let mut gate = None;
            let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
                gate = Some(hold_cold_builds(options, &[root.to_owned()]));
            });
            let (starts, releases) = gate.unwrap();
            let first = wire.request("ensure", json!({"projectPath": root}));
            starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
            let answers: Vec<_> = (0..4).map(|_| wire.request("ensure", json!({"projectPath": root}))).collect();
            releases[0].send(()).unwrap();
            assert_eq!(first["result"]["kind"], "building", "rule 56: {first}");
            assert!(answers.iter().all(|answer| answer["result"]["kind"] == "building"), "rule 56: {answers:?}");
            assert!(jobs.wait_ended_ok("cold-build", root), "rule 56: {:?}", jobs.all());
            let lines = jobs.all();
            for kind in ["open", "cold-build"] {
                assert!(lines.iter().filter(|line| line.ends_with(&format!(" job start {kind} {root}"))).count() <= 1, "rule 56: {lines:?}");
            }
            assert!(!lines.iter().any(|line| line.contains("failed: index format version")), "rule 56: {lines:?}");
            let answer = wire.request("ensure", json!({"projectPath": root}));
            assert_eq!(answer["result"]["kind"], "ready", "rule 56: {answer}");
            wire.close();
            serving.join().unwrap();
            let rebuilt = Store::open_reader(&db).unwrap();
            let totals = rebuilt.search_totals(&[]);
            assert!(totals.is_ok(), "rebuilt index has unreadable search counts: {totals:?}");
            let totals = totals.unwrap();
            assert_eq!(totals.documents, u64::try_from(rebuilt.counts().unwrap().nodes).unwrap());
            assert!(totals.tokens > 0);
        }
    };
}
old_format_case!(zit_old_format_index_version_3_is_rebuilt_with_search_counts, 3);
old_format_case!(zit_old_format_index_version_9_is_rebuilt_not_failed_in_a_loop, 9);
old_format_case!(zit_old_format_index_version_10_is_rebuilt_not_failed_in_a_loop, 10);
