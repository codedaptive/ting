use super::{fresh_job_lines, LineageRun};

pub fn fresh_worktree_line(run: &LineageRun) -> String {
    let state = run.fact("fresh_worktree");
    if state.is_empty() {
        return String::new();
    }
    if state.starts_with("not run") {
        return format!("\nFresh worktree: {state}.\n");
    }
    let root = run.fact("fresh_root");
    let first_call = match (run.fact("fresh_first_call_exit"), run.fact("fresh_first_call_note")) {
        ("", _) => "first call not recorded".to_owned(),
        (exit, note) => format!("first call exit {exit} ({note})"),
    };
    let ready = match (run.fact("fresh_ready_exit"), run.fact("seconds_fresh_ready")) {
        ("" | "0", "") => "not ready".to_owned(),
        ("" | "0", seconds) => format!("ready in {seconds} s"),
        (exit, _) => format!("query exit {exit}, answer in fresh-worktree/probe.txt"),
    };
    format!(
        "\nFresh worktree: {} cut from {} at {}; {first_call}; {ready}; {}.\n",
        root.rsplit('/').next().unwrap_or_default(),
        run.fact("fresh_parent"),
        run.fact("fresh_commit"),
        first_job(run, root).map_or("no job".to_owned(), |kind| format!("first job {kind}")),
    )
}

fn first_job<'a>(run: &'a LineageRun, fresh_root: &str) -> Option<&'a str> {
    fresh_job_lines(run)
        .into_iter()
        .find(|(_, root, _)| *root == fresh_root)
        .map(|(kind, _, _)| kind)
}
