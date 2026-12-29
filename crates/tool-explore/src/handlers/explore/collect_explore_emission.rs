use super::rendering::{read_explore_file, FileSection};
use ::server_core::projects::ProjectHandle;
use crate::explore::dedup::merge_ranges;
use crate::explore::session::ExploreEmission;
use crate::explore::session::ExploreFileEmission;
use crate::explore::source::SourceView;
use ::tool_support::folder::SparseTop;
use ::tool_support::project::IndexedProject;
use ::search::search::js_length;
pub(crate) fn collect_explore_emission(
    project: &IndexedProject,
    top: &SparseTop,
    query: &str,
    sections: &[FileSection],
    text: &str,
    numbered: bool,
) -> Result<ExploreEmission, String> {
    let mut files = Vec::new();
    let mut source_bytes = 0;
    for section in sections
        .iter()
        .filter(|s| !s.body.is_empty() && !s.ranges.is_empty())
    {
        let fence = format!("```{}\n{}\n```", section.language, section.body);
        if !text.contains(&section.header) || !text.contains(&fence) {
            continue;
        }
        let Some(snapshot) = read_explore_file(project, top, &section.path)? else {
            continue;
        };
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
