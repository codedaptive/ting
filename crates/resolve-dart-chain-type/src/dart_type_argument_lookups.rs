//! `DART_TYPE_ARGUMENT_LOOKUPS`: the Dart lookups that hand back an instance of the type they are given.

/// Lookups that hand back an instance of the one type argument they are given (fork `name-matcher.ts:5414-5417`):
/// provider's and flutter_bloc's `context.read<T>()` / `watch<T>()` / `BlocProvider.of<T>(context)`, get_it's
/// `get<T>()`, GetX's `find<T>()`, and Flutter's `findAncestorStateOfType<T>()` family. A chain whose receiver no
/// declaration types still reaches `T` through one of them.
pub(crate) const DART_TYPE_ARGUMENT_LOOKUPS: [&str; 12] = [
    "read",
    "watch",
    "get",
    "find",
    "of",
    "maybeOf",
    "call",
    "dependOnInheritedWidgetOfExactType",
    "getInheritedWidgetOfExactType",
    "findAncestorStateOfType",
    "findAncestorWidgetOfExactType",
    "findRootAncestorStateOfType",
];
