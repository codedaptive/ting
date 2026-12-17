use resolve_store_parallel::store_writer;
use resolve_test_project::TempProject;

#[test]
fn commit_resolution() {
    let project = TempProject::new("commit", |index| {
        let path = index.join(store_location::DATABASE_FILENAME);
        let writer = store_handle::Store::open_writer(&path).unwrap();
        // Abort at parking, after the edge inserts and pending-row deletion have run.
        rusqlite::Connection::open(path).unwrap().execute_batch(
            "CREATE TRIGGER refuse_parking AFTER UPDATE ON unresolved_refs
             WHEN EXISTS (SELECT 1 FROM edges WHERE line = 3)
             BEGIN SELECT RAISE(ABORT, 'refused resolution'); END;"
        ).unwrap();
        writer
    });
    graph_api::contract::commit_resolution(&project.store, &*store_writer(&project.store).commit);
}
