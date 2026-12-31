// codechi:test rit
use super::is_python_project_module;
use crate::name_match::ExactNameMemo;
use ::resolve_base::import_path::PythonModuleIndex;
use std::cell::Cell;

/// Fork name-matcher.ts:4918-4941 with the index the import resolver builds once: two modules from two files share
/// one index build, and `clear` drops it.
#[test]
fn zut_python_project_module_builds_index_once_until_clear() {
    let memo = ExactNameMemo::default();
    let builds = Cell::new(0);
    let build = || {
        builds.set(builds.get() + 1);
        PythonModuleIndex::default()
    };
    assert!(!is_python_project_module("external.one", "a.py", &memo, build));
    assert!(!is_python_project_module("external.two", "b.py", &memo, build));
    assert_eq!(builds.get(), 1);
    memo.clear();
    is_python_project_module("external.one", "a.py", &memo, build);
    assert_eq!(builds.get(), 2);
}

/// Fork name-matcher.ts:4928-4930,4938: each (file, module) answer is kept, so asking again needs no index at all.
#[test]
fn zut_python_project_module_keeps_each_answer() {
    let memo = ExactNameMemo::default();
    assert!(!is_python_project_module("external.one", "a.py", &memo, PythonModuleIndex::default));
    *memo.python.index.lock().unwrap() = None;
    assert!(!is_python_project_module("external.one", "a.py", &memo, || unreachable!("answered from the memo")));
}

mod integration {
    use super::*;
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::import_path::build_python_module_index;

    /// Fork name-matcher.ts:4918-4941: a module an indexed file is, is the project's; one no file is, is not.
    #[test]
    fn zit_python_project_module_over_the_index() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("pkg/local.py", "def red(): pass");
        ctx.add_file("a.py", "");
        let memo = ExactNameMemo::default();
        assert!(is_python_project_module("pkg.local", "a.py", &memo, || build_python_module_index(&ctx)));
        assert!(!is_python_project_module("external.lib", "a.py", &memo, || build_python_module_index(&ctx)));
    }
}
