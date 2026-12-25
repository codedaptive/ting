// codechi:test rit
use std::path::Path;

use search::search::corpus::SearchWriter;
use shared::test_support::TempDir;
use shared::Language;
use store::location::{database_path, search_index_file_path};
use store::{IndexLayer, LayeredStore, Store};
use tool_support::project::test_project::TestProject;
use tool_support::project::IndexedProject;

#[derive(Clone, Copy)]
enum Stamp {
    Current,
    Other,
    Legacy,
    Unstamped,
}

fn write_sidecar(db: &Path, stamp: Stamp) {
    let revision = Store::open_reader(db).unwrap().content_revision().unwrap();
    let mut writer = SearchWriter::open(&search_index_file_path(db)).unwrap();
    writer.rebuild(&[]).unwrap();
    match stamp {
        Stamp::Current => writer.stamp_content_revision(revision).unwrap(),
        Stamp::Other => writer.stamp_content_revision(revision + 1).unwrap(),
        Stamp::Legacy => writer.stamp(revision).unwrap(),
        Stamp::Unstamped => {},
    }
}

fn base() -> TestProject {
    TestProject::new("search-stamp", &[("a.rs", Language::Rust, 1)], false)
}

mod plain_open {
    use super::*;

    fn check(stamp: Stamp, expected: bool) {
        let base = base();
        write_sidecar(&database_path(base.root()), stamp);
        let project = IndexedProject::open(base.root()).unwrap();
        assert_eq!(project.search().unwrap().is_some(), expected);
    }

    macro_rules! rows {
        ($($name:ident: $stamp:ident, $expected:literal);+ $(;)?) => {
            $(#[test] fn $name() { check(Stamp::$stamp, $expected); })+
        };
    }
    rows!(current: Current, true; other: Other, false; legacy: Legacy, false; unstamped: Unstamped, false);
}

mod lazy_reopen {
    use super::*;

    fn check(stamp: Stamp, expected: bool) {
        let base = base();
        let project = IndexedProject::open(base.root()).unwrap();
        assert!(project.search().unwrap().is_none());
        write_sidecar(&database_path(base.root()), stamp);
        assert_eq!(project.search().unwrap().is_some(), expected);
    }

    macro_rules! rows {
        ($($name:ident: $stamp:ident, $expected:literal);+ $(;)?) => {
            $(#[test] fn $name() { check(Stamp::$stamp, $expected); })+
        };
    }
    rows!(current: Current, true; other: Other, false; legacy: Legacy, false; unstamped: Unstamped, false);
}

mod held_reader {
    use super::*;

    fn check(restamp: bool, expected: bool) {
        let base = base();
        let db = database_path(base.root());
        write_sidecar(&db, Stamp::Current);
        let project = IndexedProject::open(base.root()).unwrap();
        assert!(project.search().unwrap().is_some());

        let writer = Store::open_writer(&db).unwrap();
        assert_eq!(writer.delete_file_rows("a.rs").unwrap(), 1);
        writer.close().unwrap();
        if restamp {
            let revision = Store::open_reader(&db).unwrap().content_revision().unwrap();
            SearchWriter::open(&search_index_file_path(&db)).unwrap().stamp_content_revision(revision).unwrap();
        }
        assert_eq!(project.search().unwrap().is_some(), expected);
    }

    macro_rules! rows {
        ($($name:ident: $restamp:literal, $expected:literal);+ $(;)?) => {
            $(#[test] fn $name() { check($restamp, $expected); })+
        };
    }
    rows!(stale: false, false; restamped: true, true);
}

mod overlay_open {
    use super::*;

    fn check(stamp: Stamp, expected: bool) {
        let base = base();
        let db = database_path(base.root());
        let revision = Store::open_reader(&db).unwrap().content_revision().unwrap();
        let overlay = TempDir::new("search-stamp-overlay");
        let layer = LayeredStore::create(
            &database_path(&overlay.path),
            Box::new(Store::open_reader(&db).unwrap()),
        ).unwrap();
        assert_ne!(layer.content_revision().unwrap(), revision);
        drop(layer);
        write_sidecar(&db, stamp);
        let project = IndexedProject::open_overlay(&overlay.path, &[base.root().to_path_buf()]).unwrap();
        assert_eq!(project.search().unwrap().is_some(), expected);
    }

    macro_rules! rows {
        ($($name:ident: $stamp:ident, $expected:literal);+ $(;)?) => {
            $(#[test] fn $name() { check(Stamp::$stamp, $expected); })+
        };
    }
    rows!(current: Current, true; other: Other, false; legacy: Legacy, false);
}
