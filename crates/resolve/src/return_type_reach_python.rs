use crate::python::attr_call::{
    python_annotated_return, python_annotation_evidence, python_class_method_names,
    python_is_self_annotation, python_return_annotation, PythonEvidence, PythonTypeAnswer,
};
use crate::python_annotation_rebound::python_annotation_rebound;
use crate::ReturnTypeReach;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Language, Node};
use std::collections::BTreeSet;

pub(crate) fn return_type_reach_python(
    ctx: &dyn ResolutionContext,
    path: &str,
    before_text: Option<&str>,
    sides: [Vec<&Node>; 2],
    reach: &mut ReturnTypeReach,
) {
    let annotated = sides.map(|nodes| {
        nodes
            .into_iter()
            .filter_map(|node| Some((node, python_return_annotation(node.signature.as_deref()?)?)))
            .collect::<Vec<_>>()
    });
    let [old, new] = annotated.each_ref().map(|nodes| {
        nodes.iter().map(|&(_, annotation)| annotation).collect::<BTreeSet<_>>()
    });
    if old == new {
        let mut remaining = new;
        for &(node, annotation) in &annotated[1] {
            if remaining.remove(annotation) && binding_uncertain(ctx, node, annotation, path, before_text) {
                reach.unknown.insert(Language::Python);
                break;
            }
        }
        return;
    }
    if old.is_empty() || new.is_empty() {
        reach.unknown.insert(Language::Python);
        return;
    }
    for (nodes, before) in annotated.into_iter().zip([true, false]) {
        for (node, annotation) in nodes {
            match python_annotated_return(annotation, None, &node.file_path, ctx) {
                PythonTypeAnswer::Class(cls) => {
                    reach.target_names.extend(python_class_method_names(&cls, ctx));
                    if before && before_text.is_some() && binding_uncertain(ctx, node, annotation, path, before_text) {
                        reach.unknown.insert(Language::Python);
                    }
                }
                PythonTypeAnswer::Unknown if before || python_is_self_annotation(annotation) => {
                    reach.unknown.insert(Language::Python);
                }
                PythonTypeAnswer::Unknown | PythonTypeAnswer::Runtime => {}
            }
        }
    }
}

fn binding_uncertain(
    ctx: &dyn ResolutionContext,
    node: &Node,
    annotation: &str,
    path: &str,
    before_text: Option<&str>,
) -> bool {
    let Some(before) = before_text else { return true };
    match python_annotated_return(annotation, None, &node.file_path, ctx) {
        PythonTypeAnswer::Unknown => true,
        PythonTypeAnswer::Runtime => false,
        PythonTypeAnswer::Class(_) => {
            let Some(PythonEvidence::Type { name, .. }) = python_annotation_evidence(annotation) else {
                return false;
            };
            let head = name.split_once('.').map_or(name.as_str(), |(head, _)| head);
            python_annotation_rebound(head, path, before, ctx)
        }
    }
}
