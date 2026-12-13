use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::cli_reference::cli_reference;

fn key(query: &str) -> AnswerKey {
    AnswerKey::new("search", query)
}

fn set(entries: &[(&str, &str)]) -> AnswerSet {
    entries.iter().map(|(query, text)| (key(query), (*text).into())).collect()
}

fn cli_reference_adds_eligible_answers_and_returns_keys_in_order() {
    let mut left = AnswerSet::new();
    let skips = set(&[("z", "no MCP form"), ("a", "no MCP form")]);
    let right = set(&[("z", "right z"), ("a", "right a")]);
    let cli = set(&[("z", "cli z"), ("a", "cli a")]);

    assert_eq!(cli_reference(&mut left, &skips, &right, &cli), vec![key("a"), key("z")]);
    assert_eq!(left, set(&[("a", "cli a"), ("z", "cli z")]));
}

fn cli_reference_preserves_an_existing_left_answer() {
    let mut left = set(&[("q", "left")]);
    let skips = set(&[("q", "no MCP form")]);
    let right = set(&[("q", "right")]);
    let cli = set(&[("q", "cli")]);

    assert!(cli_reference(&mut left, &skips, &right, &cli).is_empty());
    assert_eq!(left, set(&[("q", "left")]));
}

fn cli_reference_does_not_add_a_key_missing_on_the_right() {
    let mut left = AnswerSet::new();
    let skips = set(&[("q", "no MCP form")]);
    let cli = set(&[("q", "cli")]);

    assert!(cli_reference(&mut left, &skips, &AnswerSet::new(), &cli).is_empty());
    assert!(left.is_empty());
}

fn cli_reference_does_not_add_a_key_missing_from_cli() {
    let mut left = AnswerSet::new();
    let skips = set(&[("q", "no MCP form")]);
    let right = set(&[("q", "right")]);

    assert!(cli_reference(&mut left, &skips, &right, &AnswerSet::new()).is_empty());
    assert!(left.is_empty());
}

fn zut_cli_reference_fills_unskipped_missing_answers_in_key_order() {
    let mut left = set(&[("existing", "left")]);
    let skips = set(&[("skipped", "unavailable")]);
    let a = AnswerKey::new("context", "a");
    let z = AnswerKey::new("cycles", "z");
    let right = [(z.clone(), "right z".into()), (a.clone(), "right a".into())].into_iter().collect();
    let cli = [(z.clone(), "cli z".into()), (a.clone(), "cli a".into())].into_iter().collect();

    assert_eq!(cli_reference(&mut left, &skips, &right, &cli), vec![a.clone(), z.clone()]);
    assert_eq!(left.get(&a).map(String::as_str), Some("cli a"));
    assert_eq!(left.get(&z).map(String::as_str), Some("cli z"));
    assert_eq!(left.get(&key("existing")).map(String::as_str), Some("left"));
}

fn zut_cli_reference_does_not_fill_a_tool_absent_from_the_left_and_not_cli_only() {
    let mut left = AnswerSet::new();
    let graph = AnswerKey::new("graph", "q");
    let right = [(graph.clone(), "right".into())].into_iter().collect();
    let cli = [(graph, "cli".into())].into_iter().collect();

    assert!(cli_reference(&mut left, &AnswerSet::new(), &right, &cli).is_empty());
    assert!(left.is_empty());
}

fn zut_cli_reference_does_not_fill_a_missing_key_of_a_tool_the_left_answers() {
    let mut left = set(&[("a", "same")]);
    let right = set(&[("a", "same"), ("b", "right b")]);
    let cli = set(&[("b", "cli b")]);

    assert!(cli_reference(&mut left, &AnswerSet::new(), &right, &cli).is_empty());
    assert_eq!(left, set(&[("a", "same")]));
}

fn zut_cli_reference_does_not_fill_a_missing_key_of_a_tool_the_left_skips_elsewhere() {
    let mut left = AnswerSet::new();
    let skips = set(&[("x", "unavailable")]);
    let right = set(&[("y", "right y")]);
    let cli = set(&[("y", "cli y")]);

    assert!(cli_reference(&mut left, &skips, &right, &cli).is_empty());
    assert!(left.is_empty());
}

case_table! {
    cli_reference_adds_eligible_answers_and_returns_keys_in_order,
    cli_reference_preserves_an_existing_left_answer,
    cli_reference_does_not_add_a_key_missing_on_the_right,
    cli_reference_does_not_add_a_key_missing_from_cli,
    zut_cli_reference_fills_unskipped_missing_answers_in_key_order,
    zut_cli_reference_does_not_fill_a_tool_absent_from_the_left_and_not_cli_only,
    zut_cli_reference_does_not_fill_a_missing_key_of_a_tool_the_left_answers,
    zut_cli_reference_does_not_fill_a_missing_key_of_a_tool_the_left_skips_elsewhere,
}
