//! `NON_TYPE_TOKENS`: the C++ words that never are a declared type.

/// Words that never are a declared type though one can stand right before a name: `return ptr` (fork
/// `CPP_NON_TYPE_TOKENS`, name-matcher.ts:16503-16508).
pub(crate) const NON_TYPE_TOKENS: [&str; 29] = [
    "return", "if", "else", "for", "while", "do", "switch", "case", "default", "break", "continue", "goto",
    "throw", "new", "delete", "co_await", "co_yield", "co_return", "static_cast", "const_cast", "dynamic_cast",
    "reinterpret_cast", "sizeof", "alignof", "typeid", "and", "or", "not", "xor",
];
