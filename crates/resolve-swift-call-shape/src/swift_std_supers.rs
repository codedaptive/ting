//! `swift_std_supers`: what a standard-library collection type or protocol refines.

/// What the standard library's collection types and protocols refine (fork `SWIFT_STD_SUPERS`), so a project extension
/// of `Collection` is in reach of a type that conforms to `RandomAccessCollection`. UIKit / AppKit ancestry comes from
/// the Objective-C table (`objc_system_super`).
const STD_SUPERS: [(&str, &[&str]); 17] = [
    ("RandomAccessCollection", &["BidirectionalCollection"]),
    ("BidirectionalCollection", &["Collection"]),
    ("MutableCollection", &["Collection"]),
    ("RangeReplaceableCollection", &["Collection"]),
    ("Collection", &["Sequence"]),
    ("LazySequenceProtocol", &["Sequence"]),
    (
        "LazyCollectionProtocol",
        &["Collection", "LazySequenceProtocol"],
    ),
    ("StringProtocol", &["BidirectionalCollection"]),
    (
        "Array",
        &[
            "RandomAccessCollection",
            "MutableCollection",
            "RangeReplaceableCollection",
        ],
    ),
    (
        "ArraySlice",
        &[
            "RandomAccessCollection",
            "MutableCollection",
            "RangeReplaceableCollection",
        ],
    ),
    (
        "ContiguousArray",
        &[
            "RandomAccessCollection",
            "MutableCollection",
            "RangeReplaceableCollection",
        ],
    ),
    ("String", &["StringProtocol", "RangeReplaceableCollection"]),
    (
        "Substring",
        &["StringProtocol", "RangeReplaceableCollection"],
    ),
    ("Dictionary", &["Collection"]),
    ("Set", &["Collection", "SetAlgebra"]),
    ("Range", &["RandomAccessCollection"]),
    ("ClosedRange", &["RandomAccessCollection"]),
];

/// The standard-library types or protocols `name` refines, or `None` for a name the table does not list.
pub(crate) fn swift_std_supers(name: &str) -> Option<&'static [&'static str]> {
    STD_SUPERS.iter().find(|(n, _)| *n == name).map(|(_, s)| *s)
}
