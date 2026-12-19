use super::{jvm_key::jvm_key, statement_key::statement_key};
use ::shared::{Language, NodeKind};
use crate::synthesis::{LayerHeld, LayerReach, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;

pub(crate) fn mybatis_reach(
    graph: &dyn SynthesisGraph,
    _ctx: &dyn ResolutionContext,
    held: &LayerHeld,
) -> LayerReach {
    let mut reach = LayerReach::default();
    for method in &held.nodes {
        let Some(key) = jvm_key(method) else { continue };
        reach.nodes.extend(graph.nodes_by_name(&method.name).into_iter().filter(|xml| {
            xml.language == Language::Xml && xml.kind == NodeKind::Method
                && statement_key(&xml.qualified_name) == Some(key)
        }));
    }
    reach
}
