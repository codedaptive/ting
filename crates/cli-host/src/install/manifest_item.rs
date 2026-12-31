use super::{harness::Harness, item_kind::ItemKind};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct ManifestItem {
    pub kind: ItemKind,
    pub path: PathBuf,
    pub target: Option<PathBuf>,
    pub harness: Option<Harness>,
    pub scope: Option<String>,
    pub command: Option<String>,
    pub url: Option<String>,
    pub created_file: bool,
    pub created_servers: bool,
    pub digest: Option<String>,
}
