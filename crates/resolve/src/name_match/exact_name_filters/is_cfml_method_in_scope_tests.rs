// codechi:test rit
//! Whether a bare CFML call can mean a method (fork `name-matcher.ts:8772-8776`).

use super::is_cfml_method_in_scope::is_cfml_method_in_scope;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn method(file: &str) -> Node {
    node(&format!("{file}#init"), NodeKind::Method, "init", "init", file, Language::Cfml, 2)
}

/// Each row: the calling file, its line 2, and whether each of `Main.cfc`'s own, its parent `Base.cfc`'s and an
/// unrelated `Other.cfc`'s `init` is in scope.
#[test]
fn a_component_reaches_its_chain_and_a_template_or_receiver_reaches_all() {
    let rows = [
        ("Main.cfc", "<cfset x = init()>", [true, true, false]),
        ("MAIN.CFC", "<cfset x = init()>", [false, true, false]),
        ("Main.cfc", "<cfset x = svc.init()>", [true, true, true]),
        ("index.cfm", "<cfset x = init()>", [true, true, true]),
    ];
    for (file, line, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file(file, &format!("<cfcomponent extends=\"Base\">\n{line}\n</cfcomponent>\n"));
        ctx.add_file("Main.cfc", &format!("<cfcomponent extends=\"Base\">\n{line}\n</cfcomponent>\n"));
        ctx.add_node(node("Base.cfc", NodeKind::Class, "Base", "Base", "Base.cfc", Language::Cfml, 1));
        let r = uref("caller", "init", EdgeKind::Calls.into(), file, Language::Cfml, 2);
        let memo = ExactNameMemo::default();
        let in_scope = is_cfml_method_in_scope(&r, &ctx, &memo);
        let got = ["Main.cfc", "Base.cfc", "Other.cfc"].map(|f| in_scope(&method(f)));
        assert_eq!(got, expected, "{file}: {line}");
    }
}
