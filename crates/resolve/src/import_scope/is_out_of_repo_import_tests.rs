// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::shared::Language;

use super::is_out_of_repo_import::is_out_of_repo_import;

fn out_of_repo(ctx: &MemoryContext, source: &str) -> bool {
    is_out_of_repo_import(ctx, &ProjectConfig::default(), source, "src/main.tsx", Language::Tsx)
}

#[test]
fn an_alias_prefix_does_not_make_a_declared_package_the_projects() {
    // 4fdda779 index.ts:880-889: home-assistant's `"lit/decorators": ["./node_modules/lit/decorators.js"]`
    // lands in node_modules; the alias prefix is not counted (`aliasPrefixes: false`).
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file(
        "tsconfig.json",
        r#"{"compilerOptions":{"paths":{"lit/decorators":["./node_modules/lit/decorators.js"]}}}"#,
    );
    ctx.add_disk_file("package.json", r#"{"dependencies":{"lit":"3.0.0","antd":"5.0.0"}}"#);
    ctx.add_disk_file("node_modules/lit/decorators.js", "export {}");
    ctx.add_file("src/main.tsx", "");
    assert!(out_of_repo(&ctx, "lit/decorators"));
    assert!(out_of_repo(&ctx, "antd"));
}

#[test]
fn relative_undeclared_and_indexed_imports_are_the_projects() {
    // 4fdda779 index.ts:888-891.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("tsconfig.json", r#"{"compilerOptions":{"paths":{"ui/*":["src/ui/*"]}}}"#);
    ctx.add_disk_file("package.json", r#"{"dependencies":{"ui":"1.0.0"}}"#);
    ctx.add_file("src/main.tsx", "");
    ctx.add_file("src/ui/Button.tsx", "export default function Button() {}");
    ctx.add_file("src/Card.tsx", "export default function Card() {}");
    assert!(!out_of_repo(&ctx, "./Card"));
    assert!(!out_of_repo(&ctx, "left-pad"));
    assert!(!out_of_repo(&ctx, "ui/Button"));
}
