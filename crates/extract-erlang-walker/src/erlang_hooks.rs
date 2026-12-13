//! Erlang's form and call hooks delegate all recursive work to the common context.

use super::{
    atom_text, erlang_call, erlang_import, handle_app_resource, handle_behaviour, handle_fun_decl, handle_pp_define,
    handle_record_decl, handle_type_alias, read_module_facts, ErlangExtractor,
};
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::ImportHookOutcome;
use ::extract_base::tree_sitter::LanguageHooks;
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

impl LanguageHooks for ErlangExtractor {
    fn begin_file(&self, root: Node, ctx: &mut ExtractorContext) {
        *self.state.borrow_mut() = read_module_facts(root, &ctx.walk_source(), ctx.file_path);
    }
    fn extract_package(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        node.child_by_field_name("name").map(|name| atom_text(name, source))
    }
    fn extract_import(
        &self,
        node: Node,
        statement_source: &WalkSource<'_>,
        _ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        match erlang_import(node, statement_source) {
            Some(info) => ImportHookOutcome::Handled(info),
            None => ImportHookOutcome::Declined,
        }
    }
    fn extract_call(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        erlang_call(node, ctx, &self.state.borrow());
        true
    }
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        match node.kind() {
            "fun_decl" => {
                handle_fun_decl(node, ctx, &self.state);
                true
            }
            "record_decl" => {
                handle_record_decl(node, ctx);
                true
            }
            "type_alias" | "opaque" => {
                handle_type_alias(node, ctx);
                true
            }
            "pp_define" => {
                handle_pp_define(node, ctx);
                true
            }
            "behaviour_attribute" => {
                handle_behaviour(node, ctx);
                true
            }
            "spec" | "callback" => true,
            "tuple"
                if node.parent().is_some_and(|n| n.kind() == "source_file")
                    && (ctx.file_path.to_lowercase().ends_with(".app")
                        || ctx.file_path.to_lowercase().ends_with(".app.src"))
                    && node
                        .named_child(0)
                        .is_some_and(|n| n.kind() == "atom" && atom_text(n, &ctx.walk_source()) == "application") =>
            {
                handle_app_resource(node, ctx);
                true
            }
            _ => false,
        }
    }
}
