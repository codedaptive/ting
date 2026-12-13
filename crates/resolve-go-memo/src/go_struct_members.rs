//! `GoStructMembers`: the fields and embedded types a Go struct declares.

use std::collections::HashMap;
use std::rc::Rc;

/// A struct's fields, each name's type as written, and the types it embeds (fork `GoStructMembers`,
/// `src/resolution/name-matcher.ts:26838-26843`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct GoStructMembers {
    pub fields: HashMap<String, String>,
    /// As written, a pointer's without its `*`.
    pub embedded: Vec<String>,
    /// The struct's type parameters with their constraints.
    pub params: Rc<HashMap<String, String>>,
}
