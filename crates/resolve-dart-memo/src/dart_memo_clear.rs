//! `DartMemo::clear`.

use std::sync::PoisonError;

use resolve_dart_chain_text::DartChainMemo;
use crate::dart_memo::DartMemo;
use resolve_dart_directives::DartLibraries;

impl DartMemo {
    /// Forget everything kept so far: the library model (fork `clearDartLibraryMemos`, `dart-libraries.ts:398-400`),
    /// each file's local scopes (`clearDartLocalScopeMemos`, `dart-local-scope.ts:46-48`), and the chain-link typing's
    /// code, name uses, return types, lineages, extension owners, getters and setters (`clearNameMatcherMemos`,
    /// `name-matcher.ts:22572-22579`; its `DART_CONSTRUCTORS`, `:22575`, has no memo here: `is_dart_constructor` reads
    /// the file through `ExactNameMemo` each time).
    pub fn clear(&self) {
        *self.libraries.lock().unwrap_or_else(PoisonError::into_inner) = DartLibraries::default();
        self.local_scopes.lock().unwrap_or_else(PoisonError::into_inner).clear();
        *self.chain.lock().unwrap_or_else(PoisonError::into_inner) = DartChainMemo::default();
    }
}
