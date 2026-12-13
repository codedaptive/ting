use crate::ExploreFlow;
use std::collections::HashSet;
use tool_support_focus::in_focus;

pub(crate) fn focus_named_flow(flow: &mut ExploreFlow, prefixes: Option<&[String]>) {
    if prefixes.is_some() {
        flow.named.retain(|n| in_focus(&n.file_path, prefixes));
        flow.dynamic_named.retain(|n| in_focus(&n.file_path, prefixes));
        let live = flow.named.iter().chain(&flow.dynamic_named).map(|n| n.id.clone()).collect::<HashSet<_>>();
        for (_, ids) in &mut flow.token_nodes {
            ids.retain(|id| live.contains(id));
        }
        for (_, family) in &mut flow.families {
            family.retain(|n| in_focus(&n.file_path, prefixes));
        }
        flow.unique_ids.retain(|id| live.contains(id));
        flow.precise_ids.retain(|id| live.contains(id));
        if flow.chain.iter().any(|s| !in_focus(&s.node.file_path, prefixes)) {
            flow.chain.clear();
        }
    }
}
