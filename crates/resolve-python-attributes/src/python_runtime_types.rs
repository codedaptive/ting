//! Python types whose methods are the runtime's.

/// The Python types whose methods are the runtime's, never a project symbol's (fork `PYTHON_RUNTIME_TYPES`,
/// name-matcher.ts:27839-27847): the builtins, `typing`'s container aliases and `collections`' containers, plain and
/// spelled through `collections.`.
pub(crate) const PYTHON_RUNTIME_TYPES: &[&str] = &[
    "list", "dict", "set", "frozenset", "tuple", "str", "bytes", "bytearray",
    "int", "float", "complex", "bool", "object", "type", "range", "slice",
    "List", "Dict", "Set", "FrozenSet", "Tuple", "Sequence", "Mapping",
    "MutableMapping", "MutableSequence", "Iterable", "Iterator", "Callable",
    "deque", "defaultdict", "OrderedDict", "Counter",
    "collections.deque", "collections.defaultdict", "collections.OrderedDict", "collections.Counter",
];
