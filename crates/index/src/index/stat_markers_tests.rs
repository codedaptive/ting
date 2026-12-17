// codechi:test rit
mod integration {
    use ::repo_state::git::temp_dir;

    use super::super::index_test_support::write;
    use super::super::stat_markers::stat_markers;

    #[test]
    fn zit_stat_markers_differ_only_when_a_marker_changed() {
        // (row, what happens to the marker after the first stat, the stats are equal)
        let rows: [(&str, fn(&std::path::Path), bool); 3] = [
            ("unchanged", |_| {}, true),
            ("rewritten with another size", |root| write(root, "Package.swift", "// a longer body\n"), false),
            ("removed", |root| std::fs::remove_file(root.join("Package.swift")).unwrap(), false),
        ];
        for (row, change, equal) in rows {
            let root = temp_dir("stat-markers");
            write(&root, "Package.swift", "// dependency: vapor\n");
            let paths = vec!["Package.swift".to_string(), "absent.toml".to_string()];
            let before = stat_markers(&root, &paths);
            assert_eq!(before[0].1.map(|(_, size)| size), Some(21), "{row}");
            assert_eq!(before[1].1, None, "{row}: an absent path has no stat");
            change(&root);
            let after = stat_markers(&root, &paths);
            assert_eq!(after == before, equal, "{row}: {before:?} then {after:?}");
        }
        let root = temp_dir("stat-markers-removed");
        write(&root, "Package.swift", "x\n");
        std::fs::remove_file(root.join("Package.swift")).unwrap();
        assert_eq!(stat_markers(&root, &["Package.swift".to_string()]), [("Package.swift".to_string(), None)]);
    }
}
