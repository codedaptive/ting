use super::{gather::ExploreGather, rank::RankedExplore, rendering::FileSection};
use ::shared::NodeKind;
use ::tool_support::folder::outside_folder_text;
use std::collections::HashSet;
pub(crate) fn explore_summary(
    g: &ExploreGather,
    ranked: &RankedExplore,
    sections: &[FileSection],
    focus_note: &str,
    held: &dyn Fn(&str) -> bool,
) -> String {
    let shown = sections
        .iter()
        .filter(|s| !s.body.is_empty())
        .map(|s| s.path.as_str())
        .collect::<HashSet<_>>();
    let (symbols, files) = if shown.is_empty() {
        (
            g.subgraph
                .nodes()
                .iter()
                .filter(|n| held(&n.file_path))
                .count(),
            ranked.grouped,
        )
    } else {
        (
            ranked
                .files
                .iter()
                .filter(|f| shown.contains(f.path.as_str()))
                .map(|f| {
                    f.nodes
                        .iter()
                        .filter(|n| {
                            n.kind != NodeKind::Export
                                && (n.kind != NodeKind::Import || g.subgraph.roots.contains(&n.id))
                        })
                        .map(|n| &n.id)
                        .collect::<HashSet<_>>()
                        .len()
                })
                .sum(),
            shown.len(),
        )
    };
    let mut text = format!(
        "Found {symbols} symbol{} across {files} file{}.",
        if symbols == 1 { "" } else { "s" },
        if files == 1 { "" } else { "s" }
    );
    let pins = g
        .pinned
        .iter()
        .filter(|p| shown.contains(p.as_str()))
        .count();
    if pins > 0 {
        text.push_str(&format!(
            " {pins} file{} pinned from the query.",
            if pins == 1 { "" } else { "s" }
        ));
    }
    if !g.unresolved_paths.is_empty() {
        text.push_str(&format!(
            " No indexed file uniquely matches {}.",
            g.unresolved_paths
                .iter()
                .map(|p| format!("`{p}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    for path in &g.outside_paths {
        text.push_str(&format!(" {}", outside_folder_text(path)));
    }
    text.push_str(&g.set_aside_note);
    text.push_str(focus_note);
    text
}
