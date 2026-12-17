// codechi:test zut
use super::symbol_definition;
use serde_json::{json, Value};

#[test]
fn zut_symbol_definition() {
    let definition = symbol_definition();
    for (name, pointer, expected) in [
        ("name", "/name", json!("symbol")),
        ("required", "/inputSchema/required", json!(["symbol"])),
        (
            "symbol property",
            "/inputSchema/properties/symbol/type",
            json!("string"),
        ),
    ] {
        assert_eq!(
            definition.pointer(pointer),
            Some(&expected as &Value),
            "{name}"
        );
    }
}
