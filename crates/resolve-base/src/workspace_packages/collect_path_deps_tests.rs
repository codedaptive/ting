// codechi:test zit
//! Guards that the walk skips dot-folders, such as the `.ccting` index folder, while it still reads other folders.

use std::collections::BTreeMap;

use serde_json::json;

use super::collect_path_deps::collect_path_deps;
use crate::test_support::disk_context;

#[test]
fn the_walk_reads_manifests_outside_dot_folders_only() {
    let manifest = |deps: serde_json::Value| json!({"name": "m", "dependencies": deps}).to_string();
    let ctx = disk_context(&[
        (
            ".ccting/x/package.json",
            manifest(json!({"ghost": "file:../ghost"})),
        ),
        (
            ".ccting/x/oh-package.json5",
            manifest(json!({"ghost": "file:../ghost"})),
        ),
        (".ccting/ghost/package.json", manifest(json!({}))),
        ("app/package.json", manifest(json!({"lib": "file:../lib"}))),
        ("lib/package.json", manifest(json!({}))),
    ]);
    let found = collect_path_deps(&ctx);
    let expected = BTreeMap::from([(
        "app".to_string(),
        BTreeMap::from([("lib".to_string(), "lib".to_string())]),
    )]);
    assert_eq!(found.npm, expected);
    assert!(found.ohpm.is_empty(), "{:?}", found.ohpm);
}
