// codechi:test zut
use std::path::Path;

use super::own_layer_key::own_layer_key;
use ::store::registry::OwnLayerKey;

#[test]
fn own_layer_key_is_the_folder_and_the_name_of_its_index_folder() {
    let mut rows = vec![("/work/zone", Some("cg-alt"), "cg-alt"), ("/work/request", Some(" cg-alt "), "cg-alt")];
    if std::env::var_os("CCTING_DIR").is_none() {
        rows.extend([("/work/zone", None, ".ccting"), ("/work/zone", Some("  "), ".ccting")]);
    }
    for (root, index_folder, name) in rows {
        assert_eq!(
            own_layer_key(Path::new(root), index_folder),
            OwnLayerKey { folder: root.into(), index_folder: name.into() },
            "{root} {index_folder:?}"
        );
    }
}
