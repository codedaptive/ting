// codechi:test zut
use super::deep_script_directories::deep_script_directories;

fn files(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| p.to_string()).collect()
}

// Fork frameworks/package-deps.ts:104-117: depth 3 and down, shallowest first, sorted within a level.
#[test]
fn zut_lists_deep_directories_shallowest_first_and_sorted() {
    let found = deep_script_directories(&files(&["z/y/x/w/app.ts", "b/c/d/main.svelte"]));
    assert_eq!(found, ["b/c/d/", "z/y/x/", "z/y/x/w/"]);
}

// Fork frameworks/package-deps.ts:21,105.
#[test]
fn zut_skips_non_script_files_and_node_modules() {
    let found = deep_script_directories(&files(&["a/b/c/readme.md", "a/node_modules/c/d.js"]));
    assert!(found.is_empty());
}
