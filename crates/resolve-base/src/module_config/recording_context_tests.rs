// codechi:test zit
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::PathBuf;

use super::recording_context::RecordingContext;
use crate::context::ResolutionContext;
use crate::test_support::{disk_context, DiskFake};

fn recording(inner: &dyn ResolutionContext) -> RecordingContext<'_> {
    RecordingContext {
        inner,
        read: RefCell::new(BTreeSet::new()),
    }
}

#[test]
fn zut_recording_read_of_present_file_records_path_and_passes_text_through() {
    let inner = disk_context(&[("tsconfig.json", r#"{"extends":"./base.json"}"#.into())]);
    let ctx = recording(&inner);
    assert_eq!(
        ctx.read_file("tsconfig.json").as_deref(),
        Some(r#"{"extends":"./base.json"}"#)
    );
    assert_eq!(
        ctx.read.into_inner(),
        BTreeSet::from(["tsconfig.json".to_string()])
    );
}

#[test]
fn zut_recording_read_of_missing_file_is_none_and_records_nothing() {
    let inner = disk_context(&[("tsconfig.json", "{}".into())]);
    let ctx = recording(&inner);
    assert_eq!(ctx.read_file("jsconfig.json"), None);
    assert!(ctx.read.into_inner().is_empty());
}

#[test]
fn zut_recording_delegates_project_root() {
    let inner = DiskFake::new("/w/p", &[], &[]);
    assert_eq!(
        recording(&inner).project_root(),
        Some(PathBuf::from("/w/p"))
    );
}

#[test]
fn zut_recording_file_exists_passes_through_and_records_nothing() {
    let inner = DiskFake::new("/w/p", &[("tsconfig.json", "{}".into())], &[]);
    let ctx = recording(&inner);
    assert!(ctx.file_exists("tsconfig.json"));
    assert!(!ctx.file_exists("jsconfig.json"));
    assert!(ctx.read.into_inner().is_empty());
}

#[test]
fn zut_recording_nodes_by_lower_name_pass_through() {
    let mut inner = crate::context::MemoryContext::default();
    inner.add_node(crate::test_support::node(
        "p",
        ::shared::NodeKind::Function,
        "FormatPrice",
        "a.php::FormatPrice",
        "a.php",
        ::shared::Language::Php,
        1,
    ));
    let ctx = recording(&inner);
    let ids: Vec<String> = ctx.shared_nodes_by_lower_name("formatprice").iter().map(|n| n.id.clone()).collect();
    assert_eq!(ids, ["p"]);
    assert!(ctx.read.into_inner().is_empty());
}
