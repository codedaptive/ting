// codechi:test rit
//! Kotlin bitwise infixes on number types.

use super::is_kotlin_number_bitwise::is_kotlin_number_bitwise;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn zut_is_kotlin_number_bitwise() {
    // name-matcher.ts:6972-6985: a Kotlin reference's candidate named `and`, `or`, `xor`, `shl`, `shr`, `ushr` or
    // `inv` whose owner's last `::` or `.` segment is a number type or `Char`.
    for (name, qn, language, bitwise) in [
        ("and", "Byte::and", Language::Kotlin, true),
        ("shr", "okio.Long::shr", Language::Kotlin, true),
        ("ushr", "okio::ULong::ushr", Language::Kotlin, true),
        ("inv", "Char::inv", Language::Kotlin, true),
        ("xor", "UByte::xor", Language::Kotlin, true),
        ("and", "Flags::and", Language::Kotlin, false),
        ("plus", "Int::plus", Language::Kotlin, false),
        ("and", "and", Language::Kotlin, false),
        ("and", "::and", Language::Kotlin, false),
        ("and", "Byte::and", Language::Java, false),
    ] {
        let n = node("m", NodeKind::Method, name, qn, "Bits.kt", Language::Kotlin, 1);
        let r = uref("c", "x.and", EdgeKind::Calls.into(), "Use.kt", language, 1);
        assert_eq!(is_kotlin_number_bitwise(&n, &r), bitwise, "{qn} {language:?}");
    }
}
