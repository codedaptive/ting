use search_api::MissRead;
use ::tool_support_project::test_project::{node, TestProject};
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

fn with_text(id: &str, name: &str, docstring: &str) -> Node {
    Node {
        name: name.into(),
        docstring: Some(docstring.into()),
        ..node(id, NodeKind::Function, "src/a.rs", Language::Rust)
    }
}

fn rit_words_are_lowercased_and_matched_by_a_live_segment_or_by_full_text() {
    let dir = TestProject::with_rows(
        "miss-segments",
        &[
            with_text("f1", "ParseConfig", ""),
            with_text("f2", "render", "frobnicate the widget"),
        ],
        &[],
        &[],
        true,
    );
    let found = dir
        .open()
        .explore_miss_diagnostics("Parse frobnicate ZZmissing parse")
        .unwrap();
    assert_eq!(found.matched, vec!["parse", "frobnicate"]);
    assert_eq!(found.unmatched, vec!["zzmissing"]);
    assert!(found.full_text);
    assert!(!found.limited);
    assert_eq!(found.candidates, vec!["ParseConfig"]);
}

fn rit_without_a_sidecar_full_text_is_unavailable_and_segments_still_explain() {
    let dir = TestProject::with_rows(
        "miss-no-sidecar",
        &[with_text("f1", "ParseConfig", "")],
        &[],
        &[],
        false,
    );
    let found = dir
        .open()
        .explore_miss_diagnostics("parse zzmissing")
        .unwrap();
    assert_eq!(found.matched, vec!["parse"]);
    assert_eq!(found.unmatched, vec!["zzmissing"]);
    assert!(!found.full_text);
    assert_eq!(found.candidates, vec!["ParseConfig"]);
}

fn rit_more_than_sixteen_words_are_checked_and_the_rest_are_flagged() {
    let dir = TestProject::with_rows(
        "miss-limit",
        &[with_text("f1", "ParseConfig", "")],
        &[],
        &[],
        true,
    );
    let query = (0..17)
        .map(|i| format!("zqw{i:02}"))
        .collect::<Vec<_>>()
        .join(" ");
    let found = dir.open().explore_miss_diagnostics(&query).unwrap();
    assert!(found.limited);
    assert!(found.matched.is_empty());
    assert_eq!(found.unmatched.len(), 16);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_words_are_lowercased_and_matched_by_a_live_segment_or_by_full_text,
        rit_without_a_sidecar_full_text_is_unavailable_and_segments_still_explain,
        rit_more_than_sixteen_words_are_checked_and_the_rest_are_flagged,
    );
}
