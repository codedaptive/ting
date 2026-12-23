// codechi:test zit
mod integration {
    use std::collections::HashMap;

    use super::super::detect_framework_names_stamped::detect_framework_names_stamped;
    use super::super::index_test_support::{store_in, write};
    use super::super::stamp_frameworks::stamp_frameworks;
    use super::super::{extract_one, write_bundles};
    use crate::{FRAMEWORKS_AT_INDEX_KEY, FRAMEWORKS_SINCE_INDEX_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY, RESOLVER_FRAMEWORKS_NOW_KEY};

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
        let (_, markers) = detect_framework_names_stamped(&root, &stored);
        let grown: Vec<_> = markers
            .iter()
            .map(|(path, stat)| {
                let grow = if path == "Package.swift" { 1 } else { 0 };
                (path.clone(), stat.map(|(at, size)| (at, size + grow)))
            })
            .collect();
        assert_ne!(grown, markers, "the fixture's detection probed Package.swift");
        let passed = ["passed-in".to_string()];
        let rows: [(&str, &[String], &[_], &str); 3] = [
            ("scanned files, unchanged markers: reused", &stored, &markers, r#"["passed-in"]"#),
            ("a marker's size changed: detected again", &stored, &grown, r#"["vapor"]"#),
            ("the store's files differ from the scan: detected again", &stored[..1], &markers, r#"["vapor"]"#),
        ];
        for (row, scanned, markers, resolver) in rows {
            let mut pairs = Vec::new();
            stamp_frameworks(&store, &root, scanned, &passed, markers, &mut |key, value| {
                pairs.push((key.to_string(), value.to_string()));
            });
            let expected = [
                (FRAMEWORKS_AT_INDEX_KEY, r#"["passed-in"]"#),
                (FRAMEWORKS_SINCE_INDEX_KEY, ""),
                (RESOLVER_FRAMEWORKS_AT_INDEX_KEY, resolver),
                (RESOLVER_FRAMEWORKS_NOW_KEY, resolver),
            ]
            .map(|(key, value)| (key.to_string(), value.to_string()));
            assert_eq!(pairs, expected, "{row}");
        }
    }
}
