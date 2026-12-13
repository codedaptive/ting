//! Python's built-in type names.

/// The built-in type names a dotted Python call's receiver can spell (fork `PYTHON_BUILT_IN_TYPES`, index.ts:149-152):
/// a call on one (`str.join`, `dict.fromkeys`) is the runtime's, never a project method.
pub(crate) const PYTHON_BUILT_IN_TYPES: [&str; 13] = [
    "list", "dict", "set", "tuple", "str", "int", "float", "bool", "bytes", "bytearray", "frozenset", "object", "super",
];
