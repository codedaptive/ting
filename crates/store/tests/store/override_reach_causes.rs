// codechi:test zit
use std::collections::BTreeSet;

use store::layer_file::{EdgeOverride, LayerFileReads, LayerFileWrites, OverrideCause, ReferenceOverride};
use store::{EdgeKey, LayeredStore, ReferenceKey, Store};

use crate::rows::{call, reference};
use crate::temp_dir::TempDir;

#[test]
fn override_reach_causes_round_trip_and_drop_last_hide() {
    let dir = TempDir::new("override-reach-causes");
    let base = Store::open_writer(&dir.index()).unwrap();
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    let name = OverrideCause::Name("run".into());
    let config = OverrideCause::ModuleConfigurationFile("Cargo.toml".into());
    let node = OverrideCause::UnpairedNode("node".into());
    let mut edge = EdgeOverride {
        hidden: EdgeKey::from(&call("source", "target", Some(3))),
        causes: BTreeSet::from([name.clone(), config.clone(), node.clone()]),
    };
    let mut reference = ReferenceOverride {
        hidden: ReferenceKey::from(&reference("source", "run", "a.rs")),
        causes: edge.causes.clone(),
    };
    layer.replace_edge_overrides(&[edge.clone()]).unwrap();
    layer.replace_reference_overrides(&[reference.clone()]).unwrap();
    assert_eq!(layer.edge_overrides().unwrap(), [edge.clone()]);
    assert_eq!(layer.reference_overrides().unwrap(), [reference.clone()]);
    for (removed, count) in [(vec![config], 0), (vec![name], 0), (vec![node], 2)] {
        assert_eq!(layer.drop_override_causes(&removed).unwrap(), count);
        for cause in &removed { edge.causes.remove(cause); reference.causes.remove(cause); }
        if count == 0 {
            assert_eq!(layer.edge_overrides().unwrap(), [edge.clone()]);
            assert_eq!(layer.reference_overrides().unwrap(), [reference.clone()]);
            assert_eq!(layer.hides().unwrap().hidden_edges, [edge.hidden.clone()]);
            assert_eq!(layer.hides().unwrap().hidden_references, [reference.hidden.clone()]);
        } else {
            assert!(layer.edge_overrides().unwrap().is_empty());
            assert!(layer.reference_overrides().unwrap().is_empty());
            assert!(layer.hides().unwrap().hidden_edges.is_empty());
            assert!(layer.hides().unwrap().hidden_references.is_empty());
        }
    }
}
