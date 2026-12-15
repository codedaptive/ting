/// The keywords besides the type and parenthesized ones.
const OTHER_KEYWORDS: &[&[u8]] = &[
    b"const", b"volatile", b"static", b"extern", b"inline", b"virtual", b"explicit", b"constexpr", b"consteval",
    b"constinit", b"friend", b"mutable", b"thread_local", b"register", b"typedef", b"using", b"template",
    b"typename", b"class", b"struct", b"union", b"enum", b"namespace", b"operator", b"goto", b"break", b"continue",
    b"default", b"public", b"private", b"protected", b"this", b"true", b"false", b"nullptr", b"and", b"or", b"not",
    b"xor", b"bitand", b"bitor", b"compl", b"and_eq", b"or_eq", b"xor_eq", b"not_eq",
];

/// Whether `word` is a C++ keyword the declarator scans know: a type keyword, a keyword taking a parenthesized
/// operand, or one of the others (specifiers, class keys, access, literals, alternative operators).
pub(crate) fn is_cpp_keyword(word: &[u8]) -> bool {
    is_cpp_type_keyword(word) || is_cpp_paren_keyword(word) || OTHER_KEYWORDS.contains(&word)
}

/// Type keywords that may stand right before a declared name (`int count_ …`).
const TYPE_KEYWORDS: &[&[u8]] = &[
    b"void", b"bool", b"char", b"char8_t", b"char16_t", b"char32_t", b"wchar_t", b"short", b"int", b"long", b"float",
    b"double", b"signed", b"unsigned", b"auto",
];

/// Whether `word` is a C++ type keyword.
pub(crate) fn is_cpp_type_keyword(word: &[u8]) -> bool {
    TYPE_KEYWORDS.contains(&word)
}

/// Keywords that take a parenthesized operand: a `)` closing one of these closes no parameter list, so a token
/// after it is no trailing attribute. `constexpr` and `consteval` stand before the condition of `if constexpr (…)`.
const PAREN_KEYWORDS: &[&[u8]] = &[
    b"if", b"while", b"for", b"switch", b"catch", b"return", b"sizeof", b"alignof", b"alignas", b"decltype",
    b"typeid", b"noexcept", b"throw", b"static_assert", b"new", b"delete", b"case", b"requires", b"co_await",
    b"co_yield", b"co_return", b"asm", b"__asm__", b"__attribute__", b"__attribute", b"__declspec", b"_Pragma",
    b"else", b"do", b"constexpr", b"consteval", b"explicit", b"typeof", b"__typeof__", b"__typeof", b"_Alignof",
    b"__alignof__", b"volatile", b"__volatile__",
];

/// Whether `word` is one of the C++ keywords that take a parenthesized operand.
pub(crate) fn is_cpp_paren_keyword(word: &[u8]) -> bool {
    PAREN_KEYWORDS.contains(&word)
}
