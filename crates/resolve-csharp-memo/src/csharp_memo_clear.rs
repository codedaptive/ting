//! `CsharpMemo::clear`.

use std::sync::PoisonError;

use crate::csharp_memo::CsharpMemo;

impl CsharpMemo {
    /// Forget everything kept so far.
    pub fn clear(&self) {
        self.supers.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.static_usings.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.namespace_scopes.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.project_usings.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.global_usings.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.type_arity.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.ancestors.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.aliases.lock().unwrap_or_else(PoisonError::into_inner).clear();
    }
}
