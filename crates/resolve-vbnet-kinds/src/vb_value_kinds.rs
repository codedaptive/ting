//! `VB_VALUE_KINDS`: the kinds of VB.NET member a name can read as a value.

use shared_model::NodeKind;

/// The kinds of member a name can read as a value: a field, property, constant or variable (fork `VB_VALUE_KINDS`,
/// vbnet-receivers.ts:94). A method, which VB.NET runs when it is named, is added by the users that allow it.
pub const VB_VALUE_KINDS: [NodeKind; 4] =
    [NodeKind::Field, NodeKind::Property, NodeKind::Constant, NodeKind::Variable];
