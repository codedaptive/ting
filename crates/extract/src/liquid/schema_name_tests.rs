// codechi:test zut
use super::schema_name;

fn name(content: &str) -> String {
    schema_name(&content.encode_utf16().collect::<Vec<u16>>())
}

#[test]
fn a_string_name() {
    assert_eq!(name(" {\"name\": \"Header\", \"settings\": [{\"id\": \"x\"}]} "), "Header");
    // JSON.parse keeps the last of a repeated key.
    assert_eq!(name("{\"name\": \"A\", \"name\": \"B\"}"), "B");
}

#[test]
fn a_translation_object_gives_en_then_its_first_value() {
    assert_eq!(name("{\"name\": {\"fr\": \"En-t\u{ea}te\", \"en\": \"Header\"}}"), "Header");
    assert_eq!(name("{\"name\": {\"fr\": \"En-t\u{ea}te\", \"de\": \"Kopf\"}}"), "En-t\u{ea}te");
    assert_eq!(name("{\"name\": {\"fr\": \"F\", \"en\": \"\"}}"), "F");
    // An empty `en` that is also the first value leaves nothing truthy.
    assert_eq!(name("{\"name\": {\"en\": \"\", \"fr\": \"F\"}}"), "schema");
    // Object.values puts array-index keys first, smallest first.
    assert_eq!(name("{\"name\": {\"b\": \"B\", \"10\": \"ten\", \"2\": \"two\"}}"), "two");
    assert_eq!(name("{\"name\": {\"b\": \"B\", \"01\": \"not an index\"}}"), "B");
    // A repeated key keeps its first place and its last value.
    assert_eq!(name("{\"name\": {\"a\": \"1\", \"b\": \"2\", \"a\": \"3\"}}"), "3");
}

#[test]
fn a_value_that_is_not_a_string_is_written_as_javascript_writes_it() {
    assert_eq!(name("{\"name\": {\"en\": 5}}"), "5");
    assert_eq!(name("{\"name\": {\"en\": [1, [2, null]]}}"), "1,2,");
    assert_eq!(name("{\"name\": {\"en\": {\"x\": 1}}}"), "[object Object]");
    assert_eq!(name("{\"name\": [\"First\", \"Second\"]}"), "First");
}

#[test]
fn falls_back_to_schema() {
    for content in [
        "", "not json", "{\"name\": \"X\",}", "{\"name\": \"X\"} // c", "null", "[\"x\"]", "\"name\"", "{}", "{\"name\": \"\"}",
        "{\"name\": 0}", "{\"name\": 5}", "{\"name\": true}", "{\"name\": null}", "{\"name\": {}}", "{\"name\": {\"en\": 0}}",
        "{\"name\": []}", "{\"name\": [\"\"]}",
    ] {
        assert_eq!(name(content), "schema", "{content:?}");
    }
}
