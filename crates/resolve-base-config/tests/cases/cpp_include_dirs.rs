//! `ProjectConfig::cpp_include_dirs`: the compilation database first, else the layout (index.ts:1281-1283,
//! import-resolver.ts:1718-1737,1829-1858).

use resolve_base_config::ProjectConfig;
use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;

/// Indexed (empty) files plus on-disk files that are not indexed.
fn memory(indexed: &[&str], disk: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for path in indexed {
        ctx.add_file(path, "");
    }
    for (path, content) in disk {
        ctx.add_disk_file(path, content);
    }
    ctx
}

fn dirs(ctx: &dyn ResolutionContext) -> Vec<String> {
    ProjectConfig::default().cpp_include_dirs(ctx).to_vec()
}

const LAYOUT: &[&str] = &["Include/a.h", "src/main.c", "vendor/seed.HPP", "tools/build.c", "deep/x/y.h", "app.h"];

#[test]
fn the_layout_gives_conventional_names_and_directories_holding_a_header_in_sorted_order() {
    let ctx = memory(LAYOUT, &[]);
    assert_eq!(dirs(&ctx), ["Include", "src", "vendor"]);
}

#[test]
fn a_header_only_on_disk_does_not_mark_a_directory() {
    let ctx = memory(&["tools/build.c"], &[("tools/unindexed.h", "")]);
    assert!(dirs(&ctx).is_empty());
}

#[test]
fn the_compilation_database_wins_over_the_layout() {
    let db = r#"[{"directory":"/project","arguments":["cc","-Ithird/inc"]}]"#;
    let ctx = memory(LAYOUT, &[("compile_commands.json", db)]).with_root("/project");
    assert_eq!(dirs(&ctx), ["third/inc"]);
}

#[test]
fn the_first_database_in_the_fork_order_is_read() {
    let build = r#"[{"arguments":["cc","-Ifrom_build"]}]"#;
    let out = r#"[{"arguments":["cc","-Ifrom_out"]}]"#;
    let ctx = memory(&[], &[("out/compile_commands.json", out), ("build/compile_commands.json", build)]).with_root("/project");
    assert_eq!(dirs(&ctx), ["from_build"]);
}

#[test]
fn a_database_naming_no_directory_gives_none_and_no_layout() {
    let ctx = memory(LAYOUT, &[("cmake-build-debug/compile_commands.json", "[]")]).with_root("/project");
    assert!(dirs(&ctx).is_empty());
}

#[test]
fn an_unreadable_database_falls_back_to_the_layout() {
    let ctx = memory(LAYOUT, &[("compile_commands.json", "not json")]).with_root("/project");
    assert_eq!(dirs(&ctx), ["Include", "src", "vendor"]);
}

#[test]
fn without_a_project_root_the_database_is_not_read() {
    let db = r#"[{"arguments":["cc","-Ithird/inc"]}]"#;
    let ctx = memory(LAYOUT, &[("compile_commands.json", db)]);
    assert_eq!(dirs(&ctx), ["Include", "src", "vendor"]);
}
