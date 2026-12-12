// codechi:test rit
use ::shared::Language;
use ::search::search::corpus::search_sidecar_path;
use ::search::search::corpus::SearchWriter;

use super::test_project::TestProject;

#[test]
fn no_sidecar_is_none_until_one_is_written() {
    let project = TestProject::new("search", &[("a.rs", Language::Rust, 1)], false);
    let opened = project.open();
    assert!(opened.search().unwrap().is_none());
    let mut writer = SearchWriter::open(opened.db_path()).unwrap();
    writer.rebuild(&[]).unwrap();
    let revision = ::store::Store::open_reader(opened.db_path()).unwrap().content_revision().unwrap();
    writer.stamp_content_revision(revision).unwrap();
    assert!(opened.search().unwrap().is_some());
}

#[test]
fn a_sidecar_that_cannot_be_read_is_an_error() {
    let project = TestProject::new("search-bad", &[("a.rs", Language::Rust, 1)], false);
    let opened = project.open();
    std::fs::write(search_sidecar_path(opened.db_path()), b"not sqlite").unwrap();
    assert!(opened.search().is_err());
}

#[test]
fn overlapping_leases_return_both_readers_up_to_the_idle_cap() {
    let fixture = TestProject::new("search-leases", &[("a.rs", Language::Rust, 1)], true);
    let project = fixture.open();
    {
        let first = project.search().unwrap();
        let second = project.search().unwrap();
        assert!(first.is_some());
        assert!(second.is_some());
        assert!(project.search.lock().unwrap().is_empty());
    }
    let idle = project.search.lock().unwrap().len();
    if std::thread::available_parallelism().is_ok_and(|n| n.get() >= 2) {
        assert_eq!(idle, 2);
    } else {
        assert_eq!(idle, 1);
    }
}
