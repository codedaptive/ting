//! `vb_element_type`: what a `For Each` over a VB.NET value binds.

use crate::vb_type::VbType;

/// .NET's collections of one element type: `For Each x In list` over a `List(Of T)` binds a `T` (fork
/// `VB_ELEMENT_COLLECTIONS`, vbnet-receivers.ts:63).
const VB_ELEMENT_COLLECTIONS: [&str; 19] = [
    "List",
    "IList",
    "IEnumerable",
    "ICollection",
    "IReadOnlyList",
    "IReadOnlyCollection",
    "HashSet",
    "SortedSet",
    "Queue",
    "Stack",
    "LinkedList",
    "ObservableCollection",
    "Collection",
    "ReadOnlyCollection",
    "BindingList",
    "ConcurrentBag",
    "ConcurrentQueue",
    "ConcurrentStack",
    "BlockingCollection",
];

/// The type of what a `For Each` over a value of type `t` binds: an array's element type, or the one type argument
/// of a .NET collection named without regard to case, unless that argument was unreadable (`?`) (fork
/// `elementType`, vbnet-receivers.ts:65-70).
pub fn vb_element_type(t: &VbType) -> Option<VbType> {
    if t.array {
        return Some(VbType { array: false, ..t.clone() });
    }
    match t.args.as_deref() {
        Some([arg])
            if arg.name != "?"
                && VB_ELEMENT_COLLECTIONS.iter().any(|c| c.eq_ignore_ascii_case(&t.name)) =>
        {
            Some(arg.clone())
        }
        _ => None,
    }
}
