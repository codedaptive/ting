// codechi:test zit
use store::identity::{graph_identity, GraphIdentityFields, IdentityRecord, OwnGeneration, OwnGenerationInputs};
use store::layer_file::{LayerBelow, LayerFileReads, LayerFileWrites};
use store::location::{graph_file_path, own_generation_file_path};
use store::{LayeredStore, Store, StoreBatch};

use crate::temp_dir::TempDir;

#[test]
fn layers_below_are_replaced_and_nearest_first() {
    let near = LayerBelow { depth: 1, identity: "parent-id".into(), commit: "parent-commit".into(), scope_digest: "parent-scope".into() };
    let far = LayerBelow { depth: 2, identity: "root-id".into(), commit: "root-commit".into(), scope_digest: "root-scope".into() };
    let replacement = LayerBelow { depth: 1, identity: "new-id".into(), commit: "new-commit".into(), scope_digest: "new-scope".into() };
    for (name, pins, expected) in [
        ("root", vec![], vec![]),
        ("graph", vec![near.clone()], vec![near.clone()]),
        ("own", vec![far.clone(), near.clone()], vec![near.clone(), far.clone()]),
    ] {
        let dir = TempDir::new(name);
        let fields = GraphIdentityFields { store_format: 15, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: if name == "graph" { Some("parent-id".into()) } else { None }, outside_inputs_digest: "outside".into() };
        let path = if name == "own" { own_generation_file_path(&dir.join("repo").join(".ccting"), 3) } else { graph_file_path(&dir.join("state"), &graph_identity(&fields)) };
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let base = Store::open_writer(&dir.index()).unwrap();
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap().into_store();
        let record = if name == "own" { IdentityRecord::Own { generation: OwnGeneration { folder: dir.join("repo").canonicalize().unwrap().to_str().unwrap().into(), index_folder: ".ccting".into(), generation: 3 }, inputs: OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None }, layers_below: vec![] } } else { IdentityRecord::Graph(fields) };
        layer.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
        layer.replace_layers_below(&pins).unwrap();
        assert_eq!(layer.layers_below_nearest_first().unwrap(), expected, "{name}");
        layer.replace_layers_below(std::slice::from_ref(&replacement)).unwrap();
        assert_eq!(layer.layers_below_nearest_first().unwrap(), [replacement.clone()], "{name}");
    }
}
