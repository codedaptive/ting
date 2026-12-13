//! `SwiftMemo`: what the Swift type-visibility rules have worked out, and the `supertype_names` answers of every
//! language, kept for one resolver.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use resolve_scope_data::Memo;
use crate::re_exports::ReExports;
use shared_model::Node;

/// The fork's `Memo`, one per context: dropped with `clear` when the graph changes (`clearSwiftTypeVisibility`).
/// Its fields are the Swift type-visibility rules' memos, except `supertypes`, which holds `supertype_names` answers
/// for every language. A `SwiftMemo` serves one context: its supertype answers are tagged with that context's
/// supertype generation, which is not comparable with another context's, so whoever reuses one across contexts must
/// `clear` it first.
#[derive(Debug, Default)]
pub struct SwiftMemo {
    pub extension: Memo<bool>,
    pub declaration: Memo<Option<Node>>,
    pub conformances: Memo<Vec<String>>,
    pub clauses: Memo<Vec<String>>,
    pub inherited: Memo<Arc<BTreeSet<String>>>,
    pub owners: Memo<Option<String>>,
    pub type_owners: Memo<Option<String>>,
    pub imports: Memo<Arc<BTreeSet<String>>>,
    /// Per caller file: the module names it sees through imports and `@_exported` re-exports.
    pub seen: Memo<Arc<BTreeSet<String>>>,
    pub lines: Memo<Option<Arc<Vec<String>>>>,
    /// Per `"{language} {type_name}"`: `supertype_names`' answer and the context's supertype generation it was
    /// computed under (the fork's `supertypeMemo`, index.ts:419-421). The memo serves one context: its generation is
    /// that context's, so a memo reused for another context must be cleared first.
    pub supertypes: Memo<(u64, Vec<String>)>,
    /// The project's `@_exported import`s, read once.
    pub re_exports: Mutex<Option<Arc<ReExports>>>,
}
