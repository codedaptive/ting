// codechi:test rit
mod integration {
    use ::repo_state::git::temp_dir;

    use super::super::detect_framework_names_stamped::detect_framework_names_stamped;
    use super::super::index_test_support::write;
    use super::super::DetectionContext;

    #[test]
    fn zit_detect_framework_names_stamped_gives_the_names_and_the_probed_markers_state() {
        let root = temp_dir("detect-frameworks-stamped");
        write(&root, "Package.swift", "// dependency: vapor\n");
        write(&root, "Sources/App/main.swift", "func main() {}\n");
        let files = vec!["Package.swift".to_string(), "Sources/App/main.swift".to_string()];
        let (names, markers) = detect_framework_names_stamped(&root, &files);
        assert_eq!(names, ["vapor"]);
        assert_eq!(names, DetectionContext::new(&root, &files).framework_names());
        let package = markers.iter().find(|(path, _)| path == "Package.swift");
        assert_eq!(package.and_then(|(_, stat)| stat.map(|(_, size)| size)), Some(21), "{markers:?}");
    }
}
