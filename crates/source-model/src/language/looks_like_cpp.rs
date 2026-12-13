//! `looks_like_cpp`: whether a `.h` file holds C++.

use std::borrow::Cow;
use std::sync::LazyLock;

use regex::Regex;

use shared_text::utf16_prefix;

/// Constructs unique to C++ and never valid C, looked for in the first 8 KB: `namespace`, `class X {`/`class X :`,
/// a class or struct annotated with an ALL-CAPS export macro (`class ENGINE_API UFoo : ...`, a shape with no C
/// reading), `template <`, an access section, `virtual`, and `using namespace` / `using X =`. `[0-9A-Za-z_]` and
/// `(?-u:\b)` keep JavaScript's ASCII `\w` and `\b`.
static CPP_SIGNALS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?-u:\b)namespace(?-u:\b)",
        r"|(?-u:\b)class\s+[0-9A-Za-z_]+\s*[:{]",
        r"|(?-u:\b)(?:class|struct)\s+[A-Z][A-Z0-9_]+\s+[0-9A-Za-z_]+\s*(?:final\s*)?[:{]",
        r"|(?-u:\b)template\s*<",
        r"|(?-u:\b)(?:public|private|protected)\s*:",
        r"|(?-u:\b)virtual(?-u:\b)",
        r"|(?-u:\b)using\s+(?:namespace(?-u:\b)|[0-9A-Za-z_]+\s*=)",
    ))
    .ok()
});

/// A class/struct base clause (`struct Derived : public Base<T> {`), which C never has: in C only `{`, `;`, `*`, a
/// declarator or `)` follows `struct <tag>`, a bit-field's `:` follows a member name, and a ternary's `:` is
/// separated from the tag. The base must be followed by `{` or `,`, which prose never is.
static CPP_BASE_CLAUSE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?-u:\b)(?:class|struct)\s+[0-9A-Za-z_]+\s*(?:final\s*)?:\s*",
        r"(?:(?:public|protected|private|virtual)\s+)*[A-Za-z_][0-9A-Za-z_:]*(?:\s*<[^{};]*>)?\s*[{,]",
    ))
    .ok()
});

/// Block and line comments; the lazy block match keeps the scan linear. These patterns are fixed literals; one
/// that did not compile would match nothing.
static C_COMMENT: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"/\*[\s\S]*?\*/|//[^\n]*").ok());

/// The fork's `looksLikeCpp`. Two passes: the C++-only constructs in the first 8192 UTF-16 units, then a base clause
/// anywhere in the file with comments blanked, since a large header can put its only C++ signal past a long
/// C-compatible preamble, and a doc comment's prose (`struct foo: x, y`) must not flip a C header.
pub(super) fn looks_like_cpp(source: &str) -> bool {
    if CPP_SIGNALS
        .as_ref()
        .is_some_and(|re| re.is_match(utf16_prefix(source, 8192)))
    {
        return true;
    }
    let code = C_COMMENT
        .as_ref()
        .map_or(Cow::Borrowed(source), |re| re.replace_all(source, " "));
    CPP_BASE_CLAUSE.as_ref().is_some_and(|re| re.is_match(&code))
}
