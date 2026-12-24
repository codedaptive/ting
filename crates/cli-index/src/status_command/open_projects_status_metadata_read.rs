use super::status_metadata_read::StatusMetadataRead;
use std::path::Path;

impl StatusMetadataRead for ::server_core::projects::OpenProjects {
    fn read_build_facts(&self, root: &Path, folder: Option<&str>) -> Option<::index::IndexBuildFacts> {
        self.read_index_in(root, folder, |reader| ::index::read_index_build_facts(reader).ok())?.ok().flatten()
    }
}
