//! `crosses_code_boundary`: do these two languages belong to different code families?

use ::shared_model::Language;
use super::same_language_family::language_family;

/// True when both are code languages of different families (fork `crossesCodeBoundary`); config and markup never
/// cross.
pub fn crosses_code_boundary(a: Language, b: Language) -> bool {
    matches!((code_family(a), code_family(b)), (Some(fa), Some(fb)) if fa != fb)
}

/// The family of a code language: its `language_family`, else its own name's family for the standalone code
/// languages. `None` for config and markup (yaml, xml, liquid, ...), whose transitions stay open.
pub(crate) fn code_family(language: Language) -> Option<&'static str> {
    use ::shared_model::language::Language::*;
    if let Some(family) = language_family(language) {
        return Some(family);
    }
    match language {
        Python => Some("python"),
        Go => Some("go"),
        Rust => Some("rust"),
        Php => Some("php"),
        Ruby => Some("ruby"),
        Dart => Some("dart"),
        Lua | Luau => Some("lua"),
        R => Some("r"),
        Erlang => Some("erlang"),
        Pascal => Some("pascal"),
        Solidity => Some("solidity"),
        Nix => Some("nix"),
        Cobol => Some("cobol"),
        _ => None,
    }
}
