//! `scala_std_method_name`: is a name one of Scala's collection, Option or Future methods, or a `java.*` call Scala
//! code makes?

/// The fork's `SCALA_STD_METHODS` (name-matcher.ts:6746-6756). On an untyped value (`opts.map(…)`, `cache.get(…)`)
/// such a call is the library type's, so a by-name guess needs the receiver to name the method's owner. Matched as
/// written.
pub(crate) fn scala_std_method_name(name: &str) -> bool {
    matches!(
        name,
        "map" | "flatMap" | "filter" | "filterNot" | "foreach" | "fold" | "foldLeft" | "foldRight" | "reduce"
            | "collect" | "collectFirst" | "find" | "exists" | "forall" | "count" | "get" | "getOrElse" | "orElse"
            | "orNull" | "isEmpty" | "nonEmpty" | "isDefined" | "contains" | "headOption" | "head" | "tail" | "last"
            | "lastOption" | "take" | "drop" | "groupBy" | "sortBy" | "sorted" | "mkString" | "toList" | "toSeq"
            | "toSet" | "toMap" | "toVector" | "toArray" | "zip" | "zipWithIndex" | "size" | "length" | "update"
            | "updated" | "recover" | "recoverWith" | "transform" | "andThen" | "compose" | "onComplete" | "asScala"
            | "asJava" | "getOrElseUpdate" | "put" | "remove" | "add" | "append" | "replace" | "split" | "trim"
            | "startsWith" | "endsWith" | "format" | "equals" | "hashCode" | "toString" | "set" | "build" | "execute"
            | "of" | "encode" | "decode" | "max" | "min"
    )
}
