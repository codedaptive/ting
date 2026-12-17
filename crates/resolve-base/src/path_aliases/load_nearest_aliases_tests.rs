// codechi:test zit
//! The nearest config below the root that declares aliases; the root's own config is `load_project_aliases`'s.

use serde_json::json;

use super::{apply_aliases, load_nearest_aliases};
use crate::test_support::disk_context;

fn config(path: &'static str, paths: serde_json::Value) -> (&'static str, String) {
    (
        path,
        json!({"compilerOptions": {"paths": paths}}).to_string(),
    )
}

#[test]
fn a_monorepo_apps_own_config_is_the_nearest() {
    let ctx = disk_context(&[
        config("apps/web/tsconfig.json", json!({"@/*": ["./src/*"]})),
        config("apps/api/tsconfig.json", json!({"@/*": ["./lib/*"]})),
        config("tsconfig.json", json!({"@/*": ["./root/*"]})),
    ]);
    let web = load_nearest_aliases(&ctx, "apps/web/src/pages/a.ts").unwrap();
    assert_eq!(apply_aliases("@/x", &web), ["apps/web/src/x"]);
    let api = load_nearest_aliases(&ctx, "apps/api/main.ts").unwrap();
    assert_eq!(apply_aliases("@/x", &api), ["apps/api/lib/x"]);
}

#[test]
fn the_root_config_is_not_a_nearest_config() {
    let ctx = disk_context(&[config("tsconfig.json", json!({"@/*": ["./root/*"]}))]);
    assert!(load_nearest_aliases(&ctx, "src/a.ts").is_none());
    assert!(load_nearest_aliases(&ctx, "a.ts").is_none());
}

#[test]
fn a_config_without_aliases_does_not_stop_the_walk() {
    let ctx = disk_context(&[
        (
            "apps/web/tsconfig.json",
            json!({"compilerOptions": {"strict": true}}).to_string(),
        ),
        config("apps/tsconfig.json", json!({"~/*": ["./shared/*"]})),
    ]);
    let found = load_nearest_aliases(&ctx, "apps/web/src/a.ts").unwrap();
    assert_eq!(apply_aliases("~/x", &found), ["apps/shared/x"]);
}

#[test]
fn a_base_json_alone_does_not_make_a_directory_a_candidate() {
    let ctx = disk_context(&[config(
        "apps/web/tsconfig.base.json",
        json!({"@/*": ["./src/*"]}),
    )]);
    assert!(load_nearest_aliases(&ctx, "apps/web/a.ts").is_none());
}
