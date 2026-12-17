// codechi:test rit
mod integration {
    use ::repo_state::git::temp_dir;

    use super::super::index_test_support::write;
    use super::super::DetectionContext;

    #[test]
    fn zit_detects_frameworks_in_registry_order_from_project_files() {
        let root = temp_dir("detect-frameworks");
        write(&root, "Cargo.toml", "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n");
        write(&root, "Package.swift", "// vapor\n");
        write(&root, "Sources/App.swift", "import SwiftUI\n");
        let files = vec!["Cargo.toml".into(), "Package.swift".into(), "Sources/App.swift".into()];
        // Cargo.toml triggers rust, Package.swift vapor and the SwiftUI import swiftui; the result follows the
        // registry's order (rust before the Swift resolvers), not the order of the files (fork 4fdda779,
        // src/resolution/frameworks/index.ts and rust.ts:28-31).
        assert_eq!(DetectionContext::new(&root, &files).framework_names(), ["rust", "swiftui", "vapor"]);
    }

    #[test]
    fn zit_empty_project_detects_no_frameworks() {
        let root = temp_dir("detect-frameworks-empty");
        assert!(DetectionContext::new(&root, &[]).framework_names().is_empty());
    }
}
