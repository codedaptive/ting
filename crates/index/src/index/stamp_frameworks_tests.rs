// codechi:test zit
mod integration {
    use std::collections::HashMap;

    use ::shared::git::default_vcs;
    use ::source_files::DiskFileSource;

    use super::super::detect_framework_names_stamped::detect_framework_names_stamped;
    use super::super::framework_view::FrameworkView;
    use super::super::index_test_support::{store_in, write};
    use super::super::marker_stamp::MarkerStamp;
    use super::super::stamp_frameworks::stamp_frameworks;
    use super::super::{extract_one, write_bundles};
    use crate::{FRAMEWORKS_AT_INDEX_KEY, FRAMEWORKS_SINCE_INDEX_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY};

    #[test]
    fn zit_stamp_frameworks_leaves_the_resolver_key_alone_when_the_top_is_unread() {
        use super::super::run_frameworks_tests::Top;

        let (root, store) = store_in("stamp-frameworks-unread");
        let extracted = ["vue".to_string(), "react".to_string()];
        let mut writes = Vec::new();
        stamp_frameworks(&Top::Unread, &store, &root, false, &[], &extracted, &[], false, &mut |key, value| {
            writes.push((key.to_string(), value.to_string()));
        });
        let expected = [
            (FRAMEWORKS_AT_INDEX_KEY, r#"["react","vue"]"#),
            (FRAMEWORKS_SINCE_INDEX_KEY, ""),
        ]
        .map(|(key, value)| (key.to_string(), value.to_string()));
        assert_eq!(writes, expected);
    }

    #[test]
    fn zit_stamp_frameworks_reuses_the_passed_set_only_for_the_scanned_files_and_unchanged_markers() {
        let (dir, store) = store_in("stamp-frameworks");
        let root = dir.join("project");
        let stored = ["Package.swift".to_string(), "Sources/App/main.swift".to_string()];
        write(&root, "Package.swift", "// dependency: vapor\n");
        write(&root, "Sources/App/main.swift", "func main() {}\n");
        for path in &stored {
            write_bundles(&store, &[extract_one(&root, path, &HashMap::new(), 7, &[])]).unwrap();
        }
        let view = FrameworkView { files: &DiskFileSource, folder: &root, is_left_out: &|_| false, head: None };
        let (_, markers) = detect_framework_names_stamped(&view, &stored).unwrap();
        let grown: Vec<_> = markers
            .iter()
            .map(|(path, stamp)| match stamp {
                MarkerStamp::Stat(Some((at, size))) if path == "Package.swift" => {
                    (path.clone(), MarkerStamp::Stat(Some((*at, size + 1))))
                }
                _ => (path.clone(), stamp.clone()),
            })
            .collect();
        assert_ne!(grown, markers, "the fixture's detection probed Package.swift");
        let passed = ["passed-in".to_string()];
        let rows: [(&str, &[String], &[_], bool, Option<&str>); 4] = [
            ("scanned files, unchanged markers: reused", &stored, &markers, false, Some(r#"["passed-in"]"#)),
            ("a marker's size changed: detected again", &stored, &grown, false, Some(r#"["vapor"]"#)),
            ("the store's files differ from the scan: detected again", &stored[..1], &markers, false, Some(r#"["vapor"]"#)),
            ("extracted with recorded frameworks: no writes", &stored, &[], true, None),
        ];
        for (row, scanned, markers, recorded, resolver) in rows {
            let mut pairs = Vec::new();
            stamp_frameworks(&default_vcs(), &store, &root, false, scanned, &passed, markers, recorded, &mut |key, value| {
                pairs.push((key.to_string(), value.to_string()));
            });
            let Some(resolver) = resolver else {
                assert!(pairs.is_empty(), "{row}: {pairs:?}");
                continue;
            };
            let expected = [
                (FRAMEWORKS_AT_INDEX_KEY, r#"["passed-in"]"#),
                (FRAMEWORKS_SINCE_INDEX_KEY, ""),
                (RESOLVER_FRAMEWORKS_AT_INDEX_KEY, resolver),
            ]
            .map(|(key, value)| (key.to_string(), value.to_string()));
            assert_eq!(pairs, expected, "{row}");
        }
    }
}

mod unit {
    use super::super::stamp_frameworks::stamp_result;
    use crate::{FRAMEWORKS_AT_INDEX_KEY, FRAMEWORKS_SINCE_INDEX_KEY};

    #[test]
    fn zut_stamp_result_leaves_resolver_metadata_untouched_when_unread() {
        let frameworks = ["vue".to_string(), "react".to_string()];
        let mut writes = Vec::new();
        stamp_result(&frameworks, None, &mut |key, value| {
            writes.push((key.to_string(), value.to_string()));
        });
        assert_eq!(
            writes,
            [
                (FRAMEWORKS_AT_INDEX_KEY.to_string(), r#"["react","vue"]"#.to_string()),
                (FRAMEWORKS_SINCE_INDEX_KEY.to_string(), "".to_string()),
            ]
        );
    }
}
