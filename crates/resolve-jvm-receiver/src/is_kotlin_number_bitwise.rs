//! `is_kotlin_number_bitwise`: is a method a Kotlin bitwise infix on a number type?

use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;

/// Kotlin's bitwise infix and member names (fork `KOTLIN_BITWISE_INFIX`, name-matcher.ts:6972).
const KOTLIN_BITWISE_INFIX: [&str; 7] = ["and", "or", "xor", "shl", "shr", "ushr", "inv"];
/// Kotlin's number types and `Char` (fork `KOTLIN_NUMBER_TYPES`, :6973).
const KOTLIN_NUMBER_TYPES: [&str; 9] = ["Byte", "Short", "Int", "Long", "UByte", "UShort", "UInt", "ULong", "Char"];

/// Whether, for a Kotlin reference, `n` is a bitwise infix declared on a number type (fork `isKotlinNumberBitwise`,
/// :6981-6985): its name is one of `KOTLIN_BITWISE_INFIX` and the last `::` or `.` segment of its qualified name's
/// owner part is one of `KOTLIN_NUMBER_TYPES` (okio's `infix fun Byte.and(mask: Int)`, indexed `Byte::and`). Without
/// the operand's type such a project extension cannot be told from the standard library's own `Int.and` or `Long.shr`.
pub(crate) fn is_kotlin_number_bitwise(n: &Node, r: &UnresolvedRef) -> bool {
    if r.language != Language::Kotlin || !KOTLIN_BITWISE_INFIX.contains(&n.name.as_str()) {
        return false;
    }
    let Some(cut) = n.qualified_name.rfind("::").filter(|cut| *cut > 0) else {
        return false;
    };
    let owner = &n.qualified_name[..cut];
    let last = owner.rsplit("::").next().and_then(|s| s.rsplit('.').next()).unwrap_or(owner);
    KOTLIN_NUMBER_TYPES.contains(&last)
}
