use std::path::PathBuf;

use super::{OwnLayerKey, RegistryStore};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoveryFinding {
    Preparing { store: RegistryStore },
    PublishingFinished { store: RegistryStore },
    PublishingUnfinished { store: RegistryStore },
    PublishingDuplicate { store: RegistryStore },
    Retiring { store: RegistryStore },
    UnnamedFile { path: PathBuf },
    Unadopted { path: PathBuf, rebuilt_at: i64 },
    MissingFile { store: RegistryStore, pinned_by: Vec<OwnLayerKey> },
}
