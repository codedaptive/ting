//! Information value of one matched node, including uncorroborated weak declarations.
use ::shared_model::NodeKind;
pub(crate) fn relevance_kind_weight(kind: NodeKind, signature_only: bool, isolated: bool) -> f64 {
    let weak = signature_only
        || matches!(
            kind,
            NodeKind::Constant
                | NodeKind::Variable
                | NodeKind::Parameter
                | NodeKind::Field
                | NodeKind::Property
                | NodeKind::EnumMember
        );
    if weak && isolated {
        return 0.08;
    }
    if signature_only {
        return 0.5;
    }
    match kind {
        NodeKind::Function
        | NodeKind::Method
        | NodeKind::Class
        | NodeKind::Struct
        | NodeKind::Union
        | NodeKind::Interface
        | NodeKind::Trait
        | NodeKind::Protocol
        | NodeKind::Component
        | NodeKind::Route
        | NodeKind::Enum
        | NodeKind::TypeAlias => 1.0,
        NodeKind::Namespace | NodeKind::Module => 0.8,
        NodeKind::Property | NodeKind::Field | NodeKind::File => 0.5,
        NodeKind::EnumMember | NodeKind::Constant => 0.35,
        NodeKind::Variable => 0.3,
        NodeKind::Parameter => 0.15,
        _ => 0.5,
    }
}
