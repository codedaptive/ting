use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::correct_answer::CorrectAnswer;
use crate::split_unchecked_correct::split_unchecked_correct;

fn entry(id: &str, tool: &str, query: &str) -> CorrectAnswer {
    CorrectAnswer {
        id: id.into(),
        answer: AnswerKey::new(tool, query),
        under: "nodes".into(),
        fields: vec![("name".into(), id.into())],
    }
}

fn text_entry(id: &str, query: &str) -> CorrectAnswer {
    let mut result = entry(id, "node", query);
    result.under = "mcp-text".into();
    result
}

fn forms_json_skipped_selects_only_the_available_text_form() {
    let skipped = BTreeMap::from([(AnswerKey::new("node", "json"), "no json".into())]);
    assert_eq!(
        split_unchecked_correct(
            vec![entry("fact", "node", "json"), text_entry("fact", "text")],
            &skipped,
        ),
        (vec![text_entry("fact", "text")], vec![]),
    );
}

fn forms_neither_skipped_selects_only_the_first_form() {
    assert_eq!(
        split_unchecked_correct(
            vec![entry("fact", "node", "json"), text_entry("fact", "text")],
            &BTreeMap::new(),
        ),
        (vec![entry("fact", "node", "json")], vec![]),
    );
}

fn forms_all_skipped_reports_first_form_and_its_reason_once() {
    let skipped = BTreeMap::from([
        (AnswerKey::new("node", "json"), "no json".into()),
        (AnswerKey::new("node", "text"), "no text".into()),
    ]);
    assert_eq!(
        split_unchecked_correct(
            vec![entry("fact", "node", "json"), text_entry("fact", "text")],
            &skipped,
        ),
        (vec![], vec![(entry("fact", "node", "json"), "no json".into())]),
    );
}

fn forms_outputs_follow_first_id_appearance_not_selected_form_order() {
    let skipped = BTreeMap::from([
        (AnswerKey::new("node", "a-json"), "no a".into()),
        (AnswerKey::new("node", "c-json"), "no c".into()),
        (AnswerKey::new("node", "c-text"), "no c text".into()),
        (AnswerKey::new("node", "d-json"), "no d".into()),
    ]);
    assert_eq!(
        split_unchecked_correct(
            vec![
                entry("a", "node", "a-json"),
                entry("b", "node", "b-json"),
                entry("c", "node", "c-json"),
                entry("d", "node", "d-json"),
                text_entry("a", "a-text"),
                text_entry("c", "c-text"),
            ],
            &skipped,
        ),
        (
            vec![text_entry("a", "a-text"), entry("b", "node", "b-json")],
            vec![
                (entry("c", "node", "c-json"), "no c".into()),
                (entry("d", "node", "d-json"), "no d".into()),
            ],
        ),
    );
}

fn split_unchecked_correct_preserves_entry_order_and_skip_reasons() {
    let entries = vec![
        entry("first", "node", "a"),
        entry("second", "search", "b"),
        entry("third", "node", "c"),
        entry("fourth", "search", "d"),
    ];
    let skipped = BTreeMap::from([
        (AnswerKey::new("node", "c"), "no c".into()),
        (AnswerKey::new("node", "a"), "no a".into()),
    ]);
    assert_eq!(
        split_unchecked_correct(entries, &skipped),
        (
            vec![entry("second", "search", "b"), entry("fourth", "search", "d")],
            vec![
                (entry("first", "node", "a"), "no a".into()),
                (entry("third", "node", "c"), "no c".into()),
            ],
        )
    );
}

fn split_unchecked_correct_matches_both_tool_and_query() {
    let entries = vec![
        entry("match", "node", "same"),
        entry("other tool", "search", "same"),
        entry("other query", "node", "other"),
    ];
    let skipped = BTreeMap::from([(AnswerKey::new("node", "same"), "not served".into())]);
    assert_eq!(
        split_unchecked_correct(entries, &skipped),
        (
            vec![entry("other tool", "search", "same"), entry("other query", "node", "other")],
            vec![(entry("match", "node", "same"), "not served".into())],
        )
    );
}

fn split_unchecked_correct_skips_each_entry_sharing_a_key() {
    let entries = vec![entry("one", "node", "a"), entry("two", "node", "a")];
    let skipped = BTreeMap::from([(AnswerKey::new("node", "a"), "not served".into())]);
    assert_eq!(
        split_unchecked_correct(entries, &skipped),
        (
            vec![],
            vec![
                (entry("one", "node", "a"), "not served".into()),
                (entry("two", "node", "a"), "not served".into()),
            ],
        )
    );
}

fn split_unchecked_correct_ignores_skip_keys_without_entries() {
    let skipped = BTreeMap::from([(AnswerKey::new("node", "missing"), "not served".into())]);
    assert_eq!(split_unchecked_correct(vec![], &skipped), (vec![], vec![]));
}

case_table! {
    forms_json_skipped_selects_only_the_available_text_form,
    forms_neither_skipped_selects_only_the_first_form,
    forms_all_skipped_reports_first_form_and_its_reason_once,
    forms_outputs_follow_first_id_appearance_not_selected_form_order,
    split_unchecked_correct_preserves_entry_order_and_skip_reasons,
    split_unchecked_correct_matches_both_tool_and_query,
    split_unchecked_correct_skips_each_entry_sharing_a_key,
    split_unchecked_correct_ignores_skip_keys_without_entries,
}
