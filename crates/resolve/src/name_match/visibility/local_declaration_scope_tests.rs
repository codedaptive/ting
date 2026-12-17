// codechi:test rit
//! The body a variable is local to.

use super::local_declaration_scope::local_declaration_scope;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn at(id: &str, kind: NodeKind, start: u32, end: u32, column: u32, language: Language) -> Node {
    let mut n = node(id, kind, id, id, "a.x", language, start);
    n.end_line = end;
    n.start_column = column;
    n
}

#[test]
fn the_innermost_multi_line_function_holding_it() {
    let outer = at("outer", NodeKind::Function, 1, 20, 0, Language::Swift);
    let inner = at("inner", NodeKind::Function, 5, 10, 4, Language::Swift);
    let one_line = at("one", NodeKind::Function, 6, 6, 0, Language::Swift);
    let v = at("v", NodeKind::Variable, 6, 6, 8, Language::Swift);
    let top = at("top", NodeKind::Variable, 30, 30, 0, Language::Swift);
    let ctx = context_of(vec![outer, inner, one_line, v.clone(), top.clone()]);
    assert_eq!(local_declaration_scope(&v, &ctx), Some((5, 10)));
    assert_eq!(local_declaration_scope(&top, &ctx), None);
}

#[test]
fn a_function_starting_after_it_on_its_line_or_c_nesting_is_no_scope() {
    let f = at("f", NodeKind::Function, 3, 9, 10, Language::Swift);
    let v = at("v", NodeKind::Variable, 3, 3, 4, Language::Swift);
    let ctx = context_of(vec![f, v.clone()]);
    assert_eq!(local_declaration_scope(&v, &ctx), None);
    let cf = at("cf", NodeKind::Function, 1, 9, 0, Language::C);
    let cv = at("cv", NodeKind::Variable, 3, 3, 4, Language::C);
    let ctx = context_of(vec![cf, cv.clone()]);
    assert_eq!(local_declaration_scope(&cv, &ctx), None);
}

// Fork name-matcher.ts:1835: a Lua global assigned inside a function is still global.
#[test]
fn a_lua_declaration_has_a_scope_only_when_local() {
    for (language, text, expected) in [
        (Language::Lua, "  local v = 1", Some((1, 9))),
        (Language::Luau, "  local v = 1", Some((1, 9))),
        (Language::Lua, "  v = 1", None),
        (Language::Luau, "  v = 1", None),
    ] {
        let f = at("f", NodeKind::Function, 1, 9, 0, language);
        let v = at("v", NodeKind::Variable, 3, 3, 2, language);
        let mut ctx = context_of(vec![f, v.clone()]);
        ctx.add_file("a.x", &format!("function f()\n\n{text}\nend"));
        assert_eq!(local_declaration_scope(&v, &ctx), expected, "{language:?} {text:?}");
    }
}
