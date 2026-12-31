// codechi:test rit
//! `ProjectConfig::cpp_include_dirs`: the compilation database first, else the layout (index.ts:1281-1283,
//! import-resolver.ts:1718-1737,1829-1858).

use std::path::PathBuf;

use super::ProjectConfig;
use crate::context::{MemoryContext, ResolutionContext};
use ::shared::Node;

/// A `MemoryContext` with a project root on disk, as `StoreContext` has one.
struct Rooted(MemoryContext);

impl ResolutionContext for Rooted {
    fn get_nodes_in_file(&self, file_path: &str) -> Vec<Node> {
        self.0.get_nodes_in_file(file_path)
    }
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.0.get_nodes_by_name(name)
    }
    fn get_nodes_by_qualified_name(&self, qualified_name: &str) -> Vec<Node> {
        self.0.get_nodes_by_qualified_name(qualified_name)
    }
    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.0.get_node_by_id(id)
    }
    fn get_all_files(&self) -> Vec<String> {
        self.0.get_all_files()
    }
    fn is_indexed_file(&self, path: &str) -> bool {
        self.0.is_indexed_file(path)
    }
    fn read_file(&self, path: &str) -> Option<String> {
        self.0.read_file(path)
    }
    fn file_exists(&self, path: &str) -> bool {
        self.0.file_exists(path)
    }
    fn is_directory(&self, path: &str) -> bool {
        self.0.is_directory(path)
    }
    fn list_directories(&self, path: &str) -> Vec<String> {
        self.0.list_directories(path)
    }
    fn get_supertype_nodes(&self, node_id: &str) -> Vec<Node> {
        self.0.get_supertype_nodes(node_id)
    }
    fn get_unresolved_supertype_names(&self, node_id: &str) -> Vec<String> {
        self.0.get_unresolved_supertype_names(node_id)
    }
    fn project_root(&self) -> Option<PathBuf> {
        Some(PathBuf::from("/project"))
    }
}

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
fn every_conventional_name_counts_without_a_header() {
    let ctx = memory(&["api/a.c", "inc/a.c", "include/a.c", "lib/a.c", "src/a.c", "other/a.c"], &[]);
    assert_eq!(dirs(&ctx), ["api", "inc", "include", "lib", "src"]);
}

#[test]
fn a_header_only_on_disk_does_not_mark_a_directory() {
    let ctx = memory(&["tools/build.c"], &[("tools/unindexed.h", "")]);
    assert!(dirs(&ctx).is_empty());
}

#[test]
fn the_compilation_database_wins_over_the_layout() {
    let db = r#"[{"directory":"/project","arguments":["cc","-Ithird/inc"]}]"#;
    let ctx = Rooted(memory(LAYOUT, &[("compile_commands.json", db)]));
    assert_eq!(dirs(&ctx), ["third/inc"]);
}

#[test]
fn the_first_database_in_the_fork_order_is_read() {
    let build = r#"[{"arguments":["cc","-Ifrom_build"]}]"#;
    let out = r#"[{"arguments":["cc","-Ifrom_out"]}]"#;
    let ctx = Rooted(memory(&[], &[("out/compile_commands.json", out), ("build/compile_commands.json", build)]));
    assert_eq!(dirs(&ctx), ["from_build"]);
}

#[test]
fn a_database_naming_no_directory_gives_none_and_no_layout() {
    let ctx = Rooted(memory(LAYOUT, &[("cmake-build-debug/compile_commands.json", "[]")]));
    assert!(dirs(&ctx).is_empty());
}

#[test]
fn an_unreadable_database_falls_back_to_the_layout() {
    let ctx = Rooted(memory(LAYOUT, &[("compile_commands.json", "not json")]));
    assert_eq!(dirs(&ctx), ["Include", "src", "vendor"]);
}

#[test]
fn without_a_project_root_the_database_is_not_read() {
    let db = r#"[{"arguments":["cc","-Ithird/inc"]}]"#;
    let ctx = memory(LAYOUT, &[("compile_commands.json", db)]);
    assert_eq!(dirs(&ctx), ["Include", "src", "vendor"]);
}
