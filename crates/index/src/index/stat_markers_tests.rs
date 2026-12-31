// codechi:test rit
mod integration {
    use ::repo_state::git::temp_dir;
    use ::source_files::DiskFileSource;

    use super::super::framework_view::FrameworkView;
    use super::super::index_test_support::write;
    use super::super::marker_stamp::MarkerStamp;
    use super::super::stat_markers::stat_markers;

    #[test]
    fn zit_stat_markers_differ_only_when_a_marker_changed() {
        let rows: [(&str, fn(&std::path::Path), bool); 3] = [
            ("unchanged", |_| {}, true),
            ("rewritten with another size", |root| write(root, "Package.swift", "// a longer body\n"), false),
            ("removed", |root| std::fs::remove_file(root.join("Package.swift")).unwrap(), false),
        ];
        for (row, change, equal) in rows {
            let root = temp_dir("stat-markers");
            write(&root, "Package.swift", "// dependency: vapor\n");
            let view = FrameworkView { files: &DiskFileSource, folder: &root, is_left_out: &|_| false, head: None };
            let paths = ["Package.swift".to_string(), "absent.toml".to_string()];
            let before = stat_markers(&view, &paths);
            assert!(matches!(before[0].1, MarkerStamp::Stat(Some((_, 21)))), "{row}: {before:?}");
            assert_eq!(before[1].1, MarkerStamp::Stat(None), "{row}: an absent path has no stat");
            change(&root);
            let after = stat_markers(&view, &paths);
            assert_eq!(after == before, equal, "{row}: {before:?} then {after:?}");
        }
    }

    #[test]
    fn zit_stat_markers_stamps_a_left_out_path_with_the_head_revision() {
        let root = temp_dir("stat-markers-left-out");
        write(&root, "inside/Package.swift", "// dependency: vapor\n");
        write(&root, "outside/Package.swift", "// dependency: vapor\n");
        let paths = ["outside/Package.swift", "inside/Package.swift", "outside/absent.toml"].map(String::from);
        for head in [Some("head1".to_string()), None] {
            let view = FrameworkView {
                files: &DiskFileSource,
                folder: &root,
                is_left_out: &|path| path.starts_with("outside/"),
                head: head.clone(),
            };
            let stamps = stat_markers(&view, &paths);
            assert_eq!(stamps[0], ("outside/Package.swift".to_string(), MarkerStamp::Revision(head.clone())));
            assert_eq!(stamps[1].0, "inside/Package.swift");
            assert!(matches!(stamps[1].1, MarkerStamp::Stat(Some((_, 21)))), "{stamps:?}");
            assert_eq!(stamps[2], ("outside/absent.toml".to_string(), MarkerStamp::Revision(head)));
        }
    }
}
