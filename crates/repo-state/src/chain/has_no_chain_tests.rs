// codechi:test zut
use std::path::Path;

use super::has_no_chain;
use super::read_folder_lineage_tests::FolderVcs;
use crate::{Layer, Lineage, Revision, VcsError};

#[test]
fn has_no_chain_only_without_a_lower_layer() {
    let layer = |tip: &str| Layer {
        branch: None,
        commit: Revision(tip.into()),
        base: None,
        changes: vec![],
    };
    for (answer, expected) in [
        (Ok(Lineage::Flat), Ok(true)),
        (Err(VcsError::Failed("no commit".into())), Ok(true)),
        (Ok(Lineage::Layers(vec![layer("own")])), Ok(true)),
        (Ok(Lineage::Layers(vec![layer("base"), layer("own")])), Ok(false)),
        (Err(VcsError::Unavailable), Err(VcsError::Unavailable)),
    ] {
        assert_eq!(has_no_chain(&FolderVcs::Read(answer.clone()), Path::new("repo")), expected, "{answer:?}");
    }
}
