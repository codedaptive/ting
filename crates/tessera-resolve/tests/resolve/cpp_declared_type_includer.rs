//! Declared C/C++ member types across macro and include boundaries.

use ::resolve_driver::ReferenceResolver;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind};

type Files = &'static [(&'static str, &'static str)];
type Nodes = &'static [(&'static str, NodeKind, &'static str, &'static str, u32)];

const SDS_FILES: Files = &[
    ("deps/hiredis/sdscompat.h", "#define sds hisds\n"),
    ("deps/hiredis/sds.h", "typedef char *hisds;\n"),
    ("src/sds.h", "typedef char *sds;\n"),
    ("src/redis-cli.c", "#include \"../deps/hiredis/sdscompat.h\"\n#include \"../deps/hiredis/sds.h\"\nstruct S {\n  sds x;\n};\n"),
    ("src/server.h", "#include \"sds.h\"\nstruct client {\n  sds q;\n};\n"),
];
const SDS_NODES: Nodes = &[
    ("hisds", NodeKind::TypeAlias, "hisds", "deps/hiredis/sds.h", 1),
    ("sds", NodeKind::TypeAlias, "sds", "src/sds.h", 1),
    ("cli", NodeKind::Struct, "S", "src/redis-cli.c", 3),
    ("client", NodeKind::Struct, "client", "src/server.h", 2),
];
const MODULE_FILES: Files = &[
    ("src/redismodule.h", "#ifdef REDISMODULE_CORE\n#define RedisModuleString robj\n#endif\ntypedef struct RedisModuleString RedisModuleString;\n"),
    ("src/object.h", "struct robj {};\n"),
    ("src/core.c", "#define REDISMODULE_CORE\n#include \"object.h\"\n#include \"redismodule.h\"\nstruct Core {\n  RedisModuleString *s;\n};\n"),
    ("modules/m.c", "#include \"../src/redismodule.h\"\nstruct Module {\n  RedisModuleString *s;\n};\n"),
];
const MODULE_NODES: Nodes = &[
    ("module_string", NodeKind::TypeAlias, "RedisModuleString", "src/redismodule.h", 4),
    ("robj", NodeKind::Struct, "robj", "src/object.h", 1),
    ("core", NodeKind::Struct, "Core", "src/core.c", 4),
    ("module", NodeKind::Struct, "Module", "modules/m.c", 2),
];
const TEMPLATE_FILES: Files = &[("src/box.hpp", "struct R {};\n#define R T\ntemplate <class T>\nstruct Box {\n  R v;\n};\n")];
const TEMPLATE_NODES: Nodes = &[
    ("written_r", NodeKind::Struct, "R", "src/box.hpp", 1),
    ("box", NodeKind::Struct, "Box", "src/box.hpp", 4),
];
const DICT_FILES: Files = &[
    ("deps/hiredis/dict.h", "struct dict {};\n"),
    ("src/dict.h", "struct dict {};\n"),
    ("src/server.c", "#include \"../deps/hiredis/dict.h\"\nstruct server {\n  dict *d;\n};\n"),
];
const DICT_NODES: Nodes = &[
    ("hiredis_dict", NodeKind::Struct, "dict", "deps/hiredis/dict.h", 1),
    ("src_dict", NodeKind::Struct, "dict", "src/dict.h", 1),
    ("server", NodeKind::Struct, "server", "src/server.c", 2),
];
const ENTRY_COMPETING_FILES: Files = &[
    ("src/dict.h", "typedef struct dictEntry dictEntry;\nstruct dict {\n  dictEntry **table;\n};\n"),
    ("src/dict.c", "struct dictEntry {};\n"),
    ("src/internal/entry.c", "#include \"../dict.h\"\nstruct dictEntry {};\n"),
];
const ENTRY_COMPETING_NODES: Nodes = &[
    ("entry_alias", NodeKind::TypeAlias, "dictEntry", "src/dict.h", 1),
    ("near_struct", NodeKind::Struct, "dictEntry", "src/dict.c", 1),
    ("includer_struct", NodeKind::Struct, "dictEntry", "src/internal/entry.c", 2),
    ("dict", NodeKind::Struct, "dict", "src/dict.h", 2),
];
const KV_FILES: Files = &[
    ("src/kvstore.h", "typedef struct _kvstore kvstore;\n"),
    ("src/kvstore.c", "#include \"kvstore.h\"\nstruct _kvstore {};\n"),
];
const KV_NODES: Nodes = &[
    ("kv_alias", NodeKind::TypeAlias, "kvstore", "src/kvstore.h", 1),
    ("kv_struct", NodeKind::Struct, "_kvstore", "src/kvstore.c", 2),
];
const DISAGREE_FILES: Files = &[
    ("src/a.h", "#define T U\n"),
    ("src/b.h", "#define T V\n"),
    ("src/types.h", "struct T {};\nstruct U {};\nstruct V {};\n"),
    ("src/main.c", "#include \"a.h\"\n#include \"b.h\"\n#include \"types.h\"\nstruct Holder {\n  T value;\n};\n"),
];
const DISAGREE_NODES: Nodes = &[
    ("written_t", NodeKind::Struct, "T", "src/types.h", 1),
    ("renamed_u", NodeKind::Struct, "U", "src/types.h", 2),
    ("renamed_v", NodeKind::Struct, "V", "src/types.h", 3),
    ("holder", NodeKind::Struct, "Holder", "src/main.c", 4),
];

fn declared_type(files: Files, nodes: Nodes, language: Language, holder: &str, name: &str, file: &str, line: u32, expected: (&str, f64, ResolvedBy)) {
    let mut ctx = MemoryContext::default();
    for &(path, text) in files {
        ctx.add_file(path, text);
        let basename = path.rsplit('/').next().unwrap();
        ctx.add_node(node(path, NodeKind::File, basename, basename, path, language, 1));
        for (index, text) in text.lines().enumerate() {
            if let Some(spec) = text.strip_prefix("#include \"").and_then(|s| s.strip_suffix('"')) {
                let mut import = node(&format!("{path}:{index}"), NodeKind::Import, spec, spec, path, language, u32::try_from(index + 1).unwrap());
                import.signature = Some(text.into());
                ctx.add_node(import);
            }
        }
    }
    for &(id, kind, name, file, line) in nodes {
        ctx.add_node(node(id, kind, name, name, file, language, line));
    }
    let reference = uref(holder, name, EdgeKind::References.into(), file, language, line);
    let found = ReferenceResolver::new(&ctx).resolve_one(&reference)
        .map(|edge| (edge.target_node_id, edge.confidence, edge.resolved_by));
    assert_eq!(found, Some((expected.0.to_string(), expected.1, expected.2)));
}

// Each row is independently reported by the Rust test harness.
macro_rules! declared_type_cases {
    ($( $(#[$attr:meta])* $case:ident: ($files:expr, $nodes:expr, $language:expr, $holder:expr, $name:expr, $file:expr, $line:expr, $expected:expr) ),+ $(,)?) => {
        pub(crate) const DECLARED_TYPE_CASES: &[crate::Case] = &[
            $((stringify!($case), || { declared_type($files, $nodes, $language, $holder, $name, $file, $line, $expected); }),)+
        ];
    };
}

declared_type_cases! {
    // cpp-supertypes.ts:178-186; c-macro-renames.ts:93-104.
    rename_in_force: (SDS_FILES, SDS_NODES, Language::C, "cli", "sds", "src/redis-cli.c", 4, ("hisds", 0.9, ResolvedBy::QualifiedName)),
    // cpp-supertypes.ts:180-186; c-macro-renames.ts:94-104.
    rename_not_in_force: (SDS_FILES, SDS_NODES, Language::C, "client", "sds", "src/server.h", 3, ("sds", 0.9, ResolvedBy::QualifiedName)),
    // cpp-macro-visibility.ts:100-120; cpp-supertypes.ts:180-186.
    flag_enabled: (MODULE_FILES, MODULE_NODES, Language::C, "core", "RedisModuleString", "src/core.c", 5, ("robj", 0.9, ResolvedBy::QualifiedName)),
    // cpp-macro-visibility.ts:100-120; cpp-supertypes.ts:180-186.
    flag_not_enabled: (MODULE_FILES, MODULE_NODES, Language::C, "module", "RedisModuleString", "modules/m.c", 3, ("module_string", 0.9, ResolvedBy::QualifiedName)),
    // cpp-supertypes.ts:180-186, 263-267: a renamed parameter falls back to the written name;
    // index.ts:1617-1621 and type-parameters.ts:90-95 gate the written name, not the rename.
    renamed_to_template_parameter_falls_back: (TEMPLATE_FILES, TEMPLATE_NODES, Language::Cpp, "box", "R", "src/box.hpp", 5, ("written_r", 0.9, ResolvedBy::QualifiedName)),
    // cpp-supertypes.ts:398-411, 422-437: the included header wins over the nearer one.
    multiple_declarations: (DICT_FILES, DICT_NODES, Language::C, "server", "dict", "src/server.c", 3, ("hiredis_dict", 0.9, ResolvedBy::QualifiedName)),
    // cpp-supertypes.ts:412-414: only the definition in an includer is eligible, not the nearer source.
    alias_defined_by_its_includer_not_the_nearest: (ENTRY_COMPETING_FILES, ENTRY_COMPETING_NODES, Language::C, "dict", "dictEntry", "src/dict.h", 3, ("includer_struct", 0.9, ResolvedBy::QualifiedName)),
    // cpp-supertypes.ts:182-186, 194-205: the source-only definition is an exact-match fallback.
    header_alias_source_struct: (KV_FILES, KV_NODES, Language::C, "kv_alias", "_kvstore", "src/kvstore.h", 1, ("kv_struct", 0.7, ResolvedBy::ExactMatch)),
    // c-macro-renames.ts:93-104; cpp-supertypes.ts:180-186: disagreement leaves the written name.
    conflicting_renames: (DISAGREE_FILES, DISAGREE_NODES, Language::C, "holder", "T", "src/main.c", 5, ("written_t", 0.9, ResolvedBy::QualifiedName)),
}
