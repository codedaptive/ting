use super::*;

#[test]
fn unreadable_indexed_file_counts_as_truncated() {
    let mut p = crate::indexed("grep-unreadable", &["ok", "unreadable"]);
    p.sources.insert(p.root.join("ok"), "needle\n", 1);
    p.sources.symlink(p.root.join("unreadable"), p.root.join("absent"));
    let result = search_index_text(&p, "needle", &GrepOptions::default());
    let result = result.unwrap();
    assert_eq!(result.files_searched, 2);
    assert_eq!(result.truncated.files, 1);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "ok");
}

#[test]
fn missing_and_external_symlinks_count_as_truncated_files() {
    let mut p = crate::indexed("grep-skipped", &["ok", "missing", "escape"]);
    let outside = std::path::Path::new("/elsewhere");
    p.sources.insert(p.root.join("ok"), "needle\n", 1);
    p.sources.insert(outside.join("secret"), "needle\n", 1);
    p.sources.symlink(p.root.join("escape"), outside.join("secret"));
    let result = search_index_text(&p, "needle", &GrepOptions::default()).unwrap();
    assert_eq!(result.files_searched, 3);
    assert_eq!(result.truncated.files, 2);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "ok");
}
