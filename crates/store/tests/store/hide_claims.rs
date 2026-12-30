// codechi:test zit
use std::collections::BTreeSet;

use shared::Edge;
use store::layer_file::{EdgeOverride, LayerFileReads, LayerFileWrites, OverrideCause};
use store::{EdgeKey, HideCauses, LayeredStore, Store, StoreBatch, SynthesisWrites};

use crate::rows::{call, file, node};
use crate::temp_dir::TempDir;

fn fixture(label: &str) -> (TempDir, Store, Edge) {
    let dir = TempDir::new(label);
    let base = Store::open_writer(&dir.index()).unwrap();
    let mut edge = call("source", "target", Some(3));
    edge.metadata = serde_json::json!({"synthesizedBy": "test"}).as_object().cloned();
    base.write_batch(&StoreBatch {
        nodes: &[node("source", "source", "source.rs", 1), node("target", "target", "target.rs", 1)],
        files: &[file("source.rs", "source"), file("target.rs", "target")],
        edges: std::slice::from_ref(&edge),
        ..Default::default()
    }).unwrap();
    base.finish_index_job(&StoreBatch::default(), &[], 1).unwrap();
    let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
    (dir, handle, edge)
}

fn synthesis_and_reach_claims(synthesis_first: bool) {
    let (_dir, store, edge) = fixture("synthesis-and-reach-claims");
    let key = EdgeKey::from(&edge);
    let cause = OverrideCause::Name("a".into());
    let causes = BTreeSet::from([cause.clone()]);
    let hide = HideCauses::from([(key.clone(), causes.clone())]);

    if synthesis_first {
        SynthesisWrites::replace_synthesized_edges(&store, &[], &[]).unwrap();
        assert_eq!(store.hides().unwrap().hidden_edges, [key.clone()]);
        store.delete_edges_by_key(&[key.clone()], &hide).unwrap();
    } else {
        store.delete_edges_by_key(&[key.clone()], &hide).unwrap();
        SynthesisWrites::replace_synthesized_edges(&store, &[], &[]).unwrap();
    }
    assert_eq!(store.edge_overrides().unwrap(), [EdgeOverride { hidden: key.clone(), causes }]);
    assert_eq!(store.hides().unwrap().hidden_edges, [key.clone()]);

    store.drop_override_causes(&[cause]).unwrap();
    assert_eq!(store.hides().unwrap().hidden_edges, [key]);
    store.return_paths_to_base(&["target.rs"]).unwrap();
    assert!(store.hides().unwrap().hidden_edges.is_empty());
    assert!(store.edge_overrides().unwrap().is_empty());
}

macro_rules! claim_order_cases {
    ($( $name:ident => $synthesis_first:expr ),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                synthesis_and_reach_claims($synthesis_first);
            }
        )*
    };
}

claim_order_cases! {
    synthesis_then_reach_keeps_the_synthesis_claim => true,
    reach_then_synthesis_keeps_the_synthesis_claim => false,
}

#[test]
fn stale_base_edge_id_adds_causes_without_deleting_the_own_edge() {
    let (_dir, store, edge) = fixture("stale-base-edge-id-own-edge");
    let key = EdgeKey::from(&edge);
    let id = store.resolution_edges_by_source_files(&["source.rs".into()]).unwrap()[0].edge_id;
    let a = OverrideCause::Name("a".into());
    let b = OverrideCause::Name("b".into());
    assert_eq!(store.delete_edges_by_id(&[id], &HideCauses::from([(id, BTreeSet::from([a.clone()]))])).unwrap(), 1);
    assert_eq!(store.edge_overrides().unwrap(), [EdgeOverride { hidden: key.clone(), causes: BTreeSet::from([a.clone()]) }]);
    store.write_batch(&StoreBatch { edges: std::slice::from_ref(&edge), ..Default::default() }).unwrap();
    assert_eq!(store.edges_out("source", &[]).unwrap(), [edge.clone()]);
    assert_eq!(store.delete_edges_by_id(&[id], &HideCauses::from([(id, BTreeSet::from([b.clone()]))])).unwrap(), 0);
    assert_eq!(store.edge_overrides().unwrap(), [EdgeOverride { hidden: key.clone(), causes: BTreeSet::from([a, b]) }]);
    assert_eq!(store.hides().unwrap().hidden_edges, [key]);
    assert_eq!(store.edges_out("source", &[]).unwrap(), [edge]);
}
