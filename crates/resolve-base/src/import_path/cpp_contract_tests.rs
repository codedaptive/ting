// codechi:test zit
//! C and C++ import path contract at fork 4fdda779.

use super::extensions_for::extensions_for;
use super::is_external_import::is_external_import;
use super::resolve_import_path::resolve_import_path;
use super::test_fixture::project;
use crate::context::MemoryContext;
use crate::project_config::ProjectConfig;
use ::shared::Language;

fn resolve(name: &str, language: Language, ctx: &MemoryContext) -> Option<String> {
    resolve_import_path(name, "app/main.c", language, ctx, &ProjectConfig::default())
}

// import-resolver.ts:434-483
#[test]
fn relative_parent_include() {
    let ctx = project(&["app/main.c", "x.c"], &[]);
    for language in [Language::C, Language::Cpp] {
        assert_eq!(resolve("../x.c", language, &ctx).as_deref(), Some("x.c"));
    }
}

// import-resolver.ts:77-78,434-483
#[test]
fn c_missing_extension_finds_header() {
    let ctx = project(&["app/main.c", "app/util.h"], &[]);
    assert_eq!(resolve("./util", Language::C, &ctx).as_deref(), Some("app/util.h"));
}

// import-resolver.ts:77-78,434-483
#[test]
fn cpp_header_extension_precedes_hpp() {
    let ctx = project(&["app/main.c", "app/util.hpp", "app/util.h"], &[]);
    assert_eq!(resolve("./util", Language::Cpp, &ctx).as_deref(), Some("app/util.h"));
}

// import-resolver.ts:478-480,1829-1899
#[test]
fn searches_conventional_include_directory() {
    let ctx = project(&["app/main.c", "include/foo.h"], &[]);
    assert_eq!(resolve("foo.h", Language::C, &ctx).as_deref(), Some("include/foo.h"));
}

// import-resolver.ts:1829-1899; ResolutionContext supplies sorted directory names.
#[test]
fn searches_eligible_directories_in_sorted_order() {
    let ctx = project(&["app/main.c", "zeta/foo.h", "alpha/foo.h"], &[]);
    assert_eq!(resolve("foo.h", Language::Cpp, &ctx).as_deref(), Some("alpha/foo.h"));
}

// import-resolver.ts:1829-1847,1879-1899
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

// import-resolver.ts:434-483.
#[test]
fn python_is_not_added_to_path_resolver() {
    let ctx = project(&["app/main.c", "x.py"], &[]);
    assert_eq!(resolve("../x.py", Language::Python, &ctx), None);
}

// import-resolver.ts:77-78
#[test]
fn c_extension_row() {
    assert_eq!(extensions_for(Language::C), &[".h", ".c"]);
}

// import-resolver.ts:77-78
#[test]
fn cpp_extension_row() {
    assert_eq!(extensions_for(Language::Cpp), &[".h", ".hpp", ".hxx", ".cpp", ".cc", ".cxx"]);
}

// import-resolver.ts:1218-1249,1352-1359
#[test]
fn c_and_cpp_standard_headers_are_external() {
    let ctx = project(&[], &[]);
    for language in [Language::C, Language::Cpp] {
        for name in ["stdio.h", "cstdio", "vector", "list.h"] {
            assert!(is_external_import(name, language, &ctx, &ProjectConfig::default(), None), "{language:?} {name}");
        }
    }
}

// import-resolver.ts:1352-1359
#[test]
fn c_and_cpp_project_headers_are_not_external() {
    let ctx = project(&[], &[]);
    for language in [Language::C, Language::Cpp] {
        for name in ["mylib.h", "../x.h"] {
            assert!(!is_external_import(name, language, &ctx, &ProjectConfig::default(), None), "{language:?} {name}");
        }
    }
}
