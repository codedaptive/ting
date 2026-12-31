// codechi:test zut
use super::*;

#[test]
fn stale_block_is_the_stale_lines_with_a_closing_newline() {
    let rows: [(&[&str], &str); 3] = [(&[], ""), (&["a"], "Stale: a\n"), (&["a", "b"], "Stale: a\nStale: b\n")];
    for (paths, expected) in rows {
        let stale: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        assert_eq!(stale_block(&stale), expected, "{paths:?}");
    }
}
