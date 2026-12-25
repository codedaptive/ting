// codechi:test zut
use std::path::Path;

use super::lineage_has_layers;
use super::read_folder_lineage_tests::FolderVcs;
use crate::{Layer, Lineage, Revision, VcsError};

fn layers(branches: &[&str]) -> Result<Lineage, VcsError> {
    Ok(Lineage::Layers(
        branches
            .iter()
            .map(|branch| Layer {
                branch: Some((*branch).into()),
                commit: Revision(format!("{branch}-tip")),
                base: None,
                changes: vec![],
            })
            .collect(),
    ))
}

#[test]
fn lineage_has_layers_from_two_levels_up() {
    for (case, lineage, expected) in [
        ("flat", Ok(Lineage::Flat), false),
        ("unborn", Err(VcsError::Failed("no commit".into())), false),
        ("one level", layers(&["main"]), false),
        ("two levels", layers(&["main", "zone"]), true),
        ("four levels", layers(&["main", "zone", "feature", "request"]), true),
    ] {
        assert_eq!(lineage_has_layers(&FolderVcs::Read(lineage), Path::new("repo")), expected, "{case}");
    }
}
