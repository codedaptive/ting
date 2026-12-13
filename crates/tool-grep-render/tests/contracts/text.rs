use crate::fixtures::{group, result};
use tool_grep_render::format_grep_result;
use tool_grep_index::result::{GrepGroup, GrepHit};
use tool_support::text_search::GrepTruncated;
use shared::PROGRAM_NAME;
#[test]
fn cut_surrogate_is_replaced_on_the_text_line() {
    let mut g = group("a", "f", "L1-L1", 0, &[(1, "prefix")]);
    g.hits[0].cut_surrogate = Some(0xd83d);
    let rendered = format_grep_result(&result("x", 1, vec![g], false));
    assert!(rendered.ends_with("  L1: prefix�\n"), "{rendered}");
}

#[test]
fn truncation_module_stale_and_questionable_headers() {
    let mut symbol = group("a", "f", "L1-L2", 3, &[(1, "one")]);
    symbol.questionable_in_degree = Some(2);
    let module = GrepGroup {
        symbol: None,
        path: "a".into(),
        in_degree: 0,
        hits: vec![GrepHit {
            line: 3,
            text: "module".into(),
            cut_surrogate: None,
        }],
        questionable_in_degree: None,
        stale: false,
    };
    let stale = GrepGroup {
        symbol: None,
        path: "b".into(),
        in_degree: 0,
        hits: vec![GrepHit {
            line: 4,
            text: "changed".into(),
            cut_surrogate: None,
        }],
        questionable_in_degree: None,
        stale: true,
    };
    let mut r = result("x", 4, vec![symbol, module, stale], true);
    r.truncated = GrepTruncated { files: 1, hits: 2 };
    assert_eq!(format_grep_result(&r), format!("\"x\" — 3 hits in 3 symbols across 2 files (searched 4 indexed files)\n(truncated: 2 more hits beyond the cap, 1 indexed file unreadable — narrow with --in or refine the pattern)\n\nf · method · a:L1-L2 · 3 in-edges (2 questionable)\n  L1: one\n\na (module level) · 0 in-edges\n  L3: module\n\nb (changed since indexed, not attributed; run {PROGRAM_NAME} sync)\n  L4: changed\n"));
    r.truncated = GrepTruncated { files: 2, hits: 1 };
    assert!(format_grep_result(&r).contains("(truncated: 1 more hit beyond the cap, 2 indexed files unreadable — narrow with --in or refine the pattern)"));
}
