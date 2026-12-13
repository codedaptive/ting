//! `ItemKind::name`: the kind's name in the manifest file.

use super::item_kind::ItemKind;

impl ItemKind {
    pub fn name(self) -> &'static str {
        match self {
            ItemKind::Binary => "binary",
            ItemKind::Link => "link",
            ItemKind::Dir => "dir",
            ItemKind::Skill => "skill",
            ItemKind::Mcp => "mcp",
            ItemKind::Service => "service",
        }
    }
}
