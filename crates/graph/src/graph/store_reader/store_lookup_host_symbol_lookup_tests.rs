// codechi:test rit
//! `SymbolLookupHost` for `StoreLookupHost`: names from the store, the search on the sidecar (or without one), and
//! the generated-file test from the store's flags and the naming convention.

use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::graph::symbol_lookup::SymbolLookupHost;
use crate::graph::test_support::file;
use crate::graph::test_support::node;
use ::search::search::corpus::SearchWriter;
use ::search::search::rank::SearchOptions;
use ::store::location::search_index_file_path;

use super::store_lookup_host::StoreLookupHost;
use super::test_index::TestIndex;

fn function(id: &str, name: &str, path: &str) -> Node {
    node(id, NodeKind::Function, name, name, path, Language::Rust, 1)
}

fn nodes() -> Vec<Node> {
    vec![
        function("a", "signInWithGoogle", "src/a.rs"),
        function("b", "signIn", "src/b.rs"),
        Node {
            docstring: Some("draws the widget".into()),
            ..function("c", "render", "src/c.rs")
        },
    ]
}

fn host(index: &TestIndex) -> StoreLookupHost {
    StoreLookupHost::open(&index.folder().join(::store::location::DATABASE_FILENAME), SearchOptions::default()).unwrap()
}

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

#[test]
fn rit_names_come_from_the_store() {
    let index = TestIndex::new("host-names", &nodes(), &[], &[]);
    assert_eq!(ids(&host(&index).nodes_by_name("signIn")), ["b"]);
}

#[test]
fn rit_the_search_falls_back_without_a_sidecar_and_uses_one_once_written() {
    let index = TestIndex::new("host-search", &nodes(), &[], &[]);
    let host = host(&index);
    assert_eq!(ids(&host.search_nodes("signIn", 10)), ["b", "a"]);
    assert!(host.search_nodes("widget", 10).is_empty());
    let db = index.folder().join(::store::location::DATABASE_FILENAME);
    let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
    writer.rebuild(&nodes()).unwrap();
    let revision = ::store::Store::open_reader(&db).unwrap().content_revision().unwrap();
    writer.stamp_content_revision(revision).unwrap();
    assert_eq!(ids(&host.search_nodes("widget", 10)), ["c"]);
    assert!(host.take_search_error().is_none());
}

mod search_stamp_check {
    use super::*;

    fn check(stamp: &str, expected: bool) {
        let index = TestIndex::new("host-search-stamp", &nodes(), &[], &[]);
        let db = index.folder().join(::store::location::DATABASE_FILENAME);
        let revision = ::store::Store::open_reader(&db).unwrap().content_revision().unwrap();
        let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
        writer.rebuild(&nodes()).unwrap();
        match stamp {
            "current" => writer.stamp_content_revision(revision).unwrap(),
            "other" => writer.stamp_content_revision(revision + 1).unwrap(),
            "legacy" => writer.stamp(revision).unwrap(),
            _ => unreachable!(),
        }
        let host = host(&index);
        host.search_nodes("widget", 10);
        assert_eq!(host.search.lock().unwrap().1.is_some(), expected);
    }

    macro_rules! rows {
        ($($name:ident: $stamp:literal, $expected:literal);+ $(;)?) => {
            $(#[test] fn $name() { check($stamp, $expected); })+
        };
    }
    rows!(current: "current", true; other: "other", false; legacy: "legacy", false);

    mod held_reader {
        use super::*;

        fn check(restamp: bool, expected: bool) {
            let index = TestIndex::new("host-held-search-stamp", &nodes(), &[], &[]);
            let db = index.folder().join(::store::location::DATABASE_FILENAME);
            let revision = ::store::Store::open_reader(&db).unwrap().content_revision().unwrap();
            let mut writer = SearchWriter::open(&search_index_file_path(&db)).unwrap();
            writer.rebuild(&nodes()).unwrap();
            writer.stamp_content_revision(revision).unwrap();
            drop(writer);
            let host = host(&index);
            assert_eq!(ids(&host.search_nodes("widget", 10)), ["c"]);
            assert!(host.search.lock().unwrap().1.is_some());

            let writer = ::store::Store::open_writer(&db).unwrap();
            assert_eq!(writer.delete_file_rows("src/a.rs").unwrap(), 1);
            writer.close().unwrap();
            if restamp {
                let revision = ::store::Store::open_reader(&db).unwrap().content_revision().unwrap();
                SearchWriter::open(&search_index_file_path(&db)).unwrap().stamp_content_revision(revision).unwrap();
            }
            let found = host.search_nodes("widget", 10);
            assert_eq!(host.search.lock().unwrap().1.is_some(), expected);
            assert_eq!(ids(&found), if restamp { vec!["c"] } else { vec![] });
        }

        macro_rules! rows {
            ($($name:ident: $restamp:literal, $expected:literal);+ $(;)?) => {
                $(#[test] fn $name() { check($restamp, $expected); })+
            };
        }
        rows!(stale: false, false; restamped: true, true);
    }
}

#[test]
fn rit_a_file_flagged_generated_or_named_like_one_is_generated() {
    let flagged = FileRecord {
        generated: Some(true),
        ..file("src/payroll.go", Language::Go)
    };
    let files = [flagged, file("src/plain.go", Language::Go)];
    let index = TestIndex::new("host-generated", &[], &[], &files);
    let host = host(&index);
    let paths = ["src/payroll.go".to_string(), "src/plain.go".to_string()];
    let is_generated = host.generated_file_predicate(&paths);
    assert!(is_generated("src/payroll.go"));
    assert!(!is_generated("src/plain.go"));
    assert!(is_generated("api/rpc.pb.go"));
    assert!(!is_generated("src/unlisted.go"));
}
