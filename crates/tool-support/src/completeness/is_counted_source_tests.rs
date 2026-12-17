// codechi:test zut
use std::collections::HashMap;

use ::shared::Language;

use super::is_counted_source::is_counted_source;

#[test]
fn source_files_and_project_mapped_extensions_count() {
    let overrides = HashMap::from([(".fixturelang".to_string(), Language::Php)]);
    let rows = [
        ("src/a.rs", None, true),
        ("Cargo.toml", None, false),
        ("README.md", Some(&overrides), false),
        ("views/page.fixturelang", None, false),
        ("views/page.fixturelang", Some(&overrides), true),
    ];
    for (path, overrides, expected) in rows {
        assert_eq!(is_counted_source(path, overrides, None), expected, "{path} overrides {}", overrides.is_some());
    }
}
