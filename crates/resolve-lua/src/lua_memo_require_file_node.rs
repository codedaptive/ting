//! `LuaMemo::require_file_node`: the file node a Lua `require` loads.

use crate::lua_memo::LuaMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths_import::lua_require_file;
use shared_model::Node;
use shared_model::NodeKind;

impl LuaMemo {
    /// The file node of the project file `require(name)` written in `from_file` loads (`lua_require_file` over the
    /// project's `.lua` and `.luau` files, listed once per run; a best match with no file node yields to the next
    /// candidate), or `None`: for a module outside the project or one no file with a file node answers, or a
    /// `from_file` that cannot be read (fork `resolveViaImport`, import-resolver.ts:3319-3322, which gives up on a file
    /// with no import mappings, as every Lua file is, that cannot be read).
    pub fn require_file_node(&self, name: &str, from_file: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
        ctx.read_lines(from_file)?;
        let files = self.files.get_or_init(|| {
            ctx.get_all_files()
                .into_iter()
                .filter(|f| f.ends_with(".lua") || f.ends_with(".luau"))
                .collect()
        });
        lua_require_file(name, from_file, files, |file| {
            ctx.shared_nodes_in_file(file).iter().find(|n| n.kind == NodeKind::File).cloned()
        })
    }
}
