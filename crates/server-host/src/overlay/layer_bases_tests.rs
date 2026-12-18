// codechi:test zut
use super::layer_bases::layer_bases;
use ::builder::registry::{ProjectKind, ProjectLayer};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn layer(root: &str, kind: ProjectKind, base: &str) -> (PathBuf, ProjectLayer) {
    let record = ProjectLayer { root: root.to_string(), kind, base: base.to_string() };
    (PathBuf::from(root), record)
}

#[test]
fn layer_bases_follows_overlays_down_to_the_first_plain_index() {
    let records: HashMap<PathBuf, ProjectLayer> = HashMap::from([
        layer("/plain", ProjectKind::Index, "/elsewhere"),
        layer("/one", ProjectKind::Overlay, "/plain"),
        layer("/top", ProjectKind::Overlay, "/mid"),
        layer("/mid", ProjectKind::Overlay, "/bottom"),
        layer("/loop-a", ProjectKind::Overlay, "/loop-b"),
        layer("/loop-b", ProjectKind::Overlay, "/loop-a"),
    ]);
    let rows: [(&str, Vec<&str>); 5] = [
        ("/unregistered", vec![]),
        ("/plain", vec![]),
        ("/one", vec!["/plain"]),
        ("/top", vec!["/mid", "/bottom"]),
        ("/loop-a", vec!["/loop-b", "/loop-a", "/loop-b", "/loop-a", "/loop-b", "/loop-a", "/loop-b", "/loop-a"]),
    ];
    for (root, want) in rows {
        let got = layer_bases(Path::new(root), |at| records.get(at).cloned());
        let want: Vec<PathBuf> = want.into_iter().map(PathBuf::from).collect();
        assert_eq!(got, want, "{root}");
    }
}
