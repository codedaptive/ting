use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

use super::{
    python_annotation_evidence, python_class_named, python_is_self_annotation, PythonDefKind,
    PythonEvidence, PythonTypeAnswer,
};

pub(crate) fn python_annotated_return(
    annotation: &str,
    receiver: Option<Node>,
    file: &str,
    ctx: &dyn ResolutionContext,
) -> PythonTypeAnswer {
    let class = match python_annotation_evidence(annotation) {
        Some(PythonEvidence::Runtime) => return PythonTypeAnswer::Runtime,
        Some(PythonEvidence::Type { .. }) if python_is_self_annotation(annotation) => receiver,
        Some(PythonEvidence::Type { name, .. }) => python_class_named(&name, file, ctx, PythonDefKind::Class),
        _ => None,
    };
    class.map_or(PythonTypeAnswer::Unknown, PythonTypeAnswer::Class)
}
