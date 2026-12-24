// codechi:test zit
use ::store::{
    location::{database_path, is_initialized_in},
    schema::STORE_KIT_ID,
    Store,
};
use serde_json::json;

use crate::builder_process_support::wait_for;
use crate::builder_service_support::in_process_with;
use crate::support::{temp_tree, write};
use crate::worker_child;

macro_rules! format_rebuild_case {
    ($name:ident, $version:expr) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let folder = tree.root.join("plain");
            write(&folder, "file.rs", "pub fn fixture() {}\n");
            let folder = std::fs::canonicalize(folder).unwrap();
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

            let gate = tree.root.join("gate");
            std::fs::create_dir(&gate).unwrap();
            let root = folder.to_str().unwrap();
            let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
                options.worker = Some(worker_child::command(&gate, ""));
            });
            let first = wire.request("ensure", json!({"projectPath": root}));
            assert_eq!(first["result"]["kind"], "building", "{first}");
            assert!(wait_for(|| gate.join("plain.pid").is_file()), "worker did not reach the build gate");
            let old_file_present = db.is_file();
            let initialized = is_initialized_in(&folder, None);
            let during = wire.request("ensure", json!({"projectPath": root}));
            std::fs::write(gate.join("plain"), "release").unwrap();

            assert!(old_file_present, "old index disappeared while replacement was building");
            assert!(initialized, "root was not initialized while replacement was building");
            assert_eq!(during["result"]["kind"], "building", "{during}");
            assert!(jobs.wait_ended_ok("cold-build", root), "{:?}", jobs.all());
            let ready = wire.request("ensure", json!({"projectPath": root}));
            assert_eq!(ready["result"]["kind"], "ready", "{ready}");
            wire.close();
            serving.join().unwrap();

            let rebuilt = Store::open_reader(&db).unwrap();
            assert!(rebuilt.counts().unwrap().nodes > 0);
            let directories: Vec<_> = std::fs::read_dir(db.parent().unwrap()).unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|path| path.is_dir())
                .collect();
            assert!(directories.is_empty(), "leftover directories: {directories:?}");
        }
    };
}

format_rebuild_case!(zit_older_format_rebuilds_beside_the_live_index, 10);
