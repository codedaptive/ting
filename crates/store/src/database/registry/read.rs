use persistence_kit::{RowStore, Storage};

use super::counter_value::counter_value;

use super::graph_search_files::graph_search_files;
use super::grouped::grouped;
use super::optional_number::optional_number;
use super::ordered::ordered;
use super::read_leases::read_leases;
use super::read_own_layers::read_own_layers;
use super::read_settled::read_settled;
use super::{BranchNewest, GraphRecord, JobRecord, JobTarget, OwnLayerKey, Registry, RegistryState, StoreState};
use crate::row::read::{integer, optional_text, text};
use crate::row::{KitRow, RowError};
use crate::{StoreError, STATE_READ_TRIES};

impl Registry {
    pub fn read(&self) -> Result<RegistryState, StoreError> {
        self.with_storage(|storage, _| read_settled_state(storage.row_store().as_ref()))
    }
}

pub(super) fn read_settled_state(rows: &dyn RowStore) -> Result<RegistryState, StoreError> {
    read_settled(STATE_READ_TRIES, || counter_value(rows, "revision"), || read_state(rows))
}

pub(super) fn read_state(rows: &dyn RowStore) -> Result<RegistryState, StoreError> {
    Ok(RegistryState {
        graphs: graphs(rows)?,
        branches: ordered(rows, "registry_branch_newest",
            &["repository", "branch", "has_parent", "parent", "scope_digest"], branch)?,
        own_layers: read_own_layers(rows)?,
        jobs: jobs(rows)?,
        rebuilt_at: ordered(rows, "registry_rebuilds", &["rebuilt_at"], |row| {
            integer(row, "rebuilt_at")
        })?.pop(),
        leases: read_leases(rows)?,
    })
}

fn graphs(rows: &dyn RowStore) -> Result<Vec<GraphRecord>, StoreError> {
    let mut branches = grouped(ordered(rows, "registry_graph_branches", &["graph_id", "branch"], |row| {
        Ok((integer::<i64, _>(row, "graph_id")?, text(row, "branch")?))
    })?);
    let mut search_files = graph_search_files(rows)?;
    let mut graphs = ordered(rows, "registry_graphs", &["graph_id"], |row| {
        Ok(GraphRecord {
            graph_id: integer(row, "graph_id")?,
            identity: optional_text(row, "identity")?,
            repository: text(row, "repository")?,
            commit: text(row, "commit_id")?,
            parent: optional_text(row, "parent")?,
            scope_digest: text(row, "scope_digest")?,
            file: text(row, "file")?.into(),
            search_index_file: text(row, "search_index_file")?.into(),
            search_generation: 0,
            superseded_search_index_files: Vec::new(),
            state: StoreState::parse(&text(row, "state")?)?,
            branches: Vec::new(),
            last_used_at: optional_number(row, "last_used_at")?,
            unreferenced_since: optional_number(row, "unreferenced_since")?,
        })
    })?;
    for graph in &mut graphs {
        graph.branches = branches.remove(&graph.graph_id).unwrap_or_default();
        for (generation, file, current) in search_files.remove(&graph.graph_id).unwrap_or_default() {
            if current {
                graph.search_index_file = file;
                graph.search_generation = generation;
            } else {
                graph.superseded_search_index_files.push(file);
            }
        }
    }
    Ok(graphs)
}

fn branch(row: &KitRow) -> Result<BranchNewest, RowError> {
    let parent = match integer::<i64, _>(row, "has_parent")? {
        0 => None,
        1 => Some(text(row, "parent")?),
        value => return Err(RowError::OutOfRange { column: "has_parent", value }),
    };
    Ok(BranchNewest {
        repository: text(row, "repository")?,
        branch: text(row, "branch")?,
        parent,
        scope_digest: text(row, "scope_digest")?,
        identity: text(row, "identity")?,
    })
}

fn jobs(rows: &dyn RowStore) -> Result<Vec<JobRecord>, StoreError> {
    let mut needs = grouped(ordered(rows, "registry_job_needs", &["job_id", "identity"], |row| {
        Ok((integer::<i64, _>(row, "job_id")?, text(row, "identity")?))
    })?);
    let mut jobs = ordered(rows, "registry_jobs", &["job_id"], |row| {
        Ok(JobRecord {
            job_id: integer(row, "job_id")?,
            target: target(row)?,
            needs: Vec::new(),
        })
    })?;
    for job in &mut jobs {
        job.needs = needs.remove(&job.job_id).unwrap_or_default();
    }
    Ok(jobs)
}

fn target(row: &KitRow) -> Result<JobTarget, RowError> {
    if let Some(repository) = optional_text(row, "repository")? {
        return Ok(JobTarget::Branch {
            repository,
            branch: text(row, "branch")?,
            commit: text(row, "commit_id")?,
        });
    }
    let value = text(row, "chain")?;
    Ok(JobTarget::Folder {
        key: OwnLayerKey { folder: text(row, "folder")?, index_folder: text(row, "index_folder")? },
        chain: serde_json::from_str(&value).map_err(|_| RowError::UnknownValue { column: "chain", value })?,
    })
}
