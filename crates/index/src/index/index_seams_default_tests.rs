// codechi:test zit
use std::path::Path;
use std::time::Duration;

use super::index_seams::IndexSeams;

#[test]
fn a_file_that_cannot_be_read_gets_the_ten_second_budget() {
    let seams = IndexSeams::default();
    assert_eq!((seams.budget)(Path::new("/nowhere"), "src/gone.rs"), Some(Duration::from_secs(10)));
}
