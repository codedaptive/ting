// codechi:test zut
use crate::LayerId;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[test]
fn layer_id_preserves_path_and_value_identity() {
    let id = LayerId::new(PathBuf::from("indexes/base.db"));
    assert_eq!(id.path(), Path::new("indexes/base.db"));
    assert_eq!(id, id.clone());
    assert_ne!(id, LayerId::new("indexes/other.db"));
    let mut ids = HashSet::new();
    ids.insert(id.clone());
    ids.insert(LayerId::new("indexes/base.db"));
    assert_eq!(ids.len(), 1);
    assert!(format!("{id:?}").contains("base.db"));
}
