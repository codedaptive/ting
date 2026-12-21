// codechi:test zut
use super::grep_cut_line::grep_cut_line;
use ::tool_grep::grep::result::GrepResult;
use ::tool_support::text_search::GrepTruncated;

#[test]
fn zut_grep_cut_line() {
    for (total_hits, hits, expected) in [
        (300, 0, None),
        (300, 1, Some("Showing 300 of 301 hits; pass --limit 301 to show all.")),
        (5, 20, Some("Showing 5 of 25 hits; pass --limit 25 to show all.")),
    ] {
        let result = GrepResult {
            pattern: "needle".into(),
            files_searched: 1,
            total_hits,
            groups: vec![],
            truncated: GrepTruncated { files: 0, hits },
            saved: None,
            strict: false,
        };
        assert_eq!(grep_cut_line(&result).as_deref(), expected, "{total_hits} shown, {hits} dropped");
    }
}
