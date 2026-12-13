use tool_explore_budget::FileSection;

pub(crate) fn assemble_explore_text(prefix: &[String], sections: &[FileSection]) -> String {
    let mut lines = prefix.to_vec();
    if sections.iter().any(|s| !s.covered.is_empty()) {
        if let Some(header) = lines.iter_mut().find(|line| line.starts_with("> The code below")) {
            header.push_str(" (Files marked **\"Already sent earlier in this conversation\"** are not repeated: their source came back on an earlier explore call in THIS conversation and the file has not changed since, so that copy is exact and current — scroll back for it rather than re-fetching or Reading.)");
        }
    }
    if sections.iter().any(|s| s.mode == "stale-omitted") {
        if let Some(header) = lines.iter_mut().find(|line| line.starts_with("> The code below")) {
            header.push_str(" (Exception: files flagged \"⚠ changed on disk\" below drifted from the index after their last sync — their source is omitted rather than risk a mis-sliced block; Read those specific files.)");
        }
    }
    for section in sections {
        lines.extend([section.header.clone(), String::new()]);
        if !section.pointer.is_empty() {
            lines.extend([section.pointer.clone(), String::new()]);
        }
        if !section.body.is_empty() {
            lines.extend([format!("```{}", section.language), section.body.clone(), "```".into(), String::new()]);
        }
    }
    lines.join("\n")
}
