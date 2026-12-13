//! The keywords an expression follows (4fdda779 jsx-code.ts:49-53).

/// Keywords an expression follows: a `<` after one opens an element, a `/` a regex.
pub const BEFORE_EXPRESSION: [&str; 15] = [
    "return",
    "typeof",
    "instanceof",
    "in",
    "of",
    "new",
    "delete",
    "void",
    "throw",
    "case",
    "do",
    "else",
    "yield",
    "await",
    "default",
];
