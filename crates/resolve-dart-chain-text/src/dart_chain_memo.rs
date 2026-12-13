//! `DartChainMemo`: what the typed reading of Dart chain links keeps for one resolver.

use std::collections::HashMap;
use std::sync::Arc;

use crate::dart_code::DartCode;
use crate::dart_extension_owner::DartExtensionOwner;
use resolve_dart_members_lineage::DartLineage;

/// The per-resolver memos of the fork's Dart chain typing (`name-matcher.ts` at 4fdda779), kept in `DartMemo::chain`
/// and dropped by `DartMemo::clear`. The fork bounds `DART_CODE` at 64 files (`:5474`) and `DART_NAME_USES` at
/// 4096 keys (`:6076`) by evicting the oldest entry; an evicted entry is worked out again to the same answer, so
/// these keep every entry. Node keys are node ids.
#[derive(Debug, Default)]
pub struct DartChainMemo {
    /// Per file: its blanked code, `None` when it cannot be read (`DART_CODE`, `:5455`).
    pub code: HashMap<String, Option<Arc<DartCode>>>,
    /// By file and name: the byte offsets where the name is written, not as a member (`DART_NAME_USES`, `:6066`).
    pub name_uses: HashMap<(String, String), Arc<Vec<usize>>>,
    /// Per function: its declared return type as a simple name and the type parameters it declares itself, `None`
    /// when it has none the typing reads (`DART_RETURN_TYPES`, `:5841`).
    pub return_types: HashMap<String, Option<(String, Vec<String>)>>,
    /// Per type: it and each type it extends, mixes in or implements, by supertype distance, in the order found
    /// (`DART_LINEAGES`, `:6211`).
    pub lineages: HashMap<String, Arc<DartLineage>>,
    /// Per member: the extension declaring it, `None` for a class's, mixin's or enum's member
    /// (`DART_EXTENSION_OWNERS`, `:6212`).
    pub extension_owners: HashMap<String, Option<Arc<DartExtensionOwner>>>,
    /// Per member: whether it is a getter (`DART_GETTERS`, `:6213`).
    pub getters: HashMap<String, bool>,
    /// Per member: whether it is a setter (`DART_SETTERS`, `:6277`).
    pub setters: HashMap<String, bool>,
}
