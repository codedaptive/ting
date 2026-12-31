// codechi:test rit
use super::read_block_header;
use super::test_support::*;
use ::extract_base::tree_sitter::WalkSource;

fn header(source: &str) -> Option<(String, Vec<String>)> {
    with_first(source, "block", |block| {
        read_block_header(block, &WalkSource::utf8(source)).map(|h| (h.block_type, h.labels))
    })
}

#[test]
fn the_first_identifier_is_the_type_and_the_quoted_labels_follow() {
    let (block_type, labels) = header("resource \"aws_s3_bucket\" \"b\" {}\n").unwrap();
    assert_eq!(block_type, "resource");
    assert_eq!(labels, ["aws_s3_bucket", "b"]);
}

#[test]
fn unquoted_and_empty_labels_count() {
    assert_eq!(header("blk name \"\" {}\n").unwrap().1, ["name", ""]);
}

#[test]
fn an_unlabelled_block_has_no_labels() {
    let (block_type, labels) = header("locals {\n  a = 1\n}\n").unwrap();
    assert_eq!(block_type, "locals");
    assert!(labels.is_empty());
}
