// codechi:test rit
mod integration {
    use super::super::engine_test_support::{built, put};
    use super::super::recorded_resolver_frameworks::recorded_resolver_frameworks;

    #[test]
    fn rit_recorded_resolver_frameworks_tracks_marker_edits_with_unchanged_store_paths() {
        let (root, store) = built("recorded-resolver", &[
            ("Package.swift", "import PackageDescription\n"),
            ("Sources/App/main.swift", "func main() {}\n"),
        ]);
        for (marker, expected) in [
            ("import PackageDescription\n", "[]"),
            ("// dependency: vapor\n", r#"["vapor"]"#),
            ("// no dependencies\n", "[]"),
        ] {
            put(&root, "Package.swift", marker);
            assert_eq!(
                recorded_resolver_frameworks(&store, &root),
                Some(("resolver_frameworks_now", expected.into())),
                "{marker}"
            );
        }
    }
}
