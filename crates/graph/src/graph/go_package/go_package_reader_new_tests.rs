// codechi:test zit
//! `GoPackageReader::new` reads nothing until asked.

use std::path::Path;

use crate::graph::go_package::GoPackageReader;

#[test]
fn a_reader_over_a_missing_root_declares_nothing() {
    let reader = GoPackageReader::new(Path::new("/nonexistent-tessera-root"));
    assert_eq!(reader.package_of("main.go"), None);
}
