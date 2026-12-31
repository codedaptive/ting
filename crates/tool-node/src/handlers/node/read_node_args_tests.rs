// codechi:test zit
use serde_json::{json, Value};

use super::read_node_args::read_node_args;

fn read(args: Value) -> super::node_args::NodeArgs {
    read_node_args(args.as_object().unwrap())
}

#[test]
fn strings_are_trimmed_and_numbers_must_be_positive_numbers() {
    let args = read(json!({
        "symbol": " run ", "file": " mod.rs ", "line": 12.5, "offset": 20.9, "limit": 40,
        "includeCode": true, "symbolsOnly": true,
    }));
    assert_eq!(args.symbol, "run");
    assert_eq!(args.file.as_deref(), Some("mod.rs"));
    assert_eq!(
        (args.line, args.offset, args.limit),
        (Some(12.5), Some(20.0), Some(40))
    );
    assert!(args.include_code && args.symbols_only);
}

#[test]
fn offset_keeps_large_js_number() {
    assert_eq!(read(json!({"offset": 1e300})).offset, Some(1e300));
}

#[test]
fn offset_floors_fraction_as_f64() {
    assert_eq!(read(json!({"offset": 2.9})).offset, Some(2.0));
}

#[test]
fn string_offset_is_absent() {
    assert_eq!(read(json!({"offset": "5"})).offset, None);
}

#[test]
fn anything_else_is_absent() {
    let args = read(json!({
        "symbol": 3, "file": "  ", "line": "12", "offset": 0, "limit": -1, "includeCode": "true",
    }));
    assert_eq!(args.symbol, "");
    assert_eq!(args.file, None);
    assert_eq!((args.line, args.offset, args.limit), (None, None, None));
    assert!(!args.include_code && !args.symbols_only);
}
