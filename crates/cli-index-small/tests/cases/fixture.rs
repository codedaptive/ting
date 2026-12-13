use ::shared::test_support::TempDir;

/// Makes `tmp` an initialized project: creates its data folder and an empty index database.
pub(crate) fn initialized(tmp: &TempDir) {
    ::store::location::create_directory(&tmp.path).unwrap();
    ::store::Store::open_writer(&::store::location::database_path(&tmp.path)).unwrap().close().unwrap();
}
