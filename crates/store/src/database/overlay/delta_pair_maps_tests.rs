// codechi:test zut
use std::collections::{HashMap, HashSet};

use super::delta_pair_maps::delta_pair_maps;
use super::hidden_region::HiddenRegion;

#[test]
fn zut_delta_pair_maps_require_a_held_base_and_existing_layer_node_in_each_state() {
    let mut region = HiddenRegion::default();
    region.pairs.insert("changed".into(), vec!["old".into()]);
    region.pairs.insert("removed".into(), vec!["other".into()]);
    region.pairs.insert("added".into(), vec![]);
    region.ids.insert("gone".into(), true);
    region.ids.insert("new".into(), false);
    let live = HashMap::from([
        ("changed".into(), vec!["replacement".into()]),
        ("added".into(), vec!["existing".into()]),
        ("deleted_node".into(), vec!["gone".into()]),
        ("created_node".into(), vec!["new".into()]),
        ("returned".into(), vec!["local".into()]),
        ("held".into(), vec!["held_local".into()]),
    ]);
    let nodes: HashSet<_> = ["old", "other", "replacement", "existing", "new", "local", "held_local"]
        .into_iter().map(String::from).collect();
    let mut content: HashMap<_, _> = ["changed", "removed", "added", "deleted_node", "created_node"]
        .into_iter().map(|id| (String::from(id), [true, true])).collect();
    content.insert("returned".into(), [true, false]);
    content.insert("held".into(), [false, true]);
    let [before, after] = delta_pair_maps(&region, &live, &nodes, &content);
    assert_eq!(before, HashMap::from([
        ("changed", "old"), ("removed", "other"), ("deleted_node", "gone"), ("returned", "local"),
    ]));
    assert_eq!(after, HashMap::from([
        ("changed", "replacement"), ("added", "existing"), ("created_node", "new"), ("held", "held_local"),
    ]));
}
