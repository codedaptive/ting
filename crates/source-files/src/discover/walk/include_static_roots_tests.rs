// codechi:test zut
use crate::discover::include_static_roots;

fn roots(patterns: &[&str]) -> Vec<String> {
    include_static_roots(&patterns.iter().map(|p| p.to_string()).collect::<Vec<_>>())
}

#[test]
fn takes_each_patterns_literal_folders() {
    assert_eq!(roots(&["Tools/"]), ["Tools/"]);
    assert_eq!(roots(&["Tools/**"]), ["Tools/"]);
    assert_eq!(roots(&["/src/local/file.ts"]), ["src/local/"]);
    assert_eq!(roots(&["a/b/", "a/"]), ["a/"]);
    assert_eq!(roots(&["a/", "a/", "b/*.ts"]), ["a/", "b/"]);
}

#[test]
fn walks_the_whole_tree_for_a_leading_glob_or_a_root_file() {
    assert_eq!(roots(&["a/", "**/*.ts"]), [""]);
    assert_eq!(roots(&["top.ts"]), [""]);
}
