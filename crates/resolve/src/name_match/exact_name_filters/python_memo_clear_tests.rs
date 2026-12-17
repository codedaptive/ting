// codechi:test rit
use super::python_memo::PythonMemo;
use ::resolve_base::import_path::PythonModuleIndex;
use std::collections::HashMap;
use std::sync::Arc;

/// `PythonMemo::clear` empties every cache: the module index, code lines, imports, project-module and binding answers.
#[test]
fn zut_python_memo_clear_empties_every_cache() {
    let memo = PythonMemo::default();
    *memo.index.lock().unwrap() = Some(PythonModuleIndex::default());
    memo.code.lock().unwrap().insert("a.py".into(), Arc::new((vec!["red = 1".into()], vec![true])));
    memo.from_imports.lock().unwrap().insert("a.py".into(), Arc::new(HashMap::from([("red".into(), "pkg".into())])));
    memo.project_modules.lock().unwrap().insert(("a.py".into(), "pkg".into()), true);
    memo.bound_below.lock().unwrap().insert(("a.py".into(), String::new(), "red".into()), Some(-1));
    memo.clear();
    assert!(memo.index.lock().unwrap().is_none());
    assert!(memo.code.lock().unwrap().is_empty());
    assert!(memo.from_imports.lock().unwrap().is_empty());
    assert!(memo.project_modules.lock().unwrap().is_empty());
    assert!(memo.bound_below.lock().unwrap().is_empty());
}

mod integration {
    use super::super::is_python_project_module;
    use crate::name_match::ExactNameMemo;
    use ::resolve_base::import_path::PythonModuleIndex;
    use std::cell::Cell;

    /// After `clear`, the next project-module question builds the module index again.
    #[test]
    fn zit_python_memo_clear_rebuilds_the_module_index() {
        let memo = ExactNameMemo::default();
        let builds = Cell::new(0);
        let build = || {
            builds.set(builds.get() + 1);
            PythonModuleIndex::default()
        };
        is_python_project_module("pkg", "a.py", &memo, build);
        memo.python.clear();
        is_python_project_module("pkg", "a.py", &memo, build);
        assert_eq!(builds.get(), 2);
    }
}
