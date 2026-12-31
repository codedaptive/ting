// codechi:test zut
use std::path::Path;

use super::own_layer_key::own_layer_key;
use ::store::registry::OwnLayerKey;

#[test]
fn own_layer_key_is_the_folder_and_the_name_of_its_index_folder() {
    for (root, data_folder, folder, index_folder) in [
        ("/work/zone", None, "/work/zone", ".ccting"),
        ("/work/zone", Some("cg-alt"), "/work/zone", "cg-alt"),
        ("/work/request", Some("cg-alt"), "/work/request", "cg-alt"),
    ] {
        assert_eq!(
            own_layer_key(Path::new(root), data_folder),
            OwnLayerKey { folder: folder.into(), index_folder: index_folder.into() },
            "{root} {data_folder:?}"
        );
    }
}
