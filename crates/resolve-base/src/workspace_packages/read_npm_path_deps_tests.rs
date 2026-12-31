// codechi:test zit
//! Path dependencies: `file:`, `link:` and `portal:` in every dependency field, not registry versions.

use super::read_npm_path_deps::read_npm_path_deps;
use crate::test_support::disk_context;

#[test]
fn path_schemes_in_every_field_are_read() {
    let manifest = r#"{
        "dependencies": {"a": "file:../common", "left": "^1.0.0", "t": "file:./x.tgz "},
        "devDependencies": {"b": "link:../b"},
        "optionalDependencies": {"c": " portal:../c "},
        "peerDependencies": {"d": "file:", "e": "workspace:*"}
    }"#;
    let ctx = disk_context(&[("package.json", manifest.into())]);
    let got = read_npm_path_deps(&ctx, "package.json");
    let pairs: Vec<(&str, &str)> = got.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
    assert_eq!(
        pairs,
        [
            ("a", "../common"),
            ("t", "./x.tgz"),
            ("b", "../b"),
            ("c", "../c")
        ]
    );
}

#[test]
fn a_missing_or_broken_manifest_has_none() {
    let ctx = disk_context(&[("package.json", "{ nope".into())]);
    assert!(read_npm_path_deps(&ctx, "package.json").is_empty());
    assert!(read_npm_path_deps(&ctx, "other/package.json").is_empty());
}
