//! `ItemKind`: what a manifest item is, which decides how uninstall checks and removes it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Binary,
    Link,
    Dir,
    Skill,
    Mcp,
    Service,
}

impl ItemKind {
    pub const ALL: [ItemKind; 6] =
        [ItemKind::Binary, ItemKind::Link, ItemKind::Dir, ItemKind::Skill, ItemKind::Mcp, ItemKind::Service];
}
