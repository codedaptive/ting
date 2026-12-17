// codechi:test zut
use super::find_header::find_header;

#[test]
fn the_first_field_of_the_name_in_any_case_is_found() {
    let headers: Vec<(String, String)> = [("Content-Length", "2"), ("X-Twice", "first"), ("x-twice", "second")]
        .iter()
        .map(|(n, v)| (n.to_string(), v.to_string()))
        .collect();
    for (name, expected) in [
        ("content-length", Some("2")),
        ("CONTENT-LENGTH", Some("2")),
        ("X-Twice", Some("first")),
        ("Origin", None),
    ] {
        assert_eq!(find_header(&headers, name), expected, "{name}");
    }
}
