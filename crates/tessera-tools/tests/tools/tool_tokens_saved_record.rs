//! Each tool records one estimate, independent of the line switch.
use serde_json::json;
use tool_protocol::contracts::TestSavings;
use super::tokens_saved_session::{args, baseline_chars, call, repo, tokens};

fn record_case(name: &str, line_on: bool) {
    let repo = repo();
    let savings = TestSavings::new(line_on);
    let result = call(repo, name, args(name), Some(&savings));
    let text = &result.content[0].text;
    let answer = if line_on { text.split_once('\n').unwrap().1 } else { text.as_str() };
    let chars = answer.chars().count() + result.content.iter().skip(1).map(|item| item.text.chars().count()).sum::<usize>();
    let credits = savings.credits.lock().unwrap();
    assert_eq!(credits.len(), 1);
    assert!(!credits[0].is_empty(), "{name}");
    let baseline = tokens(baseline_chars(repo, &credits[0]));
    assert_eq!(*savings.records.lock().unwrap(), vec![(repo.root().to_path_buf(), name.to_string(), tokens(chars), baseline)]);
    drop(credits);
    call(repo, name, args(name), None);
    assert_eq!(savings.records.lock().unwrap().len(), 1);
}

fn tokens_saved_record_no_hits_still_records_zero_baseline() {
    let repo = repo();
    let savings = TestSavings::new(true);
    let result = call(repo, "search", json!({"query": "noSuchTokenSearchHit"}), Some(&savings));
    assert!(!result.content[0].text.starts_with("[ccting]"));
    let chars = result.content.iter().map(|item| item.text.chars().count()).sum();
    assert_eq!(*savings.records.lock().unwrap(), vec![(repo.root().to_path_buf(), "search".to_string(), tokens(chars), 0)]);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, record_case;
        tokens_saved_record_search_on: ("search", true),
        tokens_saved_record_search_off: ("search", false),
        tokens_saved_record_callers_on: ("callers", true),
        tokens_saved_record_callers_off: ("callers", false),
        tokens_saved_record_node_on: ("node", true),
        tokens_saved_record_node_off: ("node", false),
        tokens_saved_record_explore_on: ("explore", true),
        tokens_saved_record_explore_off: ("explore", false),
    );
    scenarios!(cases;
        tokens_saved_record_no_hits_still_records_zero_baseline,
    );
}
