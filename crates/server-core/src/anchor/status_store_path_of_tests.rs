use super::{status_fixture::state, status_store_path_of};
use std::path::{Path, PathBuf};

#[test]
fn status_store_path_of_selects_the_published_current_own_layer() {
    let mut failures = Vec::new();
    for (case, current, registry, matching_layer, expected) in [
        ("no registry", Some(7), false, true, "repo/.data/ccting.db"),
        ("no own layer", Some(7), true, false, "repo/.data/ccting.db"),
        ("no current generation", None, true, true, "repo/.data/ccting.db"),
        ("missing current generation", Some(9), true, true, "repo/.data/ccting.db"),
        ("publishing generation", Some(8), true, true, "repo/.data/ccting.db"),
        ("published generation", Some(7), true, true, "published/own-7.db"),
    ] {
        let mut snapshot = state();
        snapshot.own_layers[0].current_generation = current;
        snapshot.own_layers[0].generations[0].file = PathBuf::from("publishing/own-8.db");
        snapshot.own_layers[0].generations[1].file = PathBuf::from("published/own-7.db");
        if !matching_layer {
            snapshot.own_layers[0].key.index_folder = ".other".into();
        }
        let actual = status_store_path_of(registry.then_some(&snapshot), Path::new("repo"), Some(".data"));
        if actual != Path::new(expected) {
            failures.push(format!("{case}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
