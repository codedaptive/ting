use super::LineageRun;

pub fn fresh_job_lines(run: &LineageRun) -> Vec<(&str, &str, &str)> {
    run.facts
        .iter()
        .filter(|(key, _)| key == "fresh_job")
        .filter_map(|(_, line)| {
            let (kind, root) = line.split_once(" job start ")?.1.split_once(' ')?;
            Some((kind, root.trim_end_matches('/'), line.as_str()))
        })
        .collect()
}
