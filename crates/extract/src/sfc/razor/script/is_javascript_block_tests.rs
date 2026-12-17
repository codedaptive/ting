// codechi:test zut
//! Fork `isJavaScriptBlock` cases.

use super::is_javascript_block::is_javascript_block;

#[test]
fn fork_attribute_cases() {
    for (attrs, expected) in [
        ("", true),
        (" asp-location=\"Footer\"", true),
        (" type=\"text/javascript\"", true),
        (" type=\"module\"", true),
        (" type='application/javascript'", true),
        (" type=\"text/babel\"", true),
        (" type=\"text/html\"", false),
        (" type=\"text/template\"", false),
        (" type=\"text/x-jsrender\"", false),
        (" type=\"application/json\"", false),
        (" type=\"application/ld+json\"", false),
        (" type=\"@pageType\"", false),
        (" TYPE=' Application/TypeScript '", true),
        (" type=''", true),
        (" type='text/x-jsx'", true),
    ] {
        assert_eq!(is_javascript_block(attrs.as_bytes()), expected, "{attrs}");
    }
}
