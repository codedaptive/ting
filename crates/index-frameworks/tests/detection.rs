use index_frameworks::{detect_framework_names_stamped, DetectionContext};
use shared::test_support::TempDir;

fn write(root: &std::path::Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

#[test]
fn detect_framework_names_stamped_gives_the_names_and_the_probed_markers_state() {
    let root = TempDir::new("detect-frameworks-stamped");
    write(&root, "Package.swift", "// dependency: vapor\n");
    write(&root, "Sources/App/main.swift", "func main() {}\n");
    let files = vec!["Package.swift".to_string(), "Sources/App/main.swift".to_string()];
    let (names, markers) = detect_framework_names_stamped(&root, &files);
    assert_eq!(names, ["vapor"]);
    assert_eq!(names, DetectionContext::new(&root, &files).framework_names());
    let package = markers.iter().find(|(path, _)| path == "Package.swift");
    assert_eq!(package.and_then(|(_, stat)| stat.map(|(_, size)| size)), Some(21), "{markers:?}");
}
