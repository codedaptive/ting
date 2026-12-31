// codechi:test zit
//! `resolve_cpp_include_path`: include directories in order, extensions before the path as written, remembered
//! (import-resolver.ts:1864-1899).

use super::resolve_cpp_include_path::resolve_cpp_include_path;
use super::test_fixture::project;
use crate::context::MemoryContext;
use crate::project_config::ProjectConfig;
use ::shared::Language;

fn find(import: &str, language: Language, ctx: &MemoryContext) -> Option<String> {
    resolve_cpp_include_path(import, language, ctx, &ProjectConfig::default())
}

#[test]
fn an_earlier_include_directory_wins() {
    let ctx = project(&["inc/a.h", "include/a.h"], &[]);
    assert_eq!(find("a.h", Language::C, &ctx).as_deref(), Some("inc/a.h"));
}

#[test]
fn an_extension_is_tried_before_the_path_as_written() {
    let ctx = project(&["include/util", "include/util.h"], &[]);
    assert_eq!(find("util", Language::C, &ctx).as_deref(), Some("include/util.h"));
}

#[test]
fn each_language_tries_its_own_extensions() {
    let ctx = project(&["include/util.hpp"], &[]);
    assert_eq!(find("util", Language::Cpp, &ctx).as_deref(), Some("include/util.hpp"));
    assert_eq!(find("util", Language::C, &ctx), None);
}

#[test]
fn a_nested_path_is_read_under_the_directory() {
    let ctx = project(&["src/common/args.h"], &[]);
    assert_eq!(find("common/args.h", Language::Cpp, &ctx).as_deref(), Some("src/common/args.h"));
}

#[test]
fn a_path_no_directory_holds_is_none() {
    let ctx = project(&["include/a.h"], &[]);
    assert_eq!(find("b.h", Language::C, &ctx), None);
}

#[test]
fn the_answer_is_remembered_per_language_and_path() {
    let cfg = ProjectConfig::default();
    let mut ctx = project(&["include/a.h"], &[]);
    assert_eq!(resolve_cpp_include_path("b.h", Language::C, &ctx, &cfg), None);
    ctx.add_file("include/b.h", "");
    assert_eq!(resolve_cpp_include_path("b.h", Language::C, &ctx, &cfg), None);
    assert_eq!(resolve_cpp_include_path("b.h", Language::Cpp, &ctx, &cfg).as_deref(), Some("include/b.h"));
}
