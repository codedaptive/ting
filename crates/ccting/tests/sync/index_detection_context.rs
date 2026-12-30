// codechi:test rit
use ::index::DetectionContext;
use ::repo_state::git::temp_dir;
use ::resolve_base::context::ResolutionContext;
use ::source_files::{DiskFileSource, MAX_SOURCE_FILE_SIZE_BYTES};

#[test]
fn rit_reads_bounded_files_lossily_and_rejects_unreadable_and_escaping_paths() {
    let root = temp_dir("detect-context-read");
    std::fs::write(root.join("text"), b"a\xffb").unwrap();
    std::fs::write(root.join("large"), vec![b'x'; MAX_SOURCE_FILE_SIZE_BYTES as usize + 1]).unwrap();
    let context = DetectionContext::new(&root, &[], &DiskFileSource);
    assert_eq!(context.read_file("text").as_deref(), Some("a\u{fffd}b"));
    assert_eq!(context.read_file("large"), None);
    assert_eq!(context.read_file("missing"), None);
    assert_eq!(context.read_file("../x"), None);
    assert_eq!(context.read_file(root.join("text").to_str().unwrap()), None);
}
