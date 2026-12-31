// codechi:test zut
use super::open_status_own_layer_with::status_branches;
use ::repo_state::{FolderLineage, Layer, Revision};

#[test]
fn status_branches_names_every_level_below_the_checkout() {
    let layered = |branches: &[Option<&str>]| {
        FolderLineage::Layers(
            branches
                .iter()
                .map(|branch| Layer {
                    branch: branch.map(str::to_owned),
                    commit: Revision("tip".into()),
                    base: None,
                    changes: vec![],
                })
                .collect(),
        )
    };
    let cases: [(&str, FolderLineage, Option<&[&str]>); 6] = [
        ("flat", FolderLineage::Flat, None),
        ("unborn", FolderLineage::Unborn, None),
        ("one level", layered(&[Some("main")]), None),
        ("two levels", layered(&[Some("main"), Some("own")]), Some(&["main"])),
        ("three levels", layered(&[Some("main"), Some("middle"), Some("own")]), Some(&["main", "middle"])),
        ("unnamed level below", layered(&[Some("main"), None, Some("own")]), Some(&[])),
    ];
    for (name, lineage, expected) in cases {
        let expected = expected.map(|names| names.iter().map(|branch| (*branch).to_owned()).collect::<Vec<_>>());
        assert_eq!(status_branches(&lineage), expected, "{name}");
    }
}
