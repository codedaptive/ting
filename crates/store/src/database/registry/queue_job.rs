use std::collections::BTreeMap;

use persistence_kit::TypedValue::{Int, Text};

use super::next_id::next_id;
use super::{JobTarget, Registry};
use crate::row::RowError;
use crate::StoreError;

impl Registry {
    pub fn queue_job(&self, target: &JobTarget, needs: &[String]) -> Result<i64, StoreError> {
        self.transaction(|rows| {
            let id = next_id(rows, "job")?;
            let mut job = BTreeMap::from([("job_id".into(), Int(id))]);
            match target {
                JobTarget::Branch { repository, branch, commit } => {
                    job.insert("repository".into(), Text(repository.clone()));
                    job.insert("branch".into(), Text(branch.clone()));
                    job.insert("commit_id".into(), Text(commit.clone()));
                }
                JobTarget::Folder { key, chain } => {
                    let json = serde_json::to_string(chain).map_err(|err| StoreError::Row(
                        RowError::Unencodable { column: "chain", reason: err.to_string() },
                    ))?;
                    job.insert("folder".into(), Text(key.folder.clone()));
                    job.insert("index_folder".into(), Text(key.index_folder.clone()));
                    job.insert("chain".into(), Text(json));
                }
            }
            rows.insert("registry_jobs", job).map_err(StoreError::Kit)?;
            for need in needs {
                let values = BTreeMap::from([
                    ("job_id".into(), Int(id)),
                    ("identity".into(), Text(need.clone())),
                ]);
                rows.upsert("registry_job_needs", values, &["job_id".into(), "identity".into()])
                    .map_err(StoreError::Kit)?;
            }
            Ok(id)
        })
    }
}
