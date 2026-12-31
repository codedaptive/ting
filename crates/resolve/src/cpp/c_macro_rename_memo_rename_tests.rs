// codechi:test rit
//! `CMacroRenameMemo::rename`.

use super::c_macro_rename_memo::CMacroRenameMemo;
use super::cpp_includer_memo::CppIncluderMemo;
use super::cpp_macro_memo::CppMacroMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

const HIREDIS: &[(&str, &str)] = &[
    ("deps/hiredis/sdscompat.h", "#define sds hisds\n"),
    ("src/redis-cli.c", "#include \"../deps/hiredis/sdscompat.h\"\n"),
    ("src/server.h", ""),
];
const CONDITIONAL: &[(&str, &str)] = &[
    ("src/redismodule.h", "#ifdef REDISMODULE_CORE\n#define RedisModuleString robj\n#endif\n"),
    ("src/a.c", "#include \"redismodule.h\"\n"),
    ("src/b.c", "#define REDISMODULE_CORE\n#include \"redismodule.h\"\n"),
];
const DISAGREE: &[(&str, &str)] = &[
    ("src/a.h", "#define T U\n"),
    ("src/b.h", "#define T V\n"),
    ("src/main.c", "#include \"a.h\"\n#include \"b.h\"\n"),
];
const AGREE: &[(&str, &str)] = &[
    ("src/a.h", "#define T U\n"),
    ("src/b.h", "#define T U\n"),
    ("src/main.c", "#include \"a.h\"\n#include \"b.h\"\n"),
];
const LOCAL: &[(&str, &str)] = &[("src/a.c", "\n\n#define T U\n")];
const SOURCE_ONLY: &[(&str, &str)] = &[("a.c", "#define U Other\n"), ("b.c", "int x;\n"), ("c.h", "#define V W\n")];
const TRANSITIVE: &[(&str, &str)] = &[
    ("src/base.h", "#define T U\n"),
    ("src/middle.h", "#include \"base.h\"\n"),
    ("src/main.c", "#include \"middle.h\"\n"),
];

fn u3_contract_rename(files: &[(&str, &str)], name: &str, file: &str, line: u32, expected: Option<&str>) {
    let mut ctx = MemoryContext::default();
    for &(path, source) in files {
        ctx.add_file(path, source);
        let basename = path.rsplit('/').next().unwrap();
        ctx.add_node(node(path, NodeKind::File, basename, basename, path, Language::C, 1));
        for (index, text) in source.lines().enumerate() {
            if let Some(spec) = text.strip_prefix("#include \"").and_then(|s| s.strip_suffix('"')) {
                let mut import = node(
                    &format!("{path}:{index}"), NodeKind::Import, spec, spec, path, Language::C,
                    u32::try_from(index + 1).unwrap(),
                );
                import.signature = Some(text.into());
                ctx.add_node(import);
            }
        }
    }
    let actual = CMacroRenameMemo::default().rename(
        name, file, line, Language::C, &ctx, &CppIncluderMemo::default(),
        &CppMacroMemo::default(), &JsImportResolver::new(),
    );
    assert_eq!(actual.as_deref(), expected);
}

// Rust's test harness reports each table row independently.
macro_rules! rename_cases {
    ($( $case:ident: ($files:expr, $name:expr, $file:expr, $line:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test] fn $case() { u3_contract_rename($files, $name, $file, $line, $expected); })+
    };
}

rename_cases! {
    u3_contract_rename_included: (HIREDIS, "sds", "src/redis-cli.c", 10, Some("hisds")),
    u3_contract_rename_unrelated: (HIREDIS, "sds", "src/server.h", 10, None),
    u3_contract_rename_flag_absent: (CONDITIONAL, "RedisModuleString", "src/a.c", 10, None),
    u3_contract_rename_flag_present: (CONDITIONAL, "RedisModuleString", "src/b.c", 10, Some("robj")),
    u3_contract_rename_disagreement: (DISAGREE, "T", "src/main.c", 10, None),
    u3_contract_rename_agreement: (AGREE, "T", "src/main.c", 10, Some("U")),
    u3_contract_rename_after_definition: (LOCAL, "T", "src/a.c", 9, Some("U")),
    u3_contract_rename_before_definition: (LOCAL, "T", "src/a.c", 1, None),
    u3_contract_rename_unknown: (HIREDIS, "unknown", "src/redis-cli.c", 10, None),
    u3_contract_rename_transitive: (TRANSITIVE, "T", "src/main.c", 10, Some("U")),
    // A source file's rename counts only in that file.
    u3_contract_rename_source_own: (SOURCE_ONLY, "U", "a.c", 10, Some("Other")),
    u3_contract_rename_source_other_source: (SOURCE_ONLY, "U", "b.c", 10, None),
    u3_contract_rename_source_header: (SOURCE_ONLY, "U", "c.h", 10, None),
}
