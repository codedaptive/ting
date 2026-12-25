use std::path::{Path, PathBuf};

use ::server_core::projects::BuiltCheck;
use store::location::{find_indexed_subproject_roots_in, looks_like_project_root, SubprojectScanOptions};

use super::frontload_probes::FrontloadProbes;

const SCAN: SubprojectScanOptions = SubprojectScanOptions { max_depth: 4, max: 64 };

pub(crate) struct StoreProbes {
    pub home: Option<PathBuf>,
    pub folder: Option<String>,
    pub built: BuiltCheck,
}

impl FrontloadProbes for StoreProbes {
    fn is_initialized(&self, dir: &Path) -> bool {
        (self.built)(dir, self.folder.as_deref())
    }

    fn looks_like_project_root(&self, dir: &Path) -> bool {
        looks_like_project_root(dir)
    }

    fn find_indexed_subproject_roots(&self, root: &Path) -> Vec<PathBuf> {
        find_indexed_subproject_roots_in(root, self.home.as_deref(), SCAN, self.folder.as_deref())
    }
}
