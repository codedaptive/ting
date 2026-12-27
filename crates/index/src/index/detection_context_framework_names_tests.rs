// codechi:test rit
mod integration {
    use ::repo_state::git::temp_dir;
    use ::source_files::DiskFileSource;

    use super::super::index_test_support::write;
    use super::super::DetectionContext;

    #[test]
    fn zit_detects_frameworks_in_registry_order_from_project_files() {
        let root = temp_dir("detect-frameworks");
        write(&root, "Cargo.toml", "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n");
        write(&root, "Package.swift", "// vapor\n");
        write(&root, "Sources/App.swift", "import SwiftUI\n");
        let files = vec!["Cargo.toml".into(), "Package.swift".into(), "Sources/App.swift".into()];
        let context = DetectionContext::new(&root, &files, &DiskFileSource);
        assert_eq!(context.framework_names(), ["rust", "swiftui", "vapor"]);
    }

    #[test]
    fn zit_empty_project_detects_no_frameworks() {
        let root = temp_dir("detect-frameworks-empty");
        assert!(DetectionContext::new(&root, &[], &DiskFileSource).framework_names().is_empty());
    }
}
