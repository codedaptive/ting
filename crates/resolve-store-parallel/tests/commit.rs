use resolve_store_parallel::store_writer;
use resolve_test_project::TempProject;

#[test]
fn commit_resolution() {
    let project = TempProject::new("commit", |index| {
        store::Store::open_writer(&index.join(store::location::DATABASE_FILENAME)).unwrap()
    });
    graph_api::contract::commit_resolution(&project.store, &*store_writer(&project.store).commit);
}
