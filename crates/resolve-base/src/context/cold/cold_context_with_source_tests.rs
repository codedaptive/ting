use super::ColdContext;
use crate::context::ResolutionContext;
use crate::test_support::assert_source_reads;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use std::path::Path;
use std::sync::Arc;

#[test]
fn with_source() {
    let root = Path::new("/p/root");
    let source = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false);
    assert_source_reads(&ColdContext::with_source(
        root,
        &[],
        &[],
        &[],
        &[],
        Arc::new(source),
    ));
    assert!(ColdContext::new(root, &[], &[], &[], &[])
        .file_source()
        .is_some());
}
