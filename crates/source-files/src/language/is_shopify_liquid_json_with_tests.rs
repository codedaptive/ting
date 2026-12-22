use std::path::Path;

use super::is_shopify_liquid_json_with;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

#[test]
fn theme_marker_decides_template_json() {
    let root = Path::new("/nonexistent-tessera-fixture");
    for (name, expected) in [("layout/theme.liquid", true), ("other", false)] {
        let fixture = FileSourceFixture {
            files: vec![(name.into(), vec![])],
            links: vec![],
            dirs: vec![],
            others: vec![],
            unnamed: vec![],
            unnamed_links: vec![],
        };
        let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
        assert_eq!(is_shopify_liquid_json_with(&files, "templates/x.json", Some(root)), expected, "{name}");
    }
}
