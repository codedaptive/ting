use ::shared::test_support::TempDir;

/// Makes `tmp` an initialized project: creates its data folder and an empty index database.
pub(crate) fn initialized(tmp: &TempDir) {
    ::store_location::create_directory(&tmp.path).unwrap();
    ::store_handle::Store::open_writer(&::store_location::database_path(&tmp.path)).unwrap().close().unwrap();
}
