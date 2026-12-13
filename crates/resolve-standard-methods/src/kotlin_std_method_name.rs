//! `kotlin_std_method_name`: is a name one of Kotlin's scope functions or standard collection, string or conversion
//! methods?

/// The fork's `KOTLIN_STD_METHODS` (name-matcher.ts:6686-6699). On an untyped chain link (`builder.apply { … }`,
/// `list.map { … }`) such a call is the standard library's, so a by-name guess needs the receiver to name the method's
/// owner. Names project types commonly carry (`get`, `write`, `close`, `add`) are not on it. Matched as written.
pub(crate) fn kotlin_std_method_name(name: &str) -> bool {
    matches!(
        name,
        "apply" | "also" | "let" | "run" | "takeIf" | "takeUnless" | "toString" | "equals" | "hashCode" | "map"
            | "mapNotNull" | "mapIndexed" | "filter" | "filterNot" | "filterIsInstance" | "forEach" | "forEachIndexed"
            | "first" | "firstOrNull" | "last" | "lastOrNull" | "single" | "singleOrNull" | "isEmpty" | "isNotEmpty"
            | "isNullOrEmpty" | "isNullOrBlank" | "isBlank" | "isNotBlank" | "orEmpty" | "joinToString" | "toList"
            | "toMutableList" | "toSet" | "toMutableSet" | "toMap" | "toTypedArray" | "any" | "all" | "none" | "count"
            | "sumOf" | "maxOf" | "minOf" | "maxOrNull" | "minOrNull" | "sortedBy" | "sortedByDescending" | "sorted"
            | "sortedWith" | "reversed" | "drop" | "dropLast" | "take" | "takeLast" | "zip" | "flatMap" | "flatten"
            | "distinct" | "groupBy" | "associate" | "associateBy" | "associateWith" | "partition" | "contains"
            | "containsKey" | "getOrElse" | "getOrNull" | "getOrPut" | "getOrDefault" | "trim" | "trimEnd"
            | "trimStart" | "split" | "substring" | "startsWith" | "endsWith" | "replace" | "lowercase" | "uppercase"
            | "toInt" | "toLong" | "toDouble" | "toFloat" | "toIntOrNull" | "toLongOrNull" | "encodeToByteArray"
            | "decodeToString" | "copyOf" | "copyOfRange" | "indexOf" | "lastIndexOf" | "withIndex" | "asSequence"
            | "asList" | "ifEmpty" | "ifBlank" | "padStart" | "padEnd" | "repeat" | "lines" | "toCharArray"
            | "coerceAtLeast" | "coerceAtMost" | "coerceIn"
    )
}
