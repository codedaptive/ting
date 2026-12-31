// codechi:test rit
//! `CppMacroMemo::defined_at`.

use super::cpp_macro_memo::CppMacroMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn defined_at(files: &[(&str, &str)], line: u32, expected: bool) {
    let mut ctx = MemoryContext::default();
    for &(path, text) in files {
        ctx.add_file(path, text);
        let name = path.rsplit('/').next().unwrap();
        ctx.add_node(node(path, NodeKind::File, name, name, path, Language::C, 1));
    }
    assert_eq!(
        CppMacroMemo::default().defined_at("N", "a.c", line, Language::C, &ctx, &JsImportResolver::new()),
        expected
    );
}

macro_rules! cases {
    ($($name:ident: ($files:expr, $line:expr, $expected:expr)),* $(,)?) => {
        $(#[test] fn $name() { defined_at($files, $line, $expected); })*
    };
}

cases! {
    u2_contract_define_after: (&[("a.c", "\n#define N 1\n\n\n\n")], 5, true),
    u2_contract_define_before: (&[("a.c", "\n#define N 1\n\n\n\n")], 1, false),
    u2_contract_include_after: (&[("a.c", "\n\n#include \"x.h\"\n"), ("x.h", "#define N X\n")], 4, true),
    u2_contract_include_before: (&[("a.c", "\n\n#include \"x.h\"\n"), ("x.h", "#define N X\n")], 2, false),
    u2_contract_unknown_flag: (&[("a.c", "#include \"x.h\"\n"), ("x.h", "#ifdef FLAG\n#define N X\n#endif\n")], 2, false),
    u2_contract_defined_flag: (&[("a.c", "#define FLAG\n#include \"x.h\"\n"), ("x.h", "#ifdef FLAG\n#define N X\n#endif\n")], 3, true),
    u2_contract_include_guard: (&[("a.c", "#include \"x.h\"\n"), ("x.h", "#ifndef X_H\n#define X_H\n#define N M\n#endif\n")], 2, true),
    u2_contract_after_undef: (&[("a.c", "#define N 1\n\n#undef N\n")], 4, false),
    u2_contract_before_undef: (&[("a.c", "#define N 1\n\n#undef N\n")], 2, true),
    u2_contract_if_zero: (&[("a.c", "#if 0\n#define N 1\n#endif\n")], 4, false),
    u2_contract_if_one: (&[("a.c", "#if 1\n#define N 1\n#endif\n")], 4, true),
    zut_endif_unknown_parent_inherits: (&[("a.c", "#ifdef FLAG\n#if 1\n#endif\n#define N robj\n#endif\nN x\n")], 6, true),
    u2_contract_else_inactive: (&[("a.c", "#define F\n#ifdef F\n#else\n#define N x\n#endif\n")], 6, false),
    u2_contract_commented_define: (&[("a.c", "/*\n#define N 1\n*/\n")], 4, false),
    u2_contract_define_inline_comment: (&[("a.c", "#define N x /* note */\n")], 2, true),
    u2_contract_include_basename_fallback: (&[("a.c", "#include \"dir/x.h\"\n"), ("lib/dir/x.h", "#define N X\n")], 2, true),
}
