use cli_stats::stats;
use serde_json::{json, Value};

fn args(words: &str) -> Vec<String> {
    words.split_whitespace().map(String::from).collect()
}

#[test]
fn default_report_groups_answers_in_folder_order() {
    let report = stats(&args("--json"), |period, visit| {
        assert_eq!(period.as_secs(), 604800);
        visit("/z".into(), 12);
        visit("/a b".into(), 5);
        visit("/z".into(), 0);
        Ok(())
    }).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&report).unwrap(), json!({
        "since":"7d", "repositories":[
            {"folder":"/a b","answers":1,"tokens_saved":5},
            {"folder":"/z","answers":2,"tokens_saved":12}
        ], "total":{"answers":3,"tokens_saved":17}
    }));
}

#[test]
fn empty_period_and_explicit_units() {
    for (flag, since, seconds) in [("--since 24h", "24h", 86400), ("--since=2d", "2d", 172800), ("--since 0h", "0h", 0)] {
        let output = stats(&args(&format!("{flag} --json")), |period, _| {
            assert_eq!(period.as_secs(), seconds);
            Ok(())
        }).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&output).unwrap(), json!({
            "since":since, "repositories":[], "total":{"answers":0,"tokens_saved":0}
        }));
    }
}

#[test]
fn text_explains_estimates_and_preserves_large_totals() {
    let output = stats(&[], |_, visit| {
        visit("/example".into(), u64::MAX);
        visit("/example".into(), 1);
        Ok(())
    }).unwrap();
    for part in ["estimates", "characters / 4", "less the answer itself", "/example: 2 answers", "Total: 2 answers, 18446744073709551616 tokens saved"] {
        assert!(output.contains(part), "{output}");
    }
}

#[test]
fn help_and_invalid_arguments_do_not_read() {
    for words in ["-h", "--help"] {
        assert!(stats(&args(words), |_, _| panic!()).unwrap().contains("stats [--since <duration>] [--json]"));
    }
    for words in ["--since", "--since=", "--since 4", "--since -2d", "--since 5w", "--since 2.5h",
                  "--since 18446744073709551615d", "--since d", "--other", "folder"] {
        assert!(stats(&args(words), |_, _| panic!()).is_err(), "{words}");
    }
}

#[test]
fn read_errors_discard_partial_results() {
    let result = stats(&[], |_, visit| {
        visit("/partial".into(), 1);
        Err("unreadable".into())
    });
    assert_eq!(result, Err("unreadable".into()));
}
