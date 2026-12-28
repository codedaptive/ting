use ::tool_support::project::{StatusLineage, StatusLineageGraph};

pub fn lineage_section(lineage: &StatusLineage) -> String {
    let StatusLineage::Read(steps) = lineage else {
        return "**Lineage:** not read (no registry, another format, or busy)".into();
    };
    let mut lines = Vec::with_capacity(steps.len());
    for step in steps {
        let newest = step.newest.as_ref().map_or_else(|| "none".into(), graph_label);
        let mut line = format!("Graph {}: newest {newest}", step.branch);
        if let Some(graph) = &step.in_progress {
            line.push_str("; in progress ");
            line.push_str(&graph_label(graph));
        }
        line.push_str("; pinned ");
        match &step.pinned {
            Some(pin) => line.push_str(&revision(pin.id, &pin.commit)),
            None => line.push_str("none"),
        }
        lines.push(line);
    }
    lines.join("\n")
}

fn graph_label(graph: &StatusLineageGraph) -> String {
    format!("{} {}", revision(graph.id, &graph.commit), graph.state)
}

fn revision(id: i64, commit: &str) -> String {
    format!("{id} at {}", commit.chars().take(7).collect::<String>())
}
