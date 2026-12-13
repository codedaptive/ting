use server_host_builder::builder::{BuilderOnDemand, ProjectBuilder, ProjectEnsureOutcome};
use std::path::Path;

#[test]
fn a_stopped_builder_never_restarts_for_another_request() {
    let builder = BuilderOnDemand::new(Path::new("/nonexistent/ccting"), Path::new("/state"));
    let root = Path::new("/project");
    builder.release(root);
    assert!(builder.freshness(root).is_none());
    builder.stop();
    for folder in [None, Some(".custom")] {
        assert_eq!(builder.ensure_in(root, root, folder), ProjectEnsureOutcome::default());
        assert!(builder.sync_in(root, folder).is_none());
        assert!(builder.sync_paths_in(root, &[], folder).is_none());
        assert!(builder.seed_in(root, folder).is_none());
        assert!(builder.init(root, folder).is_none());
        assert!(builder.index(root, folder, false).is_none());
        assert!(builder.remove_index(root, folder).is_none());
    }
    assert!(builder.run_maintenance().is_none());
}
