// codechi:test zut
use super::read_orphaned_by_args::read_orphaned_by_args;
use serde_json::{json, Value};

#[test]
fn zut_read_orphaned_by_args() {
    let refused = "Error: symbols must be a non-empty array of strings";
    let rows: [(&str, Value, Result<Vec<&str>, (&str, bool)>); 8] = [
        ("ids and names in order", json!({"symbols": ["src/a.rs::alpha", "beta"]}), Ok(vec!["src/a.rs::alpha", "beta"])),
        ("format json", json!({"symbols": ["a"], "format": "json"}), Ok(vec!["a"])),
        ("missing symbols", json!({}), Err((refused, true))),
        ("empty symbols", json!({"symbols": []}), Err((refused, true))),
        ("symbols not an array", json!({"symbols": "a"}), Err((refused, true))),
        ("an entry not a string", json!({"symbols": ["a", 1]}), Err((refused, true))),
        ("format text", json!({"symbols": ["a"], "format": "text"}), Err(("✗ format must be json, got \"text\"", false))),
        ("format not a string", json!({"symbols": ["a"], "format": 1}), Err(("✗ format must be json.", false))),
    ];
    for (name, args, expected) in rows {
        let got = read_orphaned_by_args(args.as_object().unwrap_or(&Default::default()));
        match (got, expected) {
            (Ok(symbols), Ok(want)) => assert_eq!(symbols, want, "{name}"),
            (Err(result), Err((text, is_error))) => {
                assert_eq!(result.content[0].text, text, "{name}");
                assert_eq!(result.is_error, is_error, "{name}");
            }
            (got, _) => panic!("{name}: got {}", if got.is_ok() { "symbols" } else { "a refusal" }),
        }
    }
}
