// codechi:test zit
use super::resolved_module_config_snapshot_with_base;
use crate::context::MemoryContext;

#[test]
fn resolved_module_config_snapshot_with_base_keeps_entries_and_adds_nested_reads() {
    const WEB: &str = r#"{"extends":"./tsconfig.app.json","compilerOptions":{"paths":{"@/*":["src/*"]}}}"#;
    const APP: &str = r#"{"compilerOptions":{"target":"ES2020"}}"#;
    let mut ctx = MemoryContext::default();
    ctx.add_file("apps/web/src/main.ts", "export {};");
    ctx.add_disk_file("apps/web/tsconfig.json", WEB);
    ctx.add_disk_file("apps/web/tsconfig.app.json", APP);

    assert_eq!(
        resolved_module_config_snapshot_with_base(&ctx, r#"{"x.toml":"d1"}"#),
        concat!(
            r#"{"apps/web/tsconfig.app.json":"fe44a8cccd89edae","#,
            r#""apps/web/tsconfig.json":"d7326322ff0024d8","#,
            r#""x.toml":"d1"}"#
        )
    );
}
