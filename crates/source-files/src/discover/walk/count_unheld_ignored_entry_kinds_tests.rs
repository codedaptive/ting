// codechi:test zut
use std::collections::{BTreeSet, HashSet};
use std::path::Path;

use crate::discover::{count_unheld_ignored, ScanConfig, ScanSkipStats};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

#[test]
fn counts_only_files_and_folders_beside_a_held_file() {
    let root = Path::new("/nonexistent-tessera-entry-kinds/root");
    let pruned = BTreeSet::from(["gen/".into()]);
    let held = HashSet::from(["gen/keep.rs".into()]);
    for (name, extra_files, others, links, expected) in [
        ("fifo", vec![], vec!["gen/pipe.ts".into()], vec![], (0, 0)),
        (
            "link to fifo",
            vec![],
            vec!["gen/pipe.ts".into()],
            vec![("gen/link.ts".into(), "gen/pipe.ts".into())],
            (0, 0),
        ),
        ("file", vec![("gen/a.json".into(), vec![])], vec![], vec![], (1, 1)),
        ("folder", vec![("gen/sub/c.txt".into(), vec![])], vec![], vec![], (1, 1)),
    ] {
        let mut fixture = FileSourceFixture {
            files: extra_files,
            links,
            dirs: vec![],
            others,
            unnamed: vec![],
            unnamed_links: vec![],
        };
        fixture.files.push(("gen/keep.rs".into(), vec![]));
        let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
        let mut stats = ScanSkipStats::default();
        count_unheld_ignored(&files, root, &pruned, &held, &ScanConfig::default(), &mut HashSet::new(), &mut stats);
        assert_eq!((stats.ignored_paths, stats.ignored_data), expected, "{name}");
    }
}
