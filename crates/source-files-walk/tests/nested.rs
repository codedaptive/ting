use ccvcslib::GitVcs;
use shared::test_support::TempDir;
use source_files_paths::ScanConfig;
use source_files_walk::scan_directory_walk;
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
    let mut files = scan_directory_walk(&GitVcs::default(), root, &ScanConfig::default(), None, None);
    files.sort();
    assert_eq!(files, ["app/src/keep.ts", "other/src/skip.ts"]);
}
