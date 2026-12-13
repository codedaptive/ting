//! `PythonMemo`: the Python bare-call filter's evidence, kept in `ExactNameMemo`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use ::resolve_base::import_path::PythonModuleIndex;

/// The fork's per-context memos of the Python bare-call filter (`name-matcher.ts` at 4fdda779), one per resolver.
/// `PythonModuleIndex` holds a `RefCell`, so it is kept under its lock rather than behind an `Arc`. `clear` drops
/// everything.
#[derive(Debug, Default)]
pub struct PythonMemo {
    /// The project's module index, built on the first outside-import question and kept until `clear` (the fork asks
    /// `resolveModuleFile`, whose resolver builds its index once).
    pub index: Mutex<Option<PythonModuleIndex>>,
    /// Per file: its comment-stripped code lines and which of them start a statement (`PY_LOCAL_FILE`, `:4798`, and
    /// `PYTHON_STATEMENT_STARTS`, `:565`).
    pub code: Mutex<HashMap<String, Arc<(Vec<String>, Vec<bool>)>>>,
    /// Per file: each `from X import name`'s bound name and module (`PY_IMPORTS`, `:4886`).
    pub from_imports: Mutex<HashMap<String, Arc<HashMap<String, String>>>>,
    /// Per importing file and module: whether a project file is that module (`PY_MODULE_LOCAL`, `:4887`).
    pub project_modules: Mutex<HashMap<(String, String), bool>>,
    /// Per file, calling function id (empty at top level) and name: `python_bound_below`'s answer (`PY_LOCAL_BINDS`,
    /// `:4792`).
    pub bound_below: Mutex<HashMap<(String, String, String), Option<i64>>>,
}
