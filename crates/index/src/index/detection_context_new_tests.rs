// codechi:test rit
use super::detection_context::DetectionContext;
use ::resolve_base::context::ResolutionContext;
use ::repo_state::git::temp_dir;

#[test]
fn file_list_and_membership_come_from_the_scan() {
    let root = temp_dir("detect-context-files");
    let files = vec!["b.swift".into(), "a.swift".into()];
    let context = DetectionContext::new(&root, &files);
    assert_eq!(context.get_all_files(), files);
    assert!(context.is_indexed_file("a.swift"));
    assert!(!context.is_indexed_file("missing.swift"));
}

