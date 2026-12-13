//! `CfnptrFacts`: everything the cfnptr sweep collects from one file.

use super::CfnptrStructOut;

/// One file's sweep facts (upstream's `CfnptrFacts`, the kernel's `FileFacts`; `kernel/src/cfnptr.rs` has the scan
/// behind each field, and the fork's `src/resolution/c-fnptr-synthesizer.ts` the regex it reproduces).
/// Classification and linking stay with the caller, resolve's fn-pointer synthesizer. Every list except
/// `fn_ptr_typedefs`, `fn_type_typedefs`, `structs` and `includes` is distinct, in first-seen order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CfnptrFacts {
    /// Names typedef'd as function pointers: `typedef void (*name)(int);`.
    pub fn_ptr_typedefs: Vec<String>,
    /// Names typedef'd as function types: `typedef void name(int);`.
    pub fn_type_typedefs: Vec<String>,
    /// The input structs' fields, in input order.
    pub structs: Vec<CfnptrStructOut>,
    pub inline_ptr: bool,
    pub inline_types: Vec<String>,
    pub inline_tags: Vec<String>,
    pub init_tokens: Vec<String>,
    /// `*`-prefixed when the declaration carried the pointer star.
    pub array_elems: Vec<String>,
    pub alias_names: Vec<String>,
    /// Field-to-field assignment pairs, `lfield\0rfield`.
    pub d_pairs: Vec<String>,
    pub dispatch_fields: Vec<String>,
    pub array_dispatch_names: Vec<String>,
    /// Raw `#include "..."` captures in source order, not deduplicated (read from the raw text, so a commented-out
    /// include is captured too).
    pub includes: Vec<String>,
}
