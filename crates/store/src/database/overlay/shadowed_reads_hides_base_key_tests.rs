// codechi:test zut
use super::shadowed_reads_fixture_tests::shadow;
use crate::database::test_store::reference;
use crate::ReferenceKey;

#[test]
fn hides_base_key_by_source_override_or_content_path() {
    let mut shadow = shadow();
    shadow.paths.insert("stat.ts".into());
    shadow.stat_paths.insert("stat.ts".into());
    for (source, name, path, expected) in [
        ("gone", "any", Some("visible.ts"), true),
        ("x", "name", Some("x.ts"), true),
        ("missing", "any", Some("gone.ts"), true),
        ("missing", "any", Some("stat.ts"), false),
        ("missing", "any", Some("visible.ts"), false),
        ("missing", "any", None, false),
    ] {
        let key = ReferenceKey::from(&reference(source, name, "x.ts"));
        assert_eq!(shadow.hides_base_key(&key, path), expected, "{source} {name} {path:?}");
    }
}
