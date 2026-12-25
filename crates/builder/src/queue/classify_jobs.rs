use std::collections::HashMap;
use std::path::Path;

use super::runner_for::runner_for;
use super::Runner;

pub(crate) fn classify_jobs(
    state_dir: &Path,
    jobs: Vec<(String, String, Option<String>, Option<String>)>,
) -> Vec<(String, String, Runner)> {
    let mut repos = HashMap::new();
    jobs.into_iter().map(|(id, root, folder, cached)| {
        let runner = runner_for(state_dir, &root, folder.as_deref(), cached.or_else(|| repos.get(&root).cloned()));
        repos.insert(root.clone(), runner.repo.clone());
        (id, root, runner)
    }).collect()
}
