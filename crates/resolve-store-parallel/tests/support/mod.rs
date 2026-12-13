use resolve_test_project::TempProject;

/// Open the SQLite index used to exercise independent worker connections.
pub fn project(size: u32) -> TempProject<store::Store> {
    resolve_test_project::call_project(size, |index| {
        store::Store::open_writer(&index.join(store::location::DATABASE_FILENAME)).unwrap()
    }, graph_api::FileWrites::write_batch)
}
