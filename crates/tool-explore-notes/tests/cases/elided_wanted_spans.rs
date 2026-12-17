use ::shared_model::NodeKind;
use tool_explore_notes::*;
#[test]
fn invalid_ranges_are_never_a_completeness_claim() {
    let w = ExploreWantedSpan {
        name: "f".into(),
        kind: NodeKind::Function.to_string(),
        start: 0,
        end: 0,
        importance: 1.0,
        spine: false,
        qualified_name: None,
    };
    assert!(elided_wanted_spans(&[w], &[]).is_empty());
}

#[test]
fn elided_names_lead_more_frequent_filler() {
    let r = bias_header_symbols(
        &["noise(method)".into(), "noise(method)".into()],
        &[ElidedSymbolRef { name: "wanted".into(), kind: NodeKind::Method.to_string(), start_line: 10 }],
        1,
    );
    assert_eq!(r.shown, ["wanted(method)"]);
    assert_eq!(r.omitted, 1);
}
