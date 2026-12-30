use std::collections::HashSet;
use std::path::Path;

use super::count_unnamed;
use crate::discover::{ScanConfig, ScanSkipStats};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

#[test]
fn zut_count_unnamed_distinguishes_unknown_extension_skipped_data_and_source() {
    let root = Path::new("/repo");
    let files = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, true);
    for (classification, expected) in [
        (None, (1, None, 0, 0)),
        (Some("�0.bin"), (1, Some(1), 0, 0)),
        (Some("�0.rs"), (0, None, 1, 1)),
    ] {
        let mut held = HashSet::new();
        let mut stats = ScanSkipStats::default();
        count_unnamed(
            &files,
            root,
            &ScanConfig::default(),
            (String::new(), 0),
            false,
            classification,
            None,
            &mut held,
            &mut stats,
        );
        assert_eq!(
            (
                stats.passed_over_data,
                stats.unsupported_by_extension.get(".bin").copied(),
                stats.not_indexed_unnamed,
                held.len(),
            ),
            expected,
            "{classification:?}"
        );
    }
}
