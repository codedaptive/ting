//! `CppDeclared`: what one C++ scope declares under a name.

/// What a scope declares under a name, by the qualified name declared (fork `Declared`, cpp-type-aliases.ts:317-331).
/// Every alias of the name counts as one answer: for a declared type each segment is read as written with template
/// arguments (`cppTypeNamed`, :716), so no alias template is set aside, and `declaration_node` chooses among the
/// aliases of the name afterwards, which makes the fork's `pickAlias` and `ambiguous` answers the same here.
pub(crate) enum CppDeclared {
    /// A class, struct or union, with or without other declarations of the name (`typedef struct Node Node;`).
    Class(String),
    /// An enum.
    Enum(String),
    /// Only aliases.
    Alias(String),
    /// A namespace or another kind that is no type a member can be declared with.
    Other,
}
