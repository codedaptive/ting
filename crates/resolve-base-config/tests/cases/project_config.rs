//! The accessors read their file once and answer the same thing again.

use serde_json::json;

use resolve_base_config::ProjectConfig;
use resolve_base_model::test_support::disk_context;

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
