use super::own_layer_key_in;
use ::store::registry::OwnLayerKey;
use std::path::Path;

#[test]
fn own_layer_key_in_resolves_the_requested_folder() {
    for (folder, expected) in [(None, ".ccting"), (Some(".data"), ".data"), (Some(""), ".ccting")] {
        assert_eq!(
            own_layer_key_in(Path::new("repo"), folder),
            OwnLayerKey { folder: "repo".into(), index_folder: expected.into() },
            "{folder:?}"
        );
    }
}
