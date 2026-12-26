use super::LineageRun;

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
    let ready = match run.fact("seconds_fresh_ready") {
        "" => "not ready".to_owned(),
        seconds => format!("ready in {seconds} s"),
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
    run.facts
        .iter()
        .filter(|(key, _)| key == "fresh_job")
        .filter_map(|(_, line)| line.split_once(" job start ")?.1.split_once(' '))
        .find(|(_, root)| root.trim_end_matches('/') == fresh_root)
        .map(|(kind, _)| kind)
}
