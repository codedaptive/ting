use crate::{SourceIgnore, SourceRead, SourceRepositories, SourceSettings, SourceSettingsWrite};
use source_data::PROJECT_CONFIG_FILENAME;
use shared_model::ScanConfig;
use std::{io::ErrorKind, path::Path};

/// Check root defaults, project rules, explicit includes and embedded repository boundaries.
pub fn ignores<S: SourceIgnore + ?Sized>(source: &S, root: &Path) {
    let default = source.build_default_ignore(root);
    assert!(default("hidden/a.rs"));
    assert!(default("node_modules/a.js"));
    assert!(!default("src/a.rs"));
    let config = ScanConfig {
        include: vec!["keep/".into(), "node_modules/".into()],
        exclude: vec!["keep/no.rs".into()],
        ..Default::default()
    };
    let scope = source.build_scope_ignore(root, &config, None);
    assert!(scope("hidden/a.rs"));
    assert!(scope("node_modules/a.js"));
    assert!(scope("keep/no.rs"));
    assert!(!scope("keep/yes.rs"));
    assert!(!scope("keep/"));
    let embedded = source.build_scope_ignore(root, &config, Some(&["hidden/pkg/".into()]));
    assert!(!embedded("hidden/"));
    assert!(!embedded("hidden/pkg/a.rs"));
    assert!(embedded("hidden/pkg/private.rs"));
}

/// Create these repositories inside a fresh copy of the shared project.
pub const REPOS: [&str; 4] = ["", "src/pkg", "hidden/lib", "node_modules/dep"];

/// Check visible, ignored and explicitly enabled repositories.
pub fn repositories<S: SourceRepositories + ?Sized>(source: &S, root: &Path) {
    let mut config = ScanConfig::default();
    assert!(source
        .discover_embedded_repo_roots(&root.join("missing"), &config)
        .is_empty());
    assert!(source
        .find_unindexed_ignored_repos(&root.join("missing"), &config)
        .is_empty());
    assert_eq!(source.discover_embedded_repo_roots(root, &config), ["src/pkg/"]);
    assert_eq!(source.find_unindexed_ignored_repos(root, &config), ["hidden/lib/"]);
    config.include_ignored.push("hidden/".into());
    let mut roots = source.discover_embedded_repo_roots(root, &config);
    roots.sort();
    assert_eq!(roots, ["hidden/lib/", "src/pkg/"]);
    assert!(source.find_unindexed_ignored_repos(root, &config).is_empty());
}

/// Check successful edits, fresh files, invalid JSON and failed writes.
pub fn edit_settings<S: SourceSettingsWrite + SourceSettings + SourceRead + ?Sized>(source: &mut S, root: &Path) {
    assert_eq!(source.add_include_ignored_patterns(root, &[]).unwrap(), 0);
    let patterns = ["sub/".to_owned(), "next/".into(), "next/".into()];
    assert_eq!(source.load_scan_config(root).include_ignored, ["sub/", "repo/"]);
    assert_eq!(source.add_include_ignored_patterns(root, &patterns).unwrap(), 1);
    assert_eq!(source.add_include_ignored_patterns(root, &patterns).unwrap(), 0);
    let scan = source.load_scan_config(root);
    assert_eq!(scan.include_ignored, ["sub/", "repo/", "next/"]);
    assert_eq!(scan.include, ["keep/", "also/"]);
    for dir in ["src", "other"] {
        let path = root.join(dir);
        assert_eq!(source.add_include_ignored_patterns(&path, &patterns).unwrap(), 2);
        assert_eq!(source.load_scan_config(&path).include_ignored, ["sub/", "next/"]);
    }
    let preserve = root.join("preserve");
    assert_eq!(
        source.add_include_ignored_patterns(&preserve, &["a/".into()]).unwrap(),
        0
    );
    let updated = source
        .read_bounded_source(&preserve.join(PROJECT_CONFIG_FILENAME))
        .unwrap();
    let text = String::from_utf8(updated.bytes.unwrap()).unwrap();
    assert!(text.contains(r#""x": "\ud800""#));
    assert!(text.ends_with("}\n"));
    assert_eq!(source.load_scan_config(&preserve).include_ignored, ["a/", "a/"]);
    let broken = root.join("broken");
    assert_eq!(
        source.add_include_ignored_patterns(&broken, &[]).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(
        source
            .read_bounded_source(&broken.join(PROJECT_CONFIG_FILENAME))
            .unwrap()
            .bytes
            .unwrap(),
        b"{"
    );
    assert_eq!(
        source
            .add_include_ignored_patterns(&root.join("missing"), &[])
            .unwrap_err()
            .kind(),
        ErrorKind::NotFound
    );
}

/// Check a project with 101 ignored child repositories under hidden/.
pub fn suggestion_limit<S: SourceRepositories + ?Sized>(source: &S, root: &Path) {
    let offered = source.find_unindexed_ignored_repos(root, &ScanConfig::default());
    assert_eq!(offered.len(), 100);
    assert_eq!(offered.iter().collect::<std::collections::HashSet<_>>().len(), 100);
    assert!(offered
        .iter()
        .all(|name| name.starts_with("hidden/") && name.ends_with('/')));
}
