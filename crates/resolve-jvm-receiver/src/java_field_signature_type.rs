//! `java_field_signature_type`: the type a Java field node's signature declares it with.

use crate::jvm_type_name::jvm_type_name;
use shared_model::Node;

/// The type a Java field or constant's signature (`<Type> <name>`) writes before the field's name, spelled by
/// `jvm_type_name` (fork `fieldSignatureType`, `name-matcher.ts:21406-21419`, its Java branch): `CodeBlock.Builder
/// code` is `CodeBlock::Builder`. `None` for a primitive or a field with no signature.
pub(crate) fn java_field_signature_type(field: &Node) -> Option<String> {
    let signature = field.signature.as_deref()?;
    let written = signature[..signature.rfind(&field.name)?].trim();
    if written.is_empty() {
        return None;
    }
    jvm_type_name(written)
}
