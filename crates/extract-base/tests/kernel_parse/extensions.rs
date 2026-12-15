//! The caller supplies both the path and the language, including extension overrides.

use extract_base::kernel_parse::extract_file;
use shared_model::Language;
use source_api::{SourceLanguage, SourceRead, SourceSettings};
use source_memory::MemorySource;
use std::path::Path;

#[test]
fn supplied_text_and_language_win_over_the_extension() {
    let root = Path::new("project");
    let mut files = MemorySource::default();
    files.insert(root.join("ccting.json"), br#"{"extensions":{".h":"typescript"}}"#, 1);
    files.insert(root.join("widget.h"), "export function widgetHandler(x: number) { return x; }", 2);
    let content = String::from_utf8(files.read_unbounded_source(&root.join("widget.h")).unwrap()).unwrap();
    let overrides = files.load_scan_config(root).overrides;
    let language = files.detect_language(root, "widget.h", Some(&content), Some(&overrides));
    let result = extract_file("widget.h", &content, language).unwrap();
    assert!(result.nodes.iter().any(|n| n.name == "widgetHandler"
        && n.language == Language::Typescript && n.file_path == "widget.h"));
}
