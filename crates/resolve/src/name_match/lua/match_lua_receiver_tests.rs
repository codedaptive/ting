// codechi:test rit
//! The Lua and Luau receiver step. Expected values from fork name-matcher.ts:24409-24415, :24504, :25415-25421.

use crate::name_match::ExactNameMemo;
use super::match_lua_receiver::match_lua_receiver;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn zut_match_lua_receiver() {
    for (name, expected) in [
        ("lg:Log", Some(("Logger::Log", ResolvedBy::InstanceMethod, 0.9))),
        ("self:_assertSize", Some(("Reader::_assertSize", ResolvedBy::InstanceMethod, 0.7))),
        ("a:b:c", None),
    ] {
        for language in [Language::Lua, Language::Luau] {
            let mut ctx = MemoryContext::default();
            ctx.add_file("use.lua", "local function run()\n  local lg = Logger.new()\n  lg:Log() self:_assertSize(1)\nend");
            let mut caller = node("caller", NodeKind::Function, "run", "run", "use.lua", language, 1);
            caller.end_line = 4;
            ctx.add_node(caller);
            for (kind, qualified) in [
                (NodeKind::Class, "Logger"),
                (NodeKind::Method, "Logger::Log"),
                (NodeKind::Method, "Other::Log"),
                (NodeKind::Method, "Reader::_assertSize"),
            ] {
                let short = qualified.rsplit("::").next().unwrap();
                ctx.add_node(node(qualified, kind, short, qualified, "defs.lua", language, 1));
            }
            let r = uref("caller", name, EdgeKind::Calls.into(), "use.lua", language, 3);
            let got = match_lua_receiver(&r, &ctx, &ExactNameMemo::default(), &SwiftMemo::default(), &JsImportResolver::new())
                .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
            assert_eq!(got, expected.map(|(id, by, c)| (id.to_string(), by, c)), "{name} {language:?}");
        }
    }
}
