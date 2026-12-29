// codechi:test rit
mod integration {
    use ::repo_state::git::temp_dir;
    use ::source_files::DiskFileSource;

    use super::super::detect_framework_names_stamped::detect_framework_names_stamped;
    use super::super::framework_view::FrameworkView;
    use super::super::index_test_support::write;
    use super::super::marker_stamp::MarkerStamp;

    #[test]
    fn zit_detect_framework_names_stamped_gives_the_names_and_the_probed_markers_state() {
        let root = temp_dir("detect-frameworks-stamped");
        write(&root, "Package.swift", "// dependency: vapor\n");
        write(&root, "Sources/App/main.swift", "func main() {}\n");
        let files = vec!["Package.swift".to_string(), "Sources/App/main.swift".to_string()];
        let view = FrameworkView { files: &DiskFileSource, folder: &root, is_left_out: &|_| false, head: None };
        let (names, markers) = detect_framework_names_stamped(&view, &files).unwrap();
        assert_eq!(names, ["vapor"]);
        let package = markers.iter().find(|(path, _)| path == "Package.swift");
        assert!(matches!(package, Some((_, MarkerStamp::Stat(Some((_, 21)))))), "{markers:?}");
    }
}
