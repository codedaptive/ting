//! C and C++ import path contract at fork 4fdda779.

use resolve_base_paths_import::resolve_import_path;
use crate::fixtures::project;
use resolve_context_memory::MemoryContext;
use resolve_base_config::ProjectConfig;
use ::shared_model::Language;

fn resolve(name: &str, language: Language, ctx: &MemoryContext) -> Option<String> {
    resolve_import_path(name, "app/main.c", language, ctx, &ProjectConfig::default())
}

#[test]
fn relative_headers_and_include_directories_use_the_language_search_order() {
    for (path, language, files, expected) in [
        ("../x.c", Language::Cpp, &["x.c"][..], "x.c"),
        ("./util", Language::C, &["app/util.h"], "app/util.h"),
        ("./util", Language::Cpp, &["app/util.hpp", "app/util.h"], "app/util.h"),
        ("foo.h", Language::C, &["include/foo.h"], "include/foo.h"),
        ("foo.h", Language::Cpp, &["zeta/foo.h", "alpha/foo.h"], "alpha/foo.h"),
    ] {
        assert_eq!(resolve(path, language, &project(files, &[])).as_deref(), Some(expected), "{path}");
    }
}

#[test]
fn direct_header_extensions_make_a_top_level_directory_eligible() {
    for header in ["seed.h", "seed.hpp", "seed.hxx", "seed.hh", "SEED.HH"] {
        let marker = format!("vendor/{header}");
        let ctx = project(&["app/main.c", &marker, "vendor/nested/foo.h"], &[]);
        assert_eq!(resolve("nested/foo.h", Language::Cpp, &ctx).as_deref(), Some("vendor/nested/foo.h"), "{header}");
    }
}

// import-resolver.ts:434-443,1218-1249,1352-1359
#[test]
fn standard_headers_do_not_resolve_to_project_headers() {
    let ctx = project(&["app/main.c", "include/string.h", "include/stdio.h", "include/vector"], &[]);
    for (name, language) in [("stdio.h", Language::C), ("vector", Language::Cpp), ("string.h", Language::C)] {
        assert_eq!(resolve(name, language, &ctx), None, "{name}");
    }
}
