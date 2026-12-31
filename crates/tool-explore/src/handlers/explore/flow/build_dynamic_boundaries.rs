use super::super::rendering::read_explore_file;
use super::shortlist_boundary_candidates;
use ::shared::Node;
use crate::explore::dynamic::scan_dynamic_dispatch;
use crate::explore::source::render_source_range;
use ::tool_support::handlers::focus::in_focus;
use ::tool_support::folder::SparseTop;
use ::tool_support::project::IndexedProject;
use ::search::search::js_length;
use std::collections::HashSet;
pub(crate) fn build_dynamic_boundaries(
    project: &IndexedProject,
    top: &SparseTop,
    scan_list: &[Node],
    named: &[Node],
    prefixes: Option<&[String]>,
    node_listed: bool,
) -> Result<String, String> {
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    let mut notes = Vec::new();
    let mut seen_nodes = HashSet::new();
    let mut seen_sites = HashSet::new();
    let mut sites = 0;
    let mut scanned = 0;
    let mut chars = 0;
    for node in scan_list {
        if sites >= 4 || scanned >= 8 || chars > 200000 {
            break;
        }
        if !seen_nodes.insert(node.id.clone())
            || node.start_line == 0
            || node.end_line == 0
            || !in_focus(&node.file_path, prefixes)
        {
            continue;
        }
        let Some(snapshot) = read_explore_file(project, top, &node.file_path)? else {
            continue;
        };
        let Some(body) = render_source_range(
            &snapshot.text,
            crate::explore::session::ExploreLineRange {
                start: node.start_line,
                end: node.end_line,
            },
            false,
        ) else {
            continue;
        };
        scanned += 1;
        chars += js_length(&body.text);
        for site in scan_dynamic_dispatch(&body.text, &node.language.to_string(), node.start_line)
            .map_err(|e| e.to_string())?
        {
            if sites >= 4 || notes.len() >= 4 {
                break;
            }
            if !seen_sites.insert((node.file_path.clone(), site.line, site.form.clone())) {
                continue;
            }
            sites += 1;
            let more = site.more_sites.map_or(String::new(), |n| {
                format!(
                    " (+{n} more such site{} in this body)",
                    if n > 1 { "s" } else { "" }
                )
            });
            notes.push(format!(
                "- `{}` ({}:{}) — {}: `{}`{more}",
                node.name, node.file_path, site.line, site.label, site.snippet
            ));
            if let Some(key) = site.key {
                let shortlist = shortlist_boundary_candidates(
                    project,
                    &key,
                    site.key_is_type == Some(true),
                    named,
                    &node.id,
                )?;
                if shortlist.candidates.is_empty() {
                    if let Some(note) = shortlist.note {
                        notes.push(format!("  {note}"));
                    }
                } else {
                    let candidates = shortlist
                        .candidates
                        .into_iter()
                        .filter(|c| in_focus(&c.node.file_path, prefixes))
                        .map(|c| {
                            format!(
                                "`{}` ({}:{}){}",
                                c.display,
                                c.node.file_path,
                                c.node.start_line,
                                if c.named { " ← you named this" } else { "" }
                            )
                        })
                        .collect::<Vec<_>>();
                    if !candidates.is_empty() {
                        notes.push(format!(
                            "  candidates for key `{key}`: {}",
                            candidates.join(", ")
                        ));
                    }
                }
            }
        }
    }
    if notes.is_empty() {
        return Ok(String::new());
    }
    Ok(format!("**Dynamic boundaries (the static path ends at runtime dispatch)**\n\n{}\n\n> These sites choose their call target at runtime (registry / bus / reflection) — the site shown IS where the flow continues. To follow it, run explore{} on a candidate; source for the sites above is included below.\n",notes.join("\n"),if node_listed {" or node"} else {""}))
}
