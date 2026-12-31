// codechi:test rit
// Lua walker cases from the fork at 4fdda779 (languages/lua.ts:62-155). They run the whole walker, so they are
// integration tests.
use super::LuaExtractor;
use crate::tree_sitter::extract_tree_sitter;
use ::shared::{ExtractionResult, Node};

mod integration {
    use super::*;

    fn node<'a>(result: &'a ExtractionResult, name: &str) -> &'a Node {
        result.nodes.iter().find(|n| n.qualified_name == name)
            .unwrap_or_else(|| panic!("missing {name}: {:?}", result.nodes))
    }

    #[test]
    fn zit_global_and_local_functions_are_lua_functions_signed_by_their_parameters() {
        let result = extract_tree_sitter("init.lua", "function configure(opts) end\nlocal function helper(x, y) end\n", &LuaExtractor);
        let configure = node(&result, "configure");
        assert_eq!((configure.kind.as_str(), configure.language.as_str()), ("function", "lua"));
        assert_eq!(configure.signature.as_deref(), Some("(opts)"));
        assert_eq!(node(&result, "helper").signature.as_deref(), Some("(x, y)"));
    }

    #[test]
    fn zit_table_functions_are_methods_on_their_table() {
        let result = extract_tree_sitter("m.lua", "function M.connect(host) end\nfunction M:send(data) end\n", &LuaExtractor);
        assert_eq!(node(&result, "M::connect").kind.as_str(), "method");
        assert_eq!(node(&result, "M::send").kind.as_str(), "method");
    }

    #[test]
    fn zit_a_local_require_is_an_import() {
        let result = extract_tree_sitter("m.lua", "local http = require(\"net.http\")\n", &LuaExtractor);
        assert_eq!(node(&result, "net.http").kind.as_str(), "import");
    }
}
