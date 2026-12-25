// codechi:test zut
use super::database_open_error;
use ::store::StoreError;
use std::path::Path;

#[test]
fn database_open_error_names_the_file_and_the_reason() {
    let err = StoreError::NotInRegistry { what: "graph 7".into() };
    assert_eq!(
        database_open_error(Path::new("/p/.ccting/ccting.db"), &err),
        "Could not open the Ting database at /p/.ccting/ccting.db: the graph registry records no graph 7."
    );
}
