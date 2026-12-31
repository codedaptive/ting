// codechi:test zut
use super::distinct_files::distinct_files;

fn some(path: &str) -> Option<String> {
    Some(path.to_string())
}

#[test]
fn duplicates_collapse_keeping_first_seen_order() {
    let paths = vec![some("b.rs"), some("a.rs"), some("b.rs"), some("c.rs"), some("a.rs")];
    assert_eq!(distinct_files(paths), vec!["b.rs", "a.rs", "c.rs"]);
}

#[test]
fn none_entries_are_dropped() {
    assert_eq!(distinct_files(vec![None, some("a.rs"), None]), vec!["a.rs"]);
}

#[test]
fn empty_input_gives_empty_output() {
    assert_eq!(distinct_files(Vec::new()), Vec::<String>::new());
}

#[test]
fn order_is_not_sorted() {
    assert_eq!(distinct_files(vec![some("c.rs"), some("a.rs")]), vec!["c.rs", "a.rs"]);
}
