//! Build delivery proof from exact disk spans in surviving fences; pointers and byte-altered signatures prove nothing.
use search::search::js_length;
use server_core::projects::ProjectHandle;
use tool_explore_budget::FileSection;
use tool_explore_dedup::merge_ranges;
use tool_explore_session::{ExploreEmission, ExploreFileEmission};
use tool_explore_snapshot::read_explore_file;
use tool_explore_source::SourceView;
use tool_support_project::IndexedProject;
pub(crate) fn collect_explore_emission(
    project: &IndexedProject,
    query: &str,
    sections: &[FileSection],
    text: &str,
    numbered: bool,
) -> Result<ExploreEmission, String> {
    let mut files = Vec::new();
    let mut source_bytes = 0;
    for section in sections.iter().filter(|s| !s.body.is_empty() && !s.ranges.is_empty()) {
        let fence = format!("```{}\n{}\n```", section.language, section.body);
        if !text.contains(&section.header) || !text.contains(&fence) {
            continue;
        }
        let snapshot = read_explore_file(project, &section.path)?;
        // A concurrent disk change cannot prove the snapshot this answer sent. Re-serve it next time.
        if snapshot.fingerprint != section.fingerprint {
            continue;
        }
        let view = SourceView::new(&snapshot.text, numbered);
        let mut ranges = Vec::new();
        let mut bytes = 0;
        for range in merge_ranges(&section.ranges) {
            let Some(part) = view.render(range) else {
                continue;
            };
            if !section.body.contains(&part.text) {
                continue;
            }
            bytes += u64::try_from(js_length(&part.text)).map_err(|e| e.to_string())?;
            ranges.push(part.range);
        }
        if ranges.is_empty() {
            continue;
        }
        source_bytes += bytes;
        files.push(ExploreFileEmission {
            path: section.path.clone(),
            ranges,
            bytes,
            fingerprint: Some(section.fingerprint.clone()),
            ranges_truncated: false,
        });
    }
    Ok(ExploreEmission {
        project_root: project.root().to_string_lossy().into_owned(),
        query: query.into(),
        files,
        source_bytes,
        response_bytes: u64::try_from(js_length(text)).map_err(|e| e.to_string())?,
    })
}
