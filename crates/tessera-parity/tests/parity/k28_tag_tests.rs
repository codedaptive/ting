//! unresolved tagging: evidence comes from the right set's `status/*` answers (`**Pending resolution:**` is
//! unresolved references, `no search sidecar` is no sidecar). A callers, callees or impact Differs is tagged
//! `unresolved (unresolved references)` with unresolved evidence when the right answer has fewer non-blank lines than
//! the left; a search Differs is tagged `unresolved (search missing results)` with either evidence and fewer right
//! lines, an empty right answer included. Anything else carries no tag.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::difference::Difference;
use crate::k28_tag::k28_tag;

const UNRESOLVED: &str = "**Ting Status**\n**Pending resolution:** ⚠ 12 references are waiting\n";
const NO_SIDECAR: &str = "**Ting Status**\nSearch: no search sidecar (LIKE and fuzzy search only)\n";
const HEALTHY: &str = "**Ting Status**\nSearch: FTS5 sidecar ready\n";
const REFS: &str = "unresolved (unresolved references)";
const SEARCH: &str = "unresolved (search missing results)";

/// The pair of sets for one answer `tool/q`, with `status` as the right set's status answer (None: no status answer).
fn sets(tool: &str, left: &str, right: &str, status: Option<&str>) -> (AnswerSet, AnswerSet) {
    let mut l = AnswerSet::new();
    let mut r = AnswerSet::new();
    l.insert(AnswerKey::new(tool, "q"), left.to_string());
    r.insert(AnswerKey::new(tool, "q"), right.to_string());
    if let Some(text) = status {
        l.insert(AnswerKey::new("status", "text"), HEALTHY.to_string());
        r.insert(AnswerKey::new("status", "text"), text.to_string());
    }
    (l, r)
}

fn differs(tool: &str) -> Difference {
    Difference::Differs {
        key: AnswerKey::new(tool, "q"),
        line: 2,
        left: "b".into(),
        right: String::new(),
    }
}

fn tag(tool: &str, left: &str, right: &str, status: Option<&str>) -> Option<&'static str> {
    let (l, r) = sets(tool, left, right, status);
    k28_tag(&differs(tool), &l, &r)
}

fn k28_unresolved_evidence_tags_callers_callees_and_impact_with_fewer_right_lines() {
    for tool in ["callers", "callees", "impact"] {
        assert_eq!(
            tag(tool, "a\nb\nc\n", "a\n", Some(UNRESOLVED)),
            Some(REFS),
            "{tool}"
        );
    }
}

fn k28_no_sidecar_alone_does_not_tag_callers() {
    assert_eq!(tag("callers", "a\nb\nc\n", "a\n", Some(NO_SIDECAR)), None);
}

fn k28_search_is_tagged_with_either_evidence_and_fewer_right_lines() {
    assert_eq!(tag("search", "a\nb\n", "a\n", Some(UNRESOLVED)), Some(SEARCH));
    assert_eq!(tag("search", "a\nb\n", "a\n", Some(NO_SIDECAR)), Some(SEARCH));
}

fn k28_search_with_an_empty_right_answer_is_tagged() {
    assert_eq!(tag("search", "a\nb\n", "", Some(NO_SIDECAR)), Some(SEARCH));
}

fn k28_without_evidence_nothing_is_tagged() {
    assert_eq!(tag("callers", "a\nb\nc\n", "a\n", Some(HEALTHY)), None);
    assert_eq!(tag("search", "a\nb\n", "", Some(HEALTHY)), None);
    assert_eq!(tag("callers", "a\nb\nc\n", "a\n", None), None);
}

fn k28_evidence_is_read_from_the_right_sets_status_only() {
    let (mut l, mut r) = sets("callers", "a\nb\nc\n", "a\n", None);
    l.insert(AnswerKey::new("status", "text"), UNRESOLVED.to_string());
    r.insert(AnswerKey::new("status", "text"), HEALTHY.to_string());
    assert_eq!(k28_tag(&differs("callers"), &l, &r), None);
}

fn k28_evidence_in_any_status_answer_counts() {
    let (l, mut r) = sets("impact", "a\nb\n", "a\n", Some(HEALTHY));
    r.insert(AnswerKey::new("status", "other"), UNRESOLVED.to_string());
    assert_eq!(k28_tag(&differs("impact"), &l, &r), Some(REFS));
}

fn k28_equal_or_more_right_lines_are_not_tagged() {
    assert_eq!(tag("callers", "a\nb\n", "x\ny\n", Some(UNRESOLVED)), None);
    assert_eq!(tag("callees", "a\n", "x\ny\n", Some(UNRESOLVED)), None);
    assert_eq!(tag("search", "a\nb\n", "x\ny\n", Some(NO_SIDECAR)), None);
    assert_eq!(tag("search", "a\n", "x\ny\nz\n", Some(UNRESOLVED)), None);
}

fn k28_counts_non_blank_lines_only() {
    // Same non-blank count, more raw lines on the right: no tag.
    assert_eq!(tag("callers", "a\n\n\nb\n", "a\nb\n\n\n\n", Some(UNRESOLVED)), None);
    // Fewer non-blank lines on the right although it has more raw lines: tagged.
    assert_eq!(tag("callers", "a\nb\n", "a\n\n\n\n\n", Some(UNRESOLVED)), Some(REFS));
}

fn k28_other_tools_are_never_tagged() {
    for tool in ["files", "node", "status", "explore"] {
        assert_eq!(tag(tool, "a\nb\nc\n", "", Some(UNRESOLVED)), None, "{tool}");
        assert_eq!(tag(tool, "a\nb\nc\n", "", Some(NO_SIDECAR)), None, "{tool}");
    }
}

fn k28_only_a_differs_is_tagged() {
    let (l, mut r) = sets("callers", "a\nb\n", "a\n", Some(UNRESOLVED));
    r.remove(&AnswerKey::new("callers", "q"));
    let missing = Difference::MissingRight {
        key: AnswerKey::new("callers", "q"),
    };
    assert_eq!(k28_tag(&missing, &l, &r), None);
}

case_table! {
    k28_unresolved_evidence_tags_callers_callees_and_impact_with_fewer_right_lines,
    k28_no_sidecar_alone_does_not_tag_callers,
    k28_search_is_tagged_with_either_evidence_and_fewer_right_lines,
    k28_search_with_an_empty_right_answer_is_tagged,
    k28_without_evidence_nothing_is_tagged,
    k28_evidence_is_read_from_the_right_sets_status_only,
    k28_evidence_in_any_status_answer_counts,
    k28_equal_or_more_right_lines_are_not_tagged,
    k28_counts_non_blank_lines_only,
    k28_other_tools_are_never_tagged,
    k28_only_a_differs_is_tagged,
}
