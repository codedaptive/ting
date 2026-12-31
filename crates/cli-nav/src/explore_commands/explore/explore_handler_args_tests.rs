// codechi:test zut
//! Argument conversion at the explore-to-handler boundary.

use super::explore_handler_args::explore_handler_args;
use serde_json::json;

fn parts(values: &[&str]) -> Vec<String> {
    values.iter().map(|s| s.to_string()).collect()
}

#[test]
fn zut_joins_query_parts_with_one_space() {
    assert_eq!(
        explore_handler_args(&parts(&["alpha", "beta gamma", "delta"]), None),
        json!({"query": "alpha beta gamma delta"}).as_object().unwrap().clone()
    );
}

#[test]
fn zut_max_files_uses_decimal_parse_int_prefix_semantics() {
    for (input, number) in [("  +12files", 12.0), ("-3.5", -3.0), ("0x10", 0.0)] {
        let args = explore_handler_args(&parts(&["alpha"]), Some(input));
        assert_eq!(args.len(), 2, "{input}");
        assert_eq!(args["query"], "alpha", "{input}");
        assert_eq!(args["maxFiles"].as_f64(), Some(number), "{input}");
    }
}

#[test]
fn zut_nan_max_files_is_omitted() {
    for input in ["garbage", "", "  -x"] {
        assert_eq!(
            explore_handler_args(&parts(&["alpha"]), Some(input)),
            json!({"query": "alpha"}).as_object().unwrap().clone(),
            "{input}"
        );
    }
}
