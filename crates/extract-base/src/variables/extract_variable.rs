//! Each native declaration path returns exactly the roots executed under created binding owners.

use crate::variables::{
    extract_assignment_variable, extract_c_variables, extract_generic_variable, extract_go_variables, extract_js_variables,
    extract_lua_variables, extract_swift_variable,
};
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, WalkedSyntaxIds};

pub fn extract_variable(ctx: &mut NativeWalker, node: Node) -> WalkedSyntaxIds {
    match ctx.extractor.language() {
        Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx | Language::Cfscript | Language::Arkts => {
            extract_js_variables(ctx, node)
        }
        Language::Python | Language::Ruby => extract_assignment_variable(ctx, node),
        Language::Go => extract_go_variables(ctx, node),
        Language::Lua | Language::Luau => {
            extract_lua_variables(ctx, node);
            WalkedSyntaxIds::new()
        }
        Language::C | Language::Objc => {
            extract_c_variables(ctx, node);
            WalkedSyntaxIds::new()
        }
        Language::Swift => {
            extract_swift_variable(ctx, node);
            WalkedSyntaxIds::new()
        }
        _ => extract_generic_variable(ctx, node),
    }
}
