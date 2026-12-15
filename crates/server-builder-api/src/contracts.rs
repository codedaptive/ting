use crate::{ProjectBuilder, NO_INDEX};
use std::path::Path;
use std::time::Duration;

/// Check that an idle builder stops permanently without starting a child or sending progress.
pub fn project_builder<E, P>(builder: &dyn ProjectBuilder<E, P>) {
    let root = Path::new("/project");
    builder.release(root);
    assert!(builder.freshness(root).is_none());
    builder.stop();
    builder.stop();
    assert_eq!(builder.ensure(root, root), NO_INDEX);
    assert!(builder.sync(root).is_none());
    assert!(builder.sync_paths(root, &["a".into()]).is_none());
    assert!(builder.seed(root).is_none());
    for folder in [None, Some(".custom")] {
        assert_eq!(builder.ensure_in(root, root, folder), NO_INDEX);
        assert!(builder.freshness_in(root, folder).is_none());
        assert!(builder.sync_in(root, folder).is_none());
        assert!(builder.sync_paths_in(root, &[], folder).is_none());
        assert!(builder.seed_in(root, folder).is_none());
        assert!(builder.init(root, folder).is_none());
        assert!(builder.index(root, folder, false).is_none());
        assert!(builder.init_with_progress(root, folder, &mut |_| panic!()).is_none());
        assert!(builder.index_with_progress(root, folder, true, &mut |_| panic!()).is_none());
        assert!(builder.remove_index(root, folder).is_none());
        builder.release_in(root, folder);
    }
    assert!(builder.run_maintenance().is_none());
    assert!(builder.catch_up_layer(root, Duration::ZERO).is_none());
    assert!(builder.register(root, "/base", index_data::ProjectKind::Overlay).is_none());
}
