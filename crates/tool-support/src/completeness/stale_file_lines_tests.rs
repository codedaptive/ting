// codechi:test zut
use super::*;

#[test]
fn stale_file_lines_lists_each_path_in_order() {
    let rows: [(&[&str], &str); 3] = [
        (&[], ""),
        (&["src/a.rs"], "Stale: src/a.rs"),
        (
            &["src/f.ts", "src/a.ts", "src/b.ts", "src/c.ts", "src/d.ts", "src/e.ts"],
            "Stale: src/f.ts\nStale: src/a.ts\nStale: src/b.ts\nStale: src/c.ts\nStale: src/d.ts\nStale: src/e.ts",
        ),
    ];
    for (paths, expected) in rows {
        let stale: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        assert_eq!(stale_file_lines(&stale), expected, "{paths:?}");
    }
}
