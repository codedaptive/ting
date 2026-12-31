use super::super::RuleOutcome::{self, Fail, Pass};

pub fn moved_graph_job(log: &str, root: &str, wait: &str) -> (RuleOutcome, RuleOutcome) {
    if root.is_empty() {
        let missing = Fail("missing parent_moves_root".into());
        return (missing.clone(), missing);
    }
    let (starts, status) = graph_events(log, root);
    let taken = match starts {
        0 => Fail(format!(
            "no prepare-graph job start on {root} after the parent commit"
        )),
        1 => Pass,
        n => Fail(format!(
            "{n} prepare-graph job starts on {root} after the parent commit, want 1"
        )),
    };
    let ended_ok = match status.as_deref() {
        _ if !wait.is_empty() && !wait.starts_with("waited ") => {
            Fail(format!("not within the bound: {wait}"))
        }
        _ if starts == 0 => Fail(format!("no prepare-graph job start on {root} to end")),
        None => Fail(format!("no prepare-graph job end on {root} after its start")),
        Some("ok") => Pass,
        Some(status) => Fail(format!("prepare-graph job end on {root}: {status}")),
    };
    (taken, ended_ok)
}

fn graph_events(log: &str, root: &str) -> (usize, Option<String>) {
    let mut starts = 0;
    let mut status = None;
    for line in log.lines() {
        let mut fields = line.split_whitespace().skip(1);
        let job = (fields.next(), fields.next(), fields.next(), fields.next());
        let (Some("job"), event, Some("prepare-graph"), Some(path)) = job else {
            continue;
        };
        if path != root {
            continue;
        }
        match event {
            Some("start") => starts += 1,
            Some("end") if starts > 0 && status.is_none() => {
                status = Some(fields.collect::<Vec<_>>().join(" "));
            }
            _ => {}
        }
    }
    (starts, status)
}
