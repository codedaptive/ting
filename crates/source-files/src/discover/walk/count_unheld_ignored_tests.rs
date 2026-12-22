// codechi:test rit
use std::collections::{BTreeSet, HashSet};
use std::fs;

use crate::discover::{count_unheld_ignored, ScanConfig, ScanSkipStats};
use shared::test_repo::TempDir;

#[test]
#[ignore = "real temp dir"]
fn counts_unheld_pruned_entries_and_accumulates() {
    let tree = TempDir::new("count-unheld-ignored");
    for path in ["gen/keep.rs", "gen/a.json", "gen/b.zig", "gen/sub/c.txt"] {
        fs::create_dir_all(tree.path.join(path).parent().unwrap()).unwrap();
        fs::write(tree.path.join(path), "x").unwrap();
    }
    #[cfg(unix)]
    {
        fs::create_dir(tree.path.join("pipes")).unwrap();
        crate::file_access::make_fifo(&tree.path.join("pipes/source.ts"));
        std::os::unix::fs::symlink("source.ts", tree.path.join("pipes/link.ts")).unwrap();
    }
    let config = ScanConfig { index_folder: ".ccting".into(), ..Default::default() };
    let cases: &[(&str, &[&str], &[&str], (usize, usize), (usize, usize))] = &[
        #[cfg(unix)]
        ("fifo and link", &["pipes/"], &["pipes/keep.rs"], (0, 0), (2, 2)),
        ("top-level", &["node_modules/", "gen/", "x.rs", "y.json"], &[], (0, 0), (4, 4)),
        ("readmitted folder", &["gen/"], &["gen/keep.rs"], (0, 0), (3, 3)),
        ("accumulate", &["gen/"], &["gen/keep.rs"], (5, 5), (8, 8)),
    ];
    for (name, pruned, held, initial, expected) in cases {
        let pruned: BTreeSet<String> = pruned.iter().map(|s| s.to_string()).collect();
        let held: HashSet<String> = held.iter().map(|s| s.to_string()).collect();
        let mut stats = ScanSkipStats { ignored_paths: initial.0, ignored_data: initial.1, ..Default::default() };
        count_unheld_ignored(&crate::DiskFileSource, &tree.path, &pruned, &held, &config, &mut HashSet::new(), &mut stats);
        assert_eq!((stats.ignored_paths, stats.ignored_data), *expected, "{name}");
    }
}
