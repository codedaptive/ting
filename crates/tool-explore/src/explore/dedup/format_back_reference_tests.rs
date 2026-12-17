// codechi:test rit
use super::*;
use crate::explore::session::ExploreLineRange;
#[test]
fn whole_and_partial_pointers_name_the_actual_source_ranges() {
    let ranges = [
        ExploreLineRange { start: 12, end: 40 },
        ExploreLineRange { start: 90, end: 90 },
    ];
    let head = "> **Already sent earlier in this conversation:** `a.rs` L12-40, L90 (foo, bar)";
    let symbols = ["foo".into(), "bar".into()];
    assert_eq!(format_back_reference("a.rs",&ranges,&symbols,false), format!("{head} — unchanged on disk since, so that copy is still exact and is not repeated here. Use it from your context; do NOT Read this file."));
    assert_eq!(format_back_reference("a.rs",&ranges,&symbols,true), format!("{head} — unchanged on disk since, so that copy is still exact. Only the NEW lines are shown below; scroll back for the rest. Do NOT Read this file."));
}
#[test]
fn long_pointers_cap_names_and_spans_without_silent_omissions() {
    let ranges = (1..=6)
        .map(|i| ExploreLineRange {
            start: i * 10,
            end: i * 10,
        })
        .collect::<Vec<_>>();
    let names = (1..=7).map(|i| format!("n{i}")).collect::<Vec<_>>();
    let text = format_back_reference("a.rs", &ranges, &names, false);
    assert!(text.contains("L10, L20, L30, L40, +2 more spans"));
    assert!(text.contains("(n1, n2, n3, n4, n5, +2 more)"));
}
