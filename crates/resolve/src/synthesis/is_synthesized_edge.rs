use ::shared::Edge;

pub(crate) fn is_synthesized_edge(edge: &Edge) -> bool {
    edge.metadata
        .as_ref()
        .and_then(|metadata| metadata.get("synthesizedBy"))
        .is_some_and(|by| !by.is_null())
}
