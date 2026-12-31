// codechi:test zit
//! The accessors read their file once and answer the same thing again.

use serde_json::json;

use super::ProjectConfig;
use crate::path_aliases::apply_aliases;
use crate::test_support::disk_context;

#[test]
fn the_root_aliases_come_from_the_root_config() {
    let ctx = disk_context(&[(
        "tsconfig.json",
        json!({"compilerOptions": {"paths": {"@/*": ["src/*"]}}}).to_string(),
    )]);
    let cfg = ProjectConfig::default();
    let aliases = cfg.aliases(&ctx).unwrap();
    assert_eq!(apply_aliases("@/a", aliases), ["src/a"]);
    assert!(cfg.aliases(&ctx).is_some());
}

#[test]
fn no_config_means_no_aliases() {
    let ctx = disk_context(&[]);
    let cfg = ProjectConfig::default();
    assert!(cfg.aliases(&ctx).is_none());
    assert!(cfg.nearest_aliases(&ctx, "a/b.ts").is_none());
    assert!(cfg.workspace(&ctx).is_none());
}

#[test]
fn the_nearest_aliases_are_kept_per_directory() {
    let ctx = disk_context(&[(
        "apps/web/tsconfig.json",
        json!({"compilerOptions": {"baseUrl": "src"}}).to_string(),
    )]);
    let cfg = ProjectConfig::default();
    let a = cfg.nearest_aliases(&ctx, "apps/web/src/a.ts").unwrap();
    let b = cfg.nearest_aliases(&ctx, "apps/web/src/b.ts").unwrap();
    assert!(std::rc::Rc::ptr_eq(&a, &b));
    assert_eq!(a.base_url, "apps/web/src");
}

#[test]
fn the_workspace_lists_the_declared_members() {
    let ctx = disk_context(&[
        (
            "package.json",
            json!({"workspaces": ["packages/*"]}).to_string(),
        ),
        (
            "packages/ui/package.json",
            json!({"name": "@acme/ui"}).to_string(),
        ),
    ]);
    let cfg = ProjectConfig::default();
    assert_eq!(
        cfg.workspace(&ctx)
            .unwrap()
            .by_name
            .get("@acme/ui")
            .map(String::as_str),
        Some("packages/ui")
    );
}
