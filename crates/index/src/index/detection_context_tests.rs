// codechi:test zit
use std::path::Path;

use super::detection_context::DetectionContext;
use ::source_files::DiskFileSource;

#[test]
fn a_context_keeps_the_root_and_the_scanned_files() {
    let files = vec!["a.swift".to_string(), "b.swift".to_string()];
    let context = DetectionContext::new(Path::new("/project"), &files, &DiskFileSource);
    assert_eq!(context.root, Path::new("/project"));
    assert_eq!(context.files, ["a.swift".to_string(), "b.swift".to_string()]);
}
