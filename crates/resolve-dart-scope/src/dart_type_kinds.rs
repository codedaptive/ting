//! `DART_TYPE_KINDS`: the node kinds a Dart type declaration is extracted as.

use shared_model::NodeKind;

/// Fork `DART_TYPE_KINDS` (`name-matcher.ts:5066`): class, interface, enum, struct, trait. The fork's `mixin` and
/// `extension` are no node kinds here: the extractor gives a mixin or an extension the kind `class`.
pub const DART_TYPE_KINDS: [NodeKind; 5] =
    [NodeKind::Class, NodeKind::Interface, NodeKind::Enum, NodeKind::Struct, NodeKind::Trait];
