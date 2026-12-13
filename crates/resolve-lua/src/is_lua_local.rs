//! `is_lua_local`: whether a Lua declaration is a `local`.

use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use shared_model::NodeKind;

/// Whether a Lua or Luau variable, constant or function is declared `local` (`local x = …`, `local function f`,
/// `local a, x = …`): its declaration line starts with the word `local` (fork `isLuaLocal`, name-matcher.ts:2205-2219,
/// `^\s*local\b`). Any other kind, and a line the file does not have, is not local.
pub fn is_lua_local(candidate: &Node, ctx: &dyn ResolutionContext) -> bool {
    if !matches!(candidate.kind, NodeKind::Variable | NodeKind::Constant | NodeKind::Function) {
        return false;
    }
    let lines = file_lines(ctx, &candidate.file_path);
    let index = usize::try_from(candidate.start_line).ok().and_then(|line| line.checked_sub(1));
    let line = lines.as_deref().zip(index).and_then(|(lines, at)| lines.get(at)).map_or("", String::as_str);
    line.trim_start()
        .strip_prefix("local")
        .is_some_and(|after| !after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
}
