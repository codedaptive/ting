//! `ExactNameMemo::clear`.

use std::sync::PoisonError;

use crate::exact_name_memo::ExactNameMemo;

impl ExactNameMemo {
    /// Forget every file read and scan made so far (the graph or the files changed).
    pub fn clear(&self) {
        self.files.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.no_receiver_lines.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.sealed_modules.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.esm_export_lists.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.local_bindings.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.kotlin_file_scopes.lock().unwrap_or_else(PoisonError::into_inner).clear();
        *self.package_objects.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.csharp.clear();
        self.dart.clear();
        self.python.clear();
        self.ruby.clear();
        self.ts_field.clear();
    }
}
