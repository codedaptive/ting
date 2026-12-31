// codechi:test rit
use super::python_memo_from_imports;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use std::collections::HashMap;

/// A file's `from` imports are parsed from the file as read, and an unreadable file has none.
#[test]
fn zut_python_memo_from_imports_parses_the_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "from pkg.mod import red as r, blue\n");
    let memo = ExactNameMemo::default();
    assert_eq!(*python_memo_from_imports("a.py", &ctx, &memo), HashMap::from([("r".into(), "pkg.mod".into()), ("blue".into(), "pkg.mod".into())]));
    assert!(python_memo_from_imports("missing.py", &ctx, &memo).is_empty());
}

/// The imports are worked out once per file per memo: a file changed afterwards keeps its first answer in the same
/// memo, and a new memo reads it again.
#[test]
fn zut_python_memo_from_imports_once_per_file_and_memo() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "from one import red\n");
    let memo = ExactNameMemo::default();
    let first = python_memo_from_imports("a.py", &ctx, &memo);
    ctx.add_file("a.py", "from two import blue\n");
    assert_eq!(python_memo_from_imports("a.py", &ctx, &memo), first);
    assert_eq!(*first, HashMap::from([("red".into(), "one".into())]));
    let fresh = python_memo_from_imports("a.py", &ctx, &ExactNameMemo::default());
    assert_eq!(*fresh, HashMap::from([("blue".into(), "two".into())]));
}
