//! `dart_std_method_name`: is a name one of Dart's String, List, Iterable, Map or Set methods?

/// The fork's `DART_STD_METHODS` (name-matcher.ts:6860-6868). On an untyped receiver (`ext.endsWith(".avi")`,
/// `items.firstWhere(…)`) such a call is the built-in type's, so a by-name guess needs the receiver to name the
/// method's owner. Names are matched as written: Dart's are case-sensitive.
pub(crate) fn dart_std_method_name(name: &str) -> bool {
    matches!(
        name,
        "endsWith" | "startsWith" | "contains" | "split" | "substring" | "trim" | "trimLeft" | "trimRight"
            | "toLowerCase" | "toUpperCase" | "replaceAll" | "replaceFirst" | "replaceRange" | "indexOf"
            | "lastIndexOf" | "padLeft" | "padRight" | "codeUnitAt" | "allMatches" | "firstMatch" | "hasMatch"
            | "addAll" | "removeAt" | "removeWhere" | "removeLast" | "retainWhere" | "insertAll" | "where"
            | "whereType" | "forEach" | "toList" | "toSet" | "join" | "reduce" | "fold" | "any" | "every"
            | "firstWhere" | "lastWhere" | "singleWhere" | "containsKey" | "containsValue" | "putIfAbsent"
            | "sublist" | "take" | "takeWhile" | "skip" | "skipWhile" | "expand" | "cast" | "compareTo"
            | "elementAt" | "followedBy" | "asMap" | "getRange" | "setAll" | "fillRange" | "shuffle" | "sort"
            | "indexWhere" | "lastIndexWhere"
    )
}
