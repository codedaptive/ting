//! The known-differences list on hand-made differences: a difference in an answer a row names is known, anything else is a
//! failure, and a row handled by normalising excuses nothing at comparison time.
use crate::known_difference::KnownDifference;
use crate::missing::missing;
use crate::split_known::split_known;

fn row(id: &str, answers: &[&str], normalise: Option<(&str, &str)>) -> KnownDifference {
    KnownDifference {
        id: id.into(),
        normalise: normalise.map(|(a, b)| (a.into(), b.into())),
        answers: answers.iter().map(|a| a.to_string()).collect(),
        json_key: None,
        where_shown: "w".into(),
        difference: "d".into(),
        reason: "kernel".into(),
        source: "s".into(),
    }
}

fn zut_a_difference_in_a_named_answer_is_known_with_the_rows_id_and_reason() {
    let (failures, excused) = split_known(
        vec![missing("search", "type")],
        &[row("3", &["search/type@swift"], None)],
        "swift",
    );
    assert!(failures.is_empty());
    assert_eq!(
        excused,
        vec![(missing("search", "type"), "#3 kernel".to_string())]
    );
}

fn zut_a_difference_no_row_names_is_a_failure() {
    let (failures, excused) = split_known(
        vec![missing("search", "other")],
        &[row("3", &["search/type@swift"], None)],
        "swift",
    );
    assert_eq!(failures, vec![missing("search", "other")]);
    assert!(excused.is_empty());
}

fn zut_a_row_for_another_language_excuses_nothing() {
    let (failures, _) = split_known(
        vec![missing("search", "type")],
        &[row("3", &["search/type@rust"], None)],
        "swift",
    );
    assert_eq!(failures.len(), 1);
}

fn zut_star_parts_match_any_tool_query_or_language() {
    let known = [
        row("3", &["*/*@swift"], None),
        row("2", &["explore/*@*"], None),
    ];
    let diffs = vec![missing("node", "a"), missing("explore", "b/c")];
    let (failures, excused) = split_known(diffs.clone(), &known, "swift");
    assert!(failures.is_empty());
    assert_eq!(excused.len(), 2);
    let (failures, _) = split_known(diffs, &known, "corpus");
    assert_eq!(failures, vec![missing("node", "a")]);
}

fn zut_rows_naming_no_answer_and_normalised_rows_excuse_nothing() {
    let known = [
        row("2", &[], None),
        row("5", &[], Some(("ccting.db", "codegraph.db"))),
        row("36", &[], Some((".ccting/", ".codegraph/"))),
    ];
    let diffs = vec![missing("a", "1"), missing("b", "2")];
    let (failures, excused) = split_known(diffs.clone(), &known, "swift");
    assert_eq!(failures, diffs);
    assert!(excused.is_empty());
}

case_table! {
    zut_a_difference_in_a_named_answer_is_known_with_the_rows_id_and_reason,
    zut_a_difference_no_row_names_is_a_failure,
    zut_a_row_for_another_language_excuses_nothing,
    zut_star_parts_match_any_tool_query_or_language,
    zut_rows_naming_no_answer_and_normalised_rows_excuse_nothing,
}
