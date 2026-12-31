// codechi:test zut
use super::vb_ends_with;

// Fork vbnet-receivers.ts:737-740: `tail` is the end of `full`.
#[test]
fn zut_vb_ends_with_matches_the_tail_only() {
    let rows: [(&[&str], &[&str], bool); 5] = [
        (&["api", "base"], &["base"], true),
        (&["api", "base"], &["api", "base"], true),
        (&["api", "base"], &[], true),
        (&["api", "base"], &["api"], false),
        (&["base"], &["api", "base"], false),
    ];
    for (full, tail, want) in rows {
        let full: Vec<String> = full.iter().map(|s| s.to_string()).collect();
        let tail: Vec<String> = tail.iter().map(|s| s.to_string()).collect();
        assert_eq!(vb_ends_with(&full, &tail), want, "{full:?} {tail:?}");
    }
}
