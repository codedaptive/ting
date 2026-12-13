//! `pascal_pointee`: the type a Pascal pointer or class-reference type stands for.

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, NodeKind};

/// A `//` comment to the end of the line, or a `{ … }` comment. `.` in JavaScript stops at `\r`, U+2028 and U+2029
/// as well as `\n`.
const COMMENT: &str = r"//[^\n\r\x{2028}\x{2029}]*$|\{[^}]*\}";

/// `= ^T` or `= class of T`. The keywords fold ASCII case only, as a JavaScript `/i` pattern without `u` does, and
/// `\b` and `\w` are ASCII, as JavaScript's are.
const POINTEE: &str = r"=\s*(?:\^|(?i-u:class)\s+(?i-u:of)(?-u:\b))\s*([A-Za-z_][A-Za-z0-9_]*)";

/// The type a Pascal pointer or class-reference type the project declares stands for (fork `pascalPointee`,
/// name-matcher.ts:23407-23425): `PFoo = ^TFoo` and `TFooClass = class of TFoo` give `TFoo`, whose members a value of
/// the type reaches. Reads the declaring line of each Pascal type alias named `type_name` (ASCII case aside), in index
/// order, with its comments blanked; the first that matches wins. `None` for any other type. The fork memoizes the
/// answer per context and name; this reads it afresh on every call.
pub(crate) fn pascal_pointee(type_name: &str, ctx: &dyn ResolutionContext) -> Option<String> {
    let comment = cached_regex(COMMENT)?;
    let pointee = cached_regex(POINTEE)?;
    ctx.shared_nodes_by_lower_name(&type_name.to_lowercase())
        .iter()
        .filter(|n| n.language == Language::Pascal && n.kind == NodeKind::TypeAlias)
        .find_map(|n| {
            let lines = file_lines(ctx, &n.file_path);
            let line = lines
                .as_deref()
                .zip(n.start_line.checked_sub(1))
                .and_then(|(lines, i)| lines.get(usize::try_from(i).ok()?))
                .map_or("", String::as_str);
            let cleaned = comment.replace_all(line, " ");
            pointee.captures(&cleaned).map(|c| c[1].to_string())
        })
}
