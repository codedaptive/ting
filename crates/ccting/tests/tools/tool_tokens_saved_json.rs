// codechi:test rit
//! JSON callers savings, including the checkpoint wrapper.
use serde_json::{json, Value};
use super::tokens_saved_session::{call, repo, tokens, TestSavings};

fn json_case(line_on: bool, checkpoint: bool, has_savings: bool) {
    let repo = repo();
    let savings = TestSavings::new(line_on);
    let result = call(repo, "callers", json!({"symbol": "targetShared", "format": "json", "checkpoint": checkpoint}), has_savings.then_some(&savings));
    let text = &result.content[0].text;
    assert!(!text.contains("[ccting]"), "{text}");
    let mut stream = serde_json::Deserializer::from_str(text).into_iter::<Value>();
    let mut value = stream.next().unwrap().unwrap();
    let end = stream.byte_offset();
    if checkpoint { assert!(text[end..].contains("Checkpoint:"), "{text}"); }
    else { assert!(text[end..].trim().is_empty(), "{text}"); }
    let object = value.as_object_mut().unwrap();
    assert_eq!(object.keys().last().unwrap(), "saved");
    let saved = object.shift_remove("saved").unwrap();
    let saved = saved.as_object().unwrap();
    assert_eq!(saved.keys().map(String::as_str).collect::<Vec<_>>(), ["files", "baseline_chars", "output_chars", "baseline_tokens", "output_tokens", "tokens_saved", "percent"]);
    if !has_savings {
        assert!(saved.values().all(|v| v.as_u64() == Some(0)), "{saved:?}");
        return;
    }
    let paths = ["src/target.ts", "src/alpha.ts", "src/beta.ts"];
    let baseline_chars: usize = paths.iter().map(|path| std::fs::read_to_string(repo.root().join(path)).unwrap().chars().count()).sum();
    let output_chars = serde_json::to_string_pretty(&value).unwrap().chars().count();
    let baseline = tokens(baseline_chars);
    let output = tokens(output_chars);
    let saved_tokens = baseline.saturating_sub(output);
    let expected = json!({
        "files": 3, "baseline_chars": baseline_chars, "output_chars": output_chars,
        "baseline_tokens": baseline, "output_tokens": output, "tokens_saved": saved_tokens,
        "percent": saved_tokens * 100 / baseline,
    });
    assert_eq!(Value::Object(saved.clone()), expected);
}

macro_rules! cases {
    ($($test:ident: ($line:expr, $checkpoint:expr, $savings:expr)),+ $(,)?) => {
        $(#[test] fn $test() { json_case($line, $checkpoint, $savings); })+
    };
}
cases! {
    tokens_saved_json_line_on: (true, false, true),
    tokens_saved_json_line_off: (false, false, true),
    tokens_saved_json_checkpoint: (true, true, true),
    tokens_saved_json_without_session: (false, false, false),
}
