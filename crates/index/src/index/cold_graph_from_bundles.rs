use super::cold_graph::ColdGraph;
use super::FileBundle;
use ::shared::Language;

pub(crate) fn cold_graph_from_bundles(bundles: Vec<FileBundle>) -> ColdGraph {
    let mut graph = ColdGraph {
        nodes: Vec::new(),
        edges: Vec::new(),
        references: Vec::new(),
        files: Vec::with_capacity(bundles.len()),
        bundles: bundles.len(),
    };
    let mut row_id = 0;
    for mut bundle in bundles {
        graph.nodes.append(&mut bundle.nodes);
        graph.edges.append(&mut bundle.edges);
        for mut reference in bundle.references {
            row_id += 1;
            reference.row_id = Some(row_id);
            reference.file_path.get_or_insert_with(String::new);
            reference.language.get_or_insert(Language::Unknown);
            graph.references.push(reference);
        }
        graph.files.extend(bundle.record);
    }
    graph
}
