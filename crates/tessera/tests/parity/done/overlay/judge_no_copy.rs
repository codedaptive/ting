use crate::done::Assertion;

use super::{LayerEntry, StateFile};

pub fn judge_no_copy(
    layers: &[LayerEntry],
    base_commit: &str,
    base: &[StateFile],
    own: &[StateFile],
    state: &[StateFile],
) -> Assertion {
    let graph_name =
        layers.get(1).and_then(|entry| entry.graph.as_ref()).map(|identity| format!("graphs/{identity}.db"));
    let graph_file = state.iter().find(|file| graph_name.as_deref() == Some(file.name.as_str()));
    let duplicates = names(state.iter().filter(|file| {
        graph_file.is_some_and(|found| found.name != file.name && found.sha256 == file.sha256)
    }));
    let copies =
        names(own.iter().filter(|file| base.iter().chain(graph_file).any(|other| other.sha256 == file.sha256)));
    Assertion {
        id: "6a1".into(),
        pass: stacked(layers, base_commit) && copies.is_empty() && graph_file.is_some() && duplicates.is_empty(),
        evidence: format!(
            "layers [{}]; base commit {base_commit}; copies in own [{}]; graph file {}; graph duplicates [{}]",
            layers.iter().map(layer).collect::<Vec<_>>().join(", "),
            copies.join(", "),
            graph_file.map_or("none", |file| file.name.as_str()),
            duplicates.join(", ")
        ),
        owner: "sync".into(),
        site: "docs/SPEC-ting-server.md:131".into(),
    }
}

fn stacked(layers: &[LayerEntry], base_commit: &str) -> bool {
    match layers {
        [own, graph] => {
            own.generation.is_some()
                && own.graph.is_none()
                && graph.graph.is_some()
                && graph.folder == "main"
                && graph.revision.as_deref() == Some(base_commit)
        }
        _ => false,
    }
}

fn layer(entry: &LayerEntry) -> String {
    let tags: Vec<String> = entry
        .generation
        .map(|generation| format!("gen {generation}"))
        .into_iter()
        .chain(entry.graph.as_ref().map(|graph| format!("graph {graph}")))
        .collect();
    format!("{}@{}[{}]", entry.folder, entry.revision.as_deref().unwrap_or("no revision"), tags.join("|"))
}

fn names<'a>(files: impl Iterator<Item = &'a StateFile>) -> Vec<&'a str> {
    files.map(|file| file.name.as_str()).collect()
}
