use source_data::*;

#[test]
fn defaults() {
    let config = ScanConfig::<String>::default();
    assert!(config.include.is_empty() && config.exclude.is_empty() && config.include_ignored.is_empty());
    assert!(config.overrides.is_empty());
    assert_eq!(config.index_folder, ".ccting");
    let stats = ScanSkipStats::default();
    assert!(stats.unsupported_by_extension.is_empty());
    assert_eq!(
        (
            stats.passed_over_code,
            stats.passed_over_data,
            stats.ignored_paths,
            stats.ignored_data
        ),
        (0, 0, 0, 0)
    );
}

#[test]
fn answers() {
    use IndexAnswer::*;
    for (answer, phrase) in [
        (Indexed, "indexed"),
        (OutsideRoot, "outside the project root"),
        (Missing, "no file at this path"),
        (NotAFile, "not a file"),
        (Excluded, "excluded by the project's exclude patterns"),
        (Ignored, "ignored by discovery (.gitignore, a built-in default, a .git or index folder, a folder already walked under another path, or not listed by git)"),
        (NotSource, "not a language Ting parses"),
    ] {
        assert_eq!(answer.to_string(), phrase);
    }
}

#[test]
fn snapshot_and_paths() {
    let settings = ParsedConfig::<String>::default();
    assert_eq!(settings.scan, ScanConfig::default());
    assert!(settings.deprioritize.is_empty());
    let mut paths = UniquePaths::default();
    assert!(paths.seen.is_empty() && paths.order.is_empty());
    for item in ["z", "a", "z", "A", "", ""] {
        paths.insert(item.into());
    }
    assert_eq!(paths.order, ["z", "a", "A", ""]);
    assert_eq!(paths.seen, paths.order.into_iter().collect());
}
