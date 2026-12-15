use shared::test_support::TempDir;
use source_files::scan_directory_with_options;
use shared_model::ScanConfig;
use std::fs;

#[test]
fn applies_each_folders_gitignore_to_its_own_subtree() {
    let temp = TempDir::new("walk");
    let root = temp.path.as_path();
    for rel in
        ["app/src/keep.ts", "app/src/skip.ts", "other/src/skip.ts", ".git/objects/pack.ts", "dist/x.ts", "README"]
    {
        fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
        fs::write(root.join(rel), "x").unwrap();
    }
    fs::write(root.join("app/.gitignore"), "src/skip.ts\n").unwrap();
    let mut files = scan_directory_with_options(root, &ScanConfig::default(), None, None);
    files.sort();
    assert_eq!(files, ["app/src/keep.ts", "other/src/skip.ts"]);
}

#[test]
fn forced_paths_and_pruned_siblings() {
    let temp = TempDir::new("held");
    let root = &temp.path;
    let mut config = ScanConfig::default();
    let mut stats = source_data::ScanSkipStats::default();
    assert!(scan_directory_with_options(root, &config, None, Some(&mut stats)).is_empty());
    assert_eq!(stats.ignored_paths, 0);
    for file in ["hidden/yes.rs", "hidden/no.rs", "hidden/a.txt", "node_modules/x.rs"] {
        fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
        fs::write(root.join(file), "").unwrap();
    }
    config.include = vec!["hidden/".into(), "node_modules/".into()];
    config.exclude = vec!["hidden/no.rs".into()];
    let mut events = Vec::new();
    let mut report = |n, path: &str| events.push((n, path.to_owned()));
    fs::write(root.join(".gitignore"), "hidden/\n").unwrap();
    let paths = scan_directory_with_options(root, &config, Some(&mut report), Some(&mut stats));
    assert_eq!(paths, ["hidden/yes.rs"]);
    assert!(events.is_empty());
    assert_eq!((stats.ignored_paths, stats.ignored_data), (3, 3));
}
