use std::collections::BTreeMap;

use persistence_kit::RowStore;
use persistence_kit::TypedValue::Text;

use super::id_eq::id_eq;
use super::put_newest::put_newest;
use super::{BranchNewest, BranchTip, PublishOutcome, StoreState};
use crate::database::query::query_mapped::query_mapped;
use crate::row::read::{optional_text, text};
use crate::StoreError;

pub(super) fn publish_graph(
    rows: &dyn RowStore, id: i64, tips: &[BranchTip],
) -> Result<PublishOutcome, StoreError> {
    let table = "registry_graphs";
    let predicate = id_eq(table, "graph_id", id);
    let graph = query_mapped(rows, table, Some(&predicate), &[], None, |row| {
        Ok((StoreState::parse(&text(row, "state")?)?, optional_text(row, "identity")?,
            text(row, "repository")?, text(row, "commit_id")?, optional_text(row, "parent")?,
            text(row, "scope_digest")?))
    })?.pop();
    let Some((StoreState::Publishing, Some(identity), repository, commit, parent, scope)) = graph else {
        return Err(StoreError::NotInRegistry { what: format!("publishing graph {id}") });
    };
    let state = BTreeMap::from([("state".into(), Text(StoreState::Published.as_str().into()))]);
    rows.update(table, state, &predicate).map_err(StoreError::Kit)?;
    let branches = "registry_graph_branches";
    let names = query_mapped(rows, branches, Some(&id_eq(branches, "graph_id", id)), &[], None,
        |row| text(row, "branch"))?;
    let mut outcome = PublishOutcome::KeptWithoutPointer;
    for branch in names {
        if !tips.iter().any(|tip| tip.branch == branch && tip.commit == commit) {
            continue;
        }
        put_newest(rows, &BranchNewest {
            repository: repository.clone(),
            branch,
            parent: parent.clone(),
            scope_digest: scope.clone(),
            identity: identity.clone(),
        })?;
        outcome = PublishOutcome::Published;
    }
    Ok(outcome)
}
