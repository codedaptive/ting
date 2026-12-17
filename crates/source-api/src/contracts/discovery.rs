use shared_model::Language;
use crate::SourceDiscovery;
use source_data::ScanSkipStats;
use shared_model::ScanConfig;
use std::path::Path;

/// Check exclusions, includes, overrides, nested names, progress and cumulative counts.
pub fn discovery<S: SourceDiscovery + ?Sized>(source: &S, root: &Path) {
    let config = ScanConfig {
        include: vec!["keep/".into()],
        exclude: vec!["skip/".into()],
        overrides: [(".extra".into(), Language::Rust)].into(),
        ..Default::default()
    };
    for dir in ["missing", "broken"] {
        assert!(source.scan_directory(&root.join(dir), &config).is_empty());
    }
    let mut progress = Vec::new();
    let mut report = |n, path: &str| progress.push((n, path.to_owned()));
    let mut stats = ScanSkipStats {
        passed_over_data: 7,
        ignored_paths: 2,
        ..Default::default()
    };
    let mut paths = source.scan_directory_with_options(root, &config, Some(&mut report), Some(&mut stats));
    let mut plain = source.scan_directory(root, &config);
    plain.sort();
    paths.sort();
    assert_eq!(plain, paths);
    assert_eq!(
        paths,
        [
            "keep/yes.rs",
            "src/main.rs",
            "src/tool.EXTRA",
            "theme/layout/theme.liquid",
            "theme/templates/card.json"
        ]
    );
    let mut events = Vec::new();
    for (i, (n, path)) in progress.into_iter().enumerate() {
        assert_eq!(n, i + 1);
        events.push(path);
    }
    events.sort();
    assert_eq!(events, paths[1..]);
    assert_eq!(stats.unsupported_by_extension[".txt"], 1);
    assert_eq!(
        stats.passed_over_data,
        7 + stats.unsupported_by_extension.values().sum::<usize>()
    );
    assert_eq!(stats.ignored_paths, 5);
    assert_eq!(stats.ignored_data, 3);
}

/// Check scan membership and the reason each unlisted path is absent.
pub fn scope<S: crate::SourceScope + ?Sized>(source: &S, root: &Path) {
    use source_data::IndexAnswer::*;
    let config = ScanConfig {
        exclude: vec!["skip/".into()],
        ..Default::default()
    };
    assert_eq!(source.would_index(root, &root.join("src/main.rs"), &config), Indexed);
    assert_eq!(source.would_index(root, root, &config), NotAFile);
    for (path, expected) in [
        ("src/./main.rs", Indexed),
        ("src/../src/main.rs", Indexed),
        ("../outside", OutsideRoot),
        ("absent.rs", Missing),
        ("src", NotAFile),
        ("skip/no.rs", Excluded),
        ("hidden/no.rs", Ignored),
        ("notes.txt", NotSource),
    ] {
        assert_eq!(source.would_index(root, Path::new(path), &config), expected, "{path}");
    }
}
