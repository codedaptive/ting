//! A custom extension reaches both source discovery and the kernel.

use serde_json::json;
use ::source_files::detect_language;
use extract_kernel::extract_file;
use ::source_files::is_source_file;
use ::source_files::load_scan_config;
use ::shared::Language;

use shared::test_support::TempDir;
use source_files::scan_directory;

const WIDGET: &str = "export function widgetHandler(x: number): number { return x + 1; }\n";

#[test]
fn a_mapped_custom_extension_is_scanned_detected_and_extracted() {
    let dir = TempDir::new("ext-e2e-on");
    let root = dir.path.as_path();
    std::fs::write(root.join("widget.foo"), WIDGET).unwrap();
    assert!(!scan_directory(root, &load_scan_config(root)).iter().any(|file| file == "widget.foo"));
    assert_eq!(detect_language("widget.foo", None, None, Some(root)), Language::Unknown);
    assert!(!is_source_file("widget.foo", None, Some(root)));

    let config = json!({"extensions": {".foo": "typescript"}});
    std::fs::write(root.join("ccting.json"), config.to_string()).unwrap();

    let config = load_scan_config(root);
    assert!(scan_directory(root, &config).iter().any(|file| file == "widget.foo"));
    let language = detect_language("widget.foo", None, Some(&config.overrides), Some(root));
    assert_eq!(language, Language::Typescript);
    let extracted = extract_file("widget.foo", WIDGET, language).expect("the kernel extracts a typescript file");
    assert!(extracted
        .nodes
        .iter()
        .any(|node| node.name == "widgetHandler" && node.language == Language::Typescript));
}
