// codechi:test zit
use std::collections::HashMap;

use super::index_test_support::{store_in, write};
use super::with_bundle_batch::with_bundle_batch;
use super::{extract_one, FileBundle};

fn bundles(names: &[&str]) -> Vec<FileBundle> {
    let (dir, _store) = store_in(&format!("with-bundle-batch-{}", names.join("-")));
    names
        .iter()
        .map(|name| {
            let rel = format!("{name}.rs");
            write(&dir, &rel, &format!("fn {name}() {{ other(); }}\n"));
            extract_one(&dir, &rel, &HashMap::new(), 1, &[])
        })
        .collect()
}

#[test]
fn one_bundle_is_lent_from_its_own_rows() {
    let one = bundles(&["a"]);
    let lent = with_bundle_batch(&one, |batch| {
        (batch.nodes.as_ptr(), batch.references.as_ptr(), batch.files.len())
    });
    assert_eq!(lent, (one[0].nodes.as_ptr(), one[0].references.as_ptr(), 1));
}

#[test]
fn several_bundles_are_gathered_in_order_and_one_without_a_record_adds_no_file() {
    let mut many = bundles(&["a", "b"]);
    many[1].record = None;
    let (nodes, references, files) = with_bundle_batch(&many, |batch| {
        let ids: Vec<String> = batch.nodes.iter().map(|n| n.id.clone()).collect();
        let refs: Vec<String> = batch.references.iter().map(|r| r.from_node_id.clone()).collect();
        (ids, refs, batch.files.iter().map(|f| f.path.clone()).collect::<Vec<_>>())
    });
    let expected: Vec<String> = many.iter().flat_map(|b| b.nodes.iter().map(|n| n.id.clone())).collect();
    assert_eq!(nodes, expected);
    assert_eq!(references.len(), many[0].references.len() + many[1].references.len());
    assert_eq!(files, ["a.rs"]);
}

#[test]
fn nothing_gives_an_empty_batch() {
    let empty = with_bundle_batch(&[], |batch| batch.nodes.len() + batch.edges.len() + batch.files.len());
    assert_eq!(empty, 0);
}
