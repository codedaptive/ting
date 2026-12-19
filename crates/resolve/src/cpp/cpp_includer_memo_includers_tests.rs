// codechi:test rit
//! `CppIncluderMemo::includers`.

use std::collections::HashSet;

use super::cpp_includer_memo::CppIncluderMemo;
use crate::driver::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

fn check_case(
    files: &[(&str, Language)],
    includes: &[(&str, &str, Language)],
    queries: &[(&str, &[&str])],
) {
    let mut ctx = MemoryContext::default();
    for &(path, language) in files {
        ctx.add_file(path, "");
        let name = path.rsplit('/').next().unwrap();
        ctx.add_node(node(&format!("file:{path}"), NodeKind::File, name, name, path, language, 1));
    }
    for (index, &(path, spec, language)) in includes.iter().enumerate() {
        ctx.add_node(node(&format!("import:{index}"), NodeKind::Import, spec, spec, path, language, 1));
    }
    let memo = CppIncluderMemo::default();
    let imports = JsImportResolver::new();
    for &(file, expected) in queries {
        let expected: HashSet<String> = expected.iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(*memo.includers(file, &ctx, &imports), expected, "{file}");
    }
}

macro_rules! cases {
    ($($name:ident: $files:expr, $includes:expr, $queries:expr;)+) => {
        $(#[test]
        fn $name() {
            check_case($files, $includes, $queries);
        })+
    };
}

cases! {
    direct:
        &[("a.c", Language::C), ("x.h", Language::C)],
        &[("a.c", "x.h", Language::C)],
        &[("x.h", &["a.c"])];
    transitive:
        &[("b.c", Language::C), ("y.h", Language::C), ("x.h", Language::C)],
        &[("b.c", "y.h", Language::C), ("y.h", "x.h", Language::C)],
        &[("x.h", &["y.h", "b.c"])];
    sibling_wins:
        &[("app/main.c", Language::C), ("app/x.h", Language::C), ("lib/x.h", Language::C)],
        &[("app/main.c", "x.h", Language::C)],
        &[("lib/x.h", &[]), ("app/x.h", &["app/main.c"])];
    cycle_excludes_self:
        &[("x.h", Language::Cpp), ("y.h", Language::Cpp)],
        &[("x.h", "y.h", Language::Cpp), ("y.h", "x.h", Language::Cpp)],
        &[("x.h", &["y.h"])];
    typescript_import_ignored:
        &[("a.ts", Language::Typescript), ("x.h", Language::C)],
        &[("a.ts", "x.h", Language::Typescript)],
        &[("x.h", &[])];
    no_includers:
        &[("x.h", Language::C)],
        &[],
        &[("x.h", &[])];
}

#[test]
fn zut_angle_include_found_by_file_path_applies_its_rename() {
    let mut ctx = MemoryContext::default();
    for (path, text) in [
        ("deps/hiredis/sdscompat.h", "#define sds hisds\n"),
        ("deps/hiredis/sds.h", "typedef char *hisds;\n"),
        ("src/sds.h", "typedef char *sds;\n"),
        ("src/redis-cli.c", "#include <sdscompat.h>\n#include \"../deps/hiredis/sds.h\"\nstruct S {\n  sds x;\n};\n"),
    ] {
        ctx.add_file(path, text);
        let name = path.rsplit('/').next().unwrap();
        ctx.add_node(node(path, NodeKind::File, name, name, path, Language::C, 1));
    }
    for (line, name, signature) in [
        (1, "sdscompat.h", "#include <sdscompat.h>"),
        (2, "../deps/hiredis/sds.h", "#include \"../deps/hiredis/sds.h\""),
    ] {
        let mut import = node(&format!("import:{line}"), NodeKind::Import, name, name, "src/redis-cli.c", Language::C, line);
        import.signature = Some(signature.into());
        ctx.add_node(import);
    }
    for (id, kind, name, path, line) in [
        ("hisds", NodeKind::TypeAlias, "hisds", "deps/hiredis/sds.h", 1),
        ("sds", NodeKind::TypeAlias, "sds", "src/sds.h", 1),
        ("cli", NodeKind::Struct, "S", "src/redis-cli.c", 3),
    ] {
        ctx.add_node(node(id, kind, name, name, path, Language::C, line));
    }
    let found = ReferenceResolver::new(&ctx)
        .resolve_one(&uref("cli", "sds", EdgeKind::References.into(), "src/redis-cli.c", Language::C, 4))
        .map(|edge| (edge.target_node_id, edge.confidence, edge.resolved_by));
    assert_eq!(found, Some(("hisds".to_string(), 0.9, ResolvedBy::QualifiedName)));
}

#[test]
fn shared_header_preserves_file_order() {
    let mut ctx = MemoryContext::default();
    for (path, language) in [("b.c", Language::C), ("a.cpp", Language::Cpp), ("c.cpp", Language::Cpp)] {
        ctx.add_file(path, "");
        ctx.add_node(node(path, NodeKind::Import, "x.h", "x.h", path, language, 1));
    }
    let memo = CppIncluderMemo::default();
    memo.includers("x.h", &ctx, &JsImportResolver::new());
    let index = memo.by_name.borrow();
    let paths: Vec<_> = index.as_ref().unwrap()["x.h"].iter().map(|n| n.file_path.as_str()).collect();
    assert_eq!(paths, ["a.cpp", "b.c", "c.cpp"]);
}
