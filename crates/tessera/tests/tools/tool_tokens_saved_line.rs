// codechi:test rit
//! Savings lines on real tool answers.
use super::tokens_saved_session::{answer_chars, args, baseline_chars, call, repo, tokens, TestSavings};

fn line_case(name: &str, expect_comma: bool) {
    let repo = repo();
    let savings = TestSavings::new(true);
    let result = call(repo, name, args(name), Some(&savings));
    let (line, answer) = result.content[0].text.split_once('\n').expect("missing savings line");
    let credits = savings.credits.lock().unwrap();
    assert_eq!(credits.len(), 1);
    assert!(!credits[0].is_empty(), "{name}");
    let baseline = tokens(baseline_chars(repo, &credits[0]));
    let chars = answer.chars().count() + result.content.iter().skip(1).map(|item| item.text.chars().count()).sum::<usize>();
    let saved = baseline.saturating_sub(tokens(chars));
    let digits = saved.to_string();
    let formatted: String = digits.chars().rev().enumerate().flat_map(|(i, c)| {
        if i > 0 && i % 3 == 0 { vec![',', c] } else { vec![c] }
    }).collect::<String>().chars().rev().collect();
    assert_eq!(line, format!("[ccting] saved ≈ {formatted} tokens (estimate)"), "{name}");
    if expect_comma {
        assert!(saved >= 1000 && line.contains(','), "{name}: {line}");
    }
    drop(credits);

    let second = call(repo, name, args(name), Some(&savings));
    assert!(!second.content[0].text.starts_with("[ccting]"), "{name}");
    assert_eq!(savings.records.lock().unwrap()[1].3, 0, "{name}");

    let off = TestSavings::new(false);
    let off_answer = call(repo, name, args(name), Some(&off));
    let none_answer = call(repo, name, args(name), None);
    assert_eq!(off_answer.content, none_answer.content, "{name}");
    assert!(!off_answer.content[0].text.starts_with("[ccting]"));
    assert!(answer_chars(&off_answer) > 0);
}

macro_rules! cases {
    ($($test:ident: ($name:literal, $comma:expr)),+ $(,)?) => { $(#[test] fn $test() { line_case($name, $comma); })+ };
}
cases! {
    tokens_saved_line_search: ("search", true),
    tokens_saved_line_callers: ("callers", true),
    tokens_saved_line_node: ("node", true),
    tokens_saved_line_explore: ("explore", false),
}
