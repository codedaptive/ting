//! Lexical containment is not evidence that another symbol uses this declaration.
use ::shared_model::EdgeKind;
pub(crate) fn is_usage_edge(kind: EdgeKind) -> bool {
    matches!(
        kind,
        EdgeKind::Calls
            | EdgeKind::References
            | EdgeKind::Extends
            | EdgeKind::Implements
            | EdgeKind::Overrides
            | EdgeKind::Instantiates
            | EdgeKind::Returns
            | EdgeKind::TypeOf
            | EdgeKind::Decorates
            | EdgeKind::Navigates
    )
}
