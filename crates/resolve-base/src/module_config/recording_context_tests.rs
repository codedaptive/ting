// codechi:test zut
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

use super::record_reads::record_reads;
use crate::context::{ColdContext, MemoryContext};
use crate::test_support::{disk_context, DiskFake};

#[test]
fn zut_recording_read_of_present_file_records_path_and_passes_text_through() {
    let inner = disk_context(&[("tsconfig.json", r#"{"extends":"./base.json"}"#.into())]);
    let read = record_reads(&inner, |ctx| {
        assert_eq!(
            ctx.read_file("tsconfig.json").as_deref(),
            Some(r#"{"extends":"./base.json"}"#)
        );
    });
    assert_eq!(read, BTreeSet::from(["tsconfig.json".to_string()]));
}

#[test]
fn zut_recording_read_of_missing_file_is_none_and_records_nothing() {
    let inner = disk_context(&[("tsconfig.json", "{}".into())]);
    let read = record_reads(&inner, |ctx| assert_eq!(ctx.read_file("jsconfig.json"), None));
    assert!(read.is_empty());
}

#[test]
fn zut_recording_delegates_project_root() {
    let inner = DiskFake::new("/w/p", &[], &[]);
    record_reads(&inner, |ctx| assert_eq!(ctx.project_root(), Some(PathBuf::from("/w/p"))));
}

#[test]
fn zut_recording_file_exists_passes_through_and_records_nothing() {
    let inner = DiskFake::new("/w/p", &[("tsconfig.json", "{}".into())], &[]);
    let read = record_reads(&inner, |ctx| {
        assert!(ctx.file_exists("tsconfig.json"));
        assert!(!ctx.file_exists("jsconfig.json"));
    });
    assert!(read.is_empty());
}

#[test]
fn zut_recording_nodes_by_lower_name_pass_through() {
    let mut inner = MemoryContext::default();
    inner.add_node(crate::test_support::node(
        "p",
        ::shared::NodeKind::Function,
        "FormatPrice",
        "a.php::FormatPrice",
        "a.php",
        ::shared::Language::Php,
        1,
    ));
    let read = record_reads(&inner, |ctx| {
        let ids: Vec<String> = ctx.shared_nodes_by_lower_name("formatprice").iter().map(|n| n.id.clone()).collect();
        assert_eq!(ids, ["p"]);
    });
    assert!(read.is_empty());
}

#[test]
fn zut_recording_context_preserves_directory_states_without_recording_reads() {
    use super::recording_source_tests::NoReads;
    use ::shared::DirState;

    let root = Path::new("/p/root");
    let source = NoReads(MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false));
    let inner = ColdContext::with_source(root, &[], &[], &[], &[], Arc::new(source));
    for (path, state, is_dir) in [("dir", DirState::Dir, true), ("missing", DirState::NotDir, false), ("unread", DirState::NotRead, false)] {
        let read = record_reads(&inner, |ctx| {
            assert_eq!(ctx.dir_state(path), state, "{path}");
            assert_eq!(ctx.is_directory(path), is_dir, "{path}");
        });
        assert!(read.is_empty(), "{path}");
    }
}

#[test]
fn zut_recording_records_source_reads() {
    let root = Path::new("/p/root");
    let source = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false);
    let inner = ColdContext::with_source(root, &[], &[], &[], &[], Arc::new(source));
    for (path, limit, bytes, recorded) in [
        ("/p/root/dir/b.rs", 100, Some(&b"fn b() {}"[..]), vec!["dir/b.rs"]),
        ("/p/root/missing", 100, None, vec![]),
        ("/p/root/big.txt", 10, None, vec![]),
    ] {
        let read = record_reads(&inner, |ctx| {
            let source = ctx.file_source().expect("recording context has a source");
            let result = source.read_file(Path::new(path), limit).ok().and_then(|read| read.bytes);
            assert_eq!(result.as_deref(), bytes, "bytes {path}");
        });
        let expected: BTreeSet<String> = recorded.into_iter().map(String::from).collect();
        assert_eq!(read, expected, "recorded {path}");
    }
    record_reads(&MemoryContext::default(), |ctx| assert!(ctx.file_source().is_none()));
}
