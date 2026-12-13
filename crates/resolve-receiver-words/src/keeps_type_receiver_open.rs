//! `keeps_type_receiver_open`: does a project node of a type-looking receiver's name keep the call open?

use shared_model::Language;
use shared_model::NodeKind;

/// Whether a same-family node named like an outside-looking type receiver (`Uuid.new_v4`) counts as the project's own
/// declaration of that name (fork `matchMethodCall`, name-matcher.ts:25214-25220). For C#, Java and Rust (the fork's
/// `typesOnly`) only a type counts: a class, struct, union or interface (fork `isMethodOwnerKind`, :15367-15370), or
/// an enum, namespace, module, trait or type alias; an enum member or function of that name does not. For every other
/// language any node counts.
///
/// `is_method_owner_kind` is not called here on purpose: its one extra clause, a Scala module, is subsumed. Scala is
/// not `typesOnly`, so any Scala node counts, and `Module` is in the set besides.
pub fn keeps_type_receiver_open(kind: NodeKind, language: Language) -> bool {
    let types_only = matches!(language, Language::Csharp | Language::Java | Language::Rust);
    !types_only
        || matches!(
            kind,
            NodeKind::Class
                | NodeKind::Struct
                | NodeKind::Union
                | NodeKind::Interface
                | NodeKind::Enum
                | NodeKind::Namespace
                | NodeKind::Module
                | NodeKind::Trait
                | NodeKind::TypeAlias
        )
}
