// codechi:test zut
use super::merged_paths::merged_paths;

#[test]
fn merges_watch_paths_or_absorbs_them_into_a_full_scan() {
    for (label, waiting, new, expected) in [
        ("waiting full scan", vec![], vec!["a"], None),
        ("both full scan", vec![], vec![], None),
        ("new full scan", vec!["a"], vec![], Some(vec![])),
        ("subset", vec!["a", "b"], vec!["a"], None),
        ("duplicates only", vec!["a"], vec!["a", "a"], None),
        ("sorted union", vec!["z", "a", "z"], vec!["c", "a", "c"], Some(vec!["a", "c", "z"])),
    ] {
        let strings = |paths: Vec<&str>| paths.into_iter().map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(merged_paths(&strings(waiting), &strings(new)), expected.map(strings), "{label}");
    }
}
