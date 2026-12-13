//! `PythonMemo::clear`.

use std::sync::PoisonError;

use crate::python_memo::PythonMemo;

impl PythonMemo {
    /// Forget everything kept so far, the module index included.
    pub fn clear(&self) {
        *self.index.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.code.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.from_imports.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.project_modules.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.bound_below.lock().unwrap_or_else(PoisonError::into_inner).clear();
    }
}
