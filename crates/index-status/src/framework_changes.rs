//! `FrameworkChanges`: the frameworks detected or lost since the last full index.

/// The fork's `getFrameworkChangesSinceIndex` result (`4fdda779`, `src/index.ts`:1097-1117): framework names
/// detected now but not at the last full index (`added`) and the reverse (`removed`). Each list is sorted and holds
/// each name once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FrameworkChanges {
    /// Frameworks found since the last full index.
    pub added: Vec<String>,
    /// Frameworks the last full index had that are gone now.
    pub removed: Vec<String>,
}
