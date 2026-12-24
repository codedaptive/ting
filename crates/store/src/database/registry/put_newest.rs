use std::collections::BTreeMap;

use persistence_kit::RowStore;
use persistence_kit::TypedValue::{Int, Text};

use super::BranchNewest;
use crate::StoreError;

pub(super) fn put_newest(rows: &dyn RowStore, newest: &BranchNewest) -> Result<(), StoreError> {
    let values = BTreeMap::from([
        ("repository".into(), Text(newest.repository.clone())),
        ("branch".into(), Text(newest.branch.clone())),
        ("has_parent".into(), Int(i64::from(newest.parent.is_some()))),
        ("parent".into(), Text(newest.parent.clone().unwrap_or_default())),
        ("scope_digest".into(), Text(newest.scope_digest.clone())),
        ("identity".into(), Text(newest.identity.clone())),
    ]);
    let key = ["repository", "branch", "has_parent", "parent", "scope_digest"].map(String::from);
    rows.upsert("registry_branch_newest", values, &key).map_err(StoreError::Kit)?;
    Ok(())
}
