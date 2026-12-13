use serde::{Deserialize, Serialize};

/// The `syncPaths` result: the accepted paths, root-relative with `/` separators, sorted and without repeats; the
/// refused ones in request order; and how many files the sync added, changed or removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathsSync {
    pub accepted: Vec<String>,
    pub refused: Vec<RefusedPath>,
    pub changed: usize,
}

/// Why a `syncPaths` request refused one of its paths: it is absolute, has any `..` component (even one that stays
/// inside), or leads out through a symlink or through a link that cannot be resolved (`outsideRoot`); discovery would
/// not keep it by its name (`notIndexable`); or the root's scope matcher ignores it (`ignored`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RefusalReason {
    OutsideRoot,
    NotIndexable,
    Ignored,
}

/// A refused path as the request spelled it, and why it was refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefusedPath {
    pub path: String,
    pub reason: RefusalReason,
}
