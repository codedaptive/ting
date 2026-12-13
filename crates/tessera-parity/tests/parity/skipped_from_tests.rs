//! Reading a folder's skipped.tsv: absent is empty, rows read as key and reason, a malformed row names the file.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::skipped_from::skipped_from;
use crate::test_dir::TestDir;

fn skipped_from_reads_an_absent_file_as_an_empty_list() {
    let dir = TestDir::new("skipped-from-absent");
    assert_eq!(skipped_from(&dir.path), Ok(BTreeMap::new()));
}

fn skipped_from_reads_each_row_as_key_and_reason() {
    let dir = TestDir::new("skipped-from-rows");
    dir.write(
        "skipped.tsv",
        "# tool\tquery\treason\nnode\tfoo\tnot served\nsearch\tbar.fresh\tno --fresh\n",
    );
    assert_eq!(
        skipped_from(&dir.path),
        Ok(BTreeMap::from([
            (AnswerKey::new("node", "foo"), "not served".to_string()),
            (AnswerKey::new("search", "bar.fresh"), "no --fresh".to_string()),
        ]))
    );
}

fn skipped_from_names_the_file_of_a_malformed_row() {
    let dir = TestDir::new("skipped-from-malformed");
    dir.write("skipped.tsv", "node\tfoo\n");
    let err = skipped_from(&dir.path).unwrap_err();
    let path = dir.path.join("skipped.tsv");
    assert!(err.starts_with(&format!("{}: ", path.display())), "{err}");
}

case_table! {
    skipped_from_reads_an_absent_file_as_an_empty_list,
    skipped_from_reads_each_row_as_key_and_reason,
    skipped_from_names_the_file_of_a_malformed_row,
}
