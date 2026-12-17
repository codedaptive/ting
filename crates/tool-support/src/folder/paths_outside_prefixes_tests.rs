// codechi:test zut
use super::paths_outside_prefixes::paths_outside_prefixes;

#[test]
fn counts_the_paths_no_prefix_holds() {
    let paths = ["inside", "inside/a.rs", "inside/deep/b.rs", "insider/a.rs", "outside/c.rs", "top.rs"];
    let rows: [(&str, &[&str], usize); 7] = [
        ("the whole repository", &[""], 0),
        ("no prefixes", &[], 6),
        ("a folder by whole components", &["inside"], 3),
        ("a file prefix", &["top.rs"], 5),
        ("two folders", &["inside", "outside"], 2),
        ("nested prefixes", &["inside", "inside/deep"], 3),
        ("only the nested one", &["inside/deep"], 5),
    ];
    for (case, prefixes, expected) in rows {
        let prefixes: Vec<String> = prefixes.iter().map(|prefix| prefix.to_string()).collect();
        assert_eq!(paths_outside_prefixes(paths, &prefixes), expected, "{case}");
    }
}
