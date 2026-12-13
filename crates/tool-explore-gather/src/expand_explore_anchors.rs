use crate::ExploreGather;
use graph::graph::reader::GraphReader;
use shared::NodeKind;
use tool_explore_session::ExploreLineRange;
use tool_support_project::IndexedProject;

pub(crate) fn expand_explore_anchors(project: &IndexedProject, g: &mut ExploreGather) {
    for anchor in &g.anchors {
        let mut enclosing = project
            .graph()
            .nodes_by_file(&anchor.file)
            .into_iter()
            .filter(|n| {
                matches!(n.kind, NodeKind::Function | NodeKind::Method | NodeKind::Component)
                    && n.start_line <= anchor.start
                    && n.end_line >= anchor.start
            })
            .collect::<Vec<_>>();
        enclosing.sort_by_key(|n| n.end_line - n.start_line);
        if anchor.start == anchor.end {
            if let Some(n) = enclosing.first() {
                g.exact_ids.insert(n.id.clone());
                g.subgraph.insert(n.clone());
                continue;
            }
        }
        let span = if anchor.start == anchor.end {
            ExploreLineRange { start: anchor.start.saturating_sub(15).max(1), end: anchor.end.saturating_add(15) }
        } else {
            ExploreLineRange { start: anchor.start, end: anchor.end }
        };
        g.anchor_spans.entry(anchor.file.clone()).or_default().push(span);
    }
}
