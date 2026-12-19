use std::path::Path;

pub(super) trait StatusMetadataRead: Send + Sync {
    fn read_build_facts(&self, root: &Path, folder: Option<&str>) -> Option<::index::IndexBuildFacts>;
}
