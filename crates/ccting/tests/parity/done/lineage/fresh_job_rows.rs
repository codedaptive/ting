use super::super::RuleOutcome::{self, Fail, Pass};
use super::{fresh_job_lines, LineageRun};

const FULL_BUILDS: [&str; 3] = ["cold-build", "build-root-graph", "prepare-graph"];

pub fn fresh_job_rows(run: &LineageRun) -> [Result<RuleOutcome, String>; 2] {
    [open_job(run), no_full_build(run)]
}

fn fresh_jobs(run: &LineageRun) -> Result<Vec<(&str, &str, &str)>, String> {
    let jobs = fresh_job_lines(run);
    if jobs.is_empty() {
        return Err("missing fresh_job".into());
    }
    Ok(jobs)
}

fn open_job(run: &LineageRun) -> Result<RuleOutcome, String> {
    let (jobs, fresh_root) = (fresh_jobs(run)?, run.known("fresh_root")?);
    Ok(
        match jobs.into_iter().find(|(_, root, _)| *root == fresh_root) {
            Some(("open", _, _)) => Pass,
            Some((_, _, line)) => Fail(format!("the folder's first job is not open: {line}")),
            None => Fail(format!("no job start line for {fresh_root}")),
        },
    )
}

fn no_full_build(run: &LineageRun) -> Result<RuleOutcome, String> {
    let (jobs, common_dir) = (fresh_jobs(run)?, run.known("fresh_common_dir")?);
    let parent_graph = jobs
        .iter()
        .position(|(kind, root, _)| *kind == "prepare-graph" && *root == common_dir);
    let full: Vec<&str> = jobs
        .into_iter()
        .enumerate()
        .filter(|(at, (kind, _, _))| FULL_BUILDS.contains(kind) && Some(*at) != parent_graph)
        .map(|(_, (_, _, line))| line)
        .collect();
    Ok(if full.is_empty() {
        Pass
    } else {
        Fail(format!("full build jobs: {}", full.join(", ")))
    })
}
