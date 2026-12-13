//! `binds_alias`: whether an import line renames the symbol it imports (server spec rule 59, "An alias").

use tool_orphans_mentions::is_ident_char;
use super::find_ident::find_ident;

/// True when `line` writes `name` as a whole identifier followed by `as` and another name, the alias form Rust
/// (`use a::B as C;`) and Python (`from m import b as c`) share.
pub(super) fn binds_alias(line: &str, name: &str) -> bool {
    let mut from = 0;
    while let Some(at) = find_ident(line, name, from) {
        from = at + name.len();
        let renamed = line[from..].trim_start().strip_prefix("as").is_some_and(|tail| {
            tail.starts_with(char::is_whitespace) && tail.trim_start().starts_with(is_ident_char)
        });
        if renamed {
            return true;
        }
    }
    false
}
