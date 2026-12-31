// codechi:test rit
//! `CMacroRenameMemo::clear`: the index is kept from the first read until `clear`.

use super::c_macro_rename_memo::CMacroRenameMemo;
use super::cpp_includer_memo::CppIncluderMemo;
use super::cpp_macro_memo::CppMacroMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::Language;

fn files(header: &str, source: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("m.h", header);
    ctx.add_file("a.c", source);
    ctx
}

#[test]
fn zut_rename_memo_keeps_the_first_read_until_cleared() {
    let mut memo = CMacroRenameMemo::default();
    // One walk memo throughout, so each define stays in force at line 2 of its own file.
    let (includers, macros, imports) = (CppIncluderMemo::default(), CppMacroMemo::default(), JsImportResolver::new());
    let rename = |memo: &CMacroRenameMemo, name: &str, file: &str, ctx: &MemoryContext| {
        memo.rename(name, file, 2, Language::C, ctx, &includers, &macros, &imports)
    };
    let first = files("#define T Real\n", "#define U Other\n");
    assert_eq!(rename(&memo, "T", "m.h", &first).as_deref(), Some("Real"));
    assert_eq!(rename(&memo, "U", "a.c", &first).as_deref(), Some("Other"));
    // A context whose files changed: the memo still answers from its first read.
    let changed = files("\n", "\n");
    assert_eq!(rename(&memo, "T", "m.h", &changed).as_deref(), Some("Real"));
    assert_eq!(rename(&memo, "U", "a.c", &changed).as_deref(), Some("Other"));
    memo.clear();
    assert!(memo.headers.borrow().is_none());
    assert!(memo.sources.borrow().is_empty());
    assert_eq!(rename(&memo, "T", "m.h", &changed), None);
    assert_eq!(rename(&memo, "U", "a.c", &changed), None);
}
