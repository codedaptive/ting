// codechi:test zit
use std::fs;

use store::location::{search_delta_path, search_index_file_path};

use crate::done::lineage::storage::search_files_of;
use crate::test_dir::TestDir;

#[test]
fn zut_search_files_of() {
    let root = TestDir::new("lineage-search-files");
    let search = search_index_file_path(&root.path.join("graphs/g.db"));
    assert_eq!(search_files_of(&search), Ok(vec![]));

    root.write("graphs/g.db", "");
    root.write("graphs/other.db", "");
    let delta = search_delta_path(&search);
    fs::write(&delta, "").unwrap();
    fs::write(&search, "").unwrap();
    assert_eq!(search_files_of(&search), Ok(vec![search, delta]));
}
