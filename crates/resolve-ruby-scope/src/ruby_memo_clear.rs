//! `RubyMemo::clear`.

use std::sync::PoisonError;

use crate::ruby_memo::RubyMemo;

impl RubyMemo {
    /// Forget every mixin, ancestry, method owner and file scope worked out so far (the graph or the files changed).
    pub fn clear(&self) {
        self.mixins.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.ancestry.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.method_owners.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.file_scopes.lock().unwrap_or_else(PoisonError::into_inner).clear();
    }
}
