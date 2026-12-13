use serde_json::json;
use tool_suspects_handler::handlers::suspects::{parse_edges, parse_limit};

#[test]
fn limits_and_edge_caps_require_safe_integers_and_use_javascript_whitespace() {
    for (input, expected) in [
        (json!(5), 5),
        (json!(5.0), 5),
        (json!(" 5 "), 5),
        (json!("\u{feff}5"), 5),
        (json!("007"), 7),
        (json!(9007199254740991_u64), 9007199254740991),
        (json!("9007199254740991"), 9007199254740991),
    ] {
        assert!(matches!(parse_edges(&input), Ok(n) if n == expected), "{input}");
        assert!(matches!(parse_limit(&input), Ok(Some(n)) if n == expected), "{input}");
    }
    for input in [
        json!("5\u{85}"),
        json!(-1),
        json!(1.5),
        json!(9007199254740992_u64),
        json!("9007199254740992"),
        json!(""),
        json!(" "),
        json!("1e3"),
        json!("all\u{85}"),
        json!("+5"),
        json!("0x10"),
        json!(true),
        json!([]),
        json!({}),
    ] {
        assert!(parse_edges(&input).is_err(), "{input}");
        assert!(parse_limit(&input).is_err(), "{input}");
    }
}

#[test]
fn only_edge_caps_accept_zero_and_only_target_limits_accept_all() {
    for zero in [json!(0), json!("0")] {
        assert!(matches!(parse_edges(&zero), Ok(0)));
        assert!(parse_limit(&zero).is_err());
    }
    for all in [json!("all"), json!("ALL"), json!(" All "), json!("\u{feff}all")] {
        assert!(matches!(parse_limit(&all), Ok(None)));
        assert!(parse_edges(&all).is_err());
    }
}
