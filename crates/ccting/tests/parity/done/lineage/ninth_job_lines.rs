pub fn ninth_job_lines(log: &str, root: &str) -> Vec<String> {
    let tail = last_two(root);
    log.lines()
        .filter(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            matches!(fields.as_slice(), [_, "job", "start" | "end", _, path, ..] if last_two(path) == tail)
        })
        .map(str::to_owned)
        .collect()
}

fn last_two(path: &str) -> Vec<&str> {
    path.trim_end_matches('/').rsplit('/').take(2).collect()
}
