// codechi:test zut
use super::symbols_in_definition;
use serde_json::{json, Value};

#[test]
fn zut_symbols_in_definition() {
    let definition = symbols_in_definition();
    for (name, pointer, expected) in [
        ("name", "/name", json!("symbols_in")),
        ("required", "/inputSchema/required", json!(["file"])),
        (
            "file property",
            "/inputSchema/properties/file/type",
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
