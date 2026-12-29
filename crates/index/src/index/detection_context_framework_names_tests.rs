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
        assert_eq!(context.framework_names(), (vec!["rust".to_string(), "swiftui".to_string(), "vapor".to_string()], false));
    }

    #[test]
    fn zit_empty_project_detects_no_frameworks() {
        let root = temp_dir("detect-frameworks-empty");
        assert_eq!(DetectionContext::new(&root, &[], &DiskFileSource).framework_names(), (Vec::new(), false));
    }
}

mod unit {
    use super::super::detection_context_framework_names::reported_names;

    #[test]
    fn zut_reported_names_preserves_unread_for_empty_results() {
        for unread in [true, false] {
            assert_eq!(reported_names((vec![], unread)), (Vec::<String>::new(), unread), "unread={unread}");
        }
    }
}
