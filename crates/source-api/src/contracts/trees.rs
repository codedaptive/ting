use crate::{SourceDiscovery, SourceIgnore, SourceRead, SourceScope};
use source_data::IndexAnswer;
use shared_model::ScanConfig;
use std::path::Path;

/// A directory walk with a scoped rule and a rule file that cannot be decoded.
pub const RULES: &[(&str, &[u8])] = &[
    ("inner/.gitignore", b"skip.rs\n"),
    ("inner/skip.rs", b""),
    ("inner/keep.rs", b""),
    ("other/skip.rs", b""),
    ("binary/.gitignore", b"keep.rs\n\xff"),
    ("binary/keep.rs", b""),
];

/// A malformed file contributes no rules, even its valid first line.
pub fn rules(source: &impl SourceDiscovery, root: &Path) {
    let mut paths = source.scan_directory(root, &ScanConfig::default());
    paths.sort();
    assert_eq!(paths, ["binary/keep.rs", "inner/keep.rs", "other/skip.rs"]);
}

/// The root and hidden/pkg are separate repositories. The child owns its ignore rules.
pub const GIT_TREE: &[(&str, &[u8])] = &[
    (".gitignore", b"hidden/\nroot-only.rs\n"),
    (".git/info/exclude", b"local.rs\n"),
    ("local.rs", b""),
    ("root-only.rs", b""),
    ("ordinary.rs", b""),
    ("nested/.gitignore", b"*.rs\n"),
    ("nested/tracked.rs", b""),
    ("nested/untracked.rs", b""),
    ("hidden/pkg/.gitignore", b"private.rs\n"),
    ("hidden/pkg/private.rs", b""),
    ("hidden/pkg/root-only.rs", b""),
];

/// Files added to the root repository even though ignore rules match them.
pub const TRACKED: [&str; 2] = ["nested/tracked.rs", "root-only.rs"];

/// Nested rules affect untracked files. Root exclusions still filter the tracked listing.
pub fn git_tree(source: &(impl SourceDiscovery + SourceIgnore), root: &Path) {
    let mut config = ScanConfig::default();
    let default = source.build_default_ignore(root);
    assert!(default("local.rs"));
    assert!(!default("ordinary.rs"));
    let mut paths = source.scan_directory(root, &config);
    paths.sort();
    assert_eq!(paths, ["nested/tracked.rs", "ordinary.rs"]);
    config.include_ignored.push("hidden/".into());
    let mut opted = source.scan_directory(root, &config);
    opted.sort();
    assert_eq!(opted, ["hidden/pkg/root-only.rs", "nested/tracked.rs", "ordinary.rs"]);
}

/// The first link names a regular file, the second has no target.
pub const LINKS: [(&str, &str); 2] = [("alias.rs", "real.rs"), ("broken.rs", "absent.rs")];

/// A walk follows file links and omits dangling links. Reads use the target's bytes.
pub fn links(source: &(impl SourceDiscovery + SourceRead + SourceScope), root: &Path) {
    let config = ScanConfig::default();
    let mut paths = source.scan_directory(root, &config);
    paths.sort();
    assert_eq!(paths, ["alias.rs", "real.rs"]);
    let real = source.path_within_root(root, "real.rs").unwrap();
    assert_eq!(source.path_within_root(root, "alias.rs"), Some(real));
    assert!(!source.exists(&root.join("broken.rs")));
    assert!(source.exists(&root.join("alias.rs")));
    assert!(!source.entry_missing(&root.join("broken.rs")));
    assert!(!source.entry_missing(&root.join("escape.txt")));
    assert_eq!(source.path_within_root(root, "broken.rs"), None);
    assert_eq!(source.path_within_root(root, "escape.txt"), None);
    assert_eq!(source.read_unbounded_source(&root.join("alias.rs")).unwrap(), b"target");
    let read = source.read_bounded_source(&root.join("alias.rs")).unwrap();
    assert_eq!(read.bytes.as_deref(), Some(b"target".as_slice()));
    assert_eq!(source.stat(&root.join("real.rs")).unwrap(), read.stat);
    assert_eq!(source.would_index(root, Path::new("broken.rs"), &config), IndexAnswer::Missing);
}
