// codechi:test rit
#[cfg(unix)]
use super::searchable_paths::searchable_paths;
#[cfg(unix)]
use ::shared::test_support::TempDir;
#[cfg(unix)]
use ::source_files::DiskFileSource;
#[cfg(unix)]
use std::os::unix::fs::symlink;

#[cfg(unix)]
#[test]
fn accepts_internal_regular_files_and_links_but_not_external_or_missing_paths() {
    let root = TempDir::new("grep-searchable");
    let outside = TempDir::new("grep-outside");
    std::fs::write(root.join("inside"), "hit").unwrap();
    std::fs::write(outside.join("secret"), "hit").unwrap();
    symlink(root.join("inside"), root.join("link")).unwrap();
    symlink(outside.join("secret"), root.join("escape")).unwrap();
    symlink(&outside.path, root.join("external-dir")).unwrap();
    let files = [
        "inside",
        "link",
        "escape",
        "external-dir/secret",
        "missing",
        "../secret",
    ]
    .map(str::to_string);
    let result = searchable_paths(&DiskFileSource, &root.path, &files);
    assert_eq!(result.paths, ["inside", "link"]);
    assert_eq!(result.skipped, 4);
}
