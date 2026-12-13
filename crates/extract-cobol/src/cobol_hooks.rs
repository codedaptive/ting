//! cobol.ts:435-526: COBOL's flat, column-oriented tree does not fit the walker's type lists, so every symbol
//! comes from `visit_node`.

use super::{
    cobol_pre_parse, current_scope, end_line_of, handle_copy, handle_exec, named_children, program_name,
    walk_data_entries, walk_procedure_children, CobolExtractor,
};
use ::extract_base::tree_sitter::{ExtractorContext, LanguageHooks, NodeExtra};
use ::shared::NodeKind;
use ::tree_sitter::Node;
use std::borrow::Cow;

impl LanguageHooks for CobolExtractor {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        Cow::Owned(cobol_pre_parse(source))
    }

    /// A program is a `module` scoping its children; a PROCEDURE DIVISION is walked as sections and paragraphs;
    /// a working-storage section or record description list as data entries; a copybook fragment as data (when it
    /// holds a record description list) or as procedure text; COPY and EXEC in place. Everything else declines.
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        match node.kind() {
            "program_definition" => visit_program(node, ctx),
            "procedure_division" => walk_procedure_children(&named_children(node), end_line_of(node, &ctx.walk_source()), ctx),
            "working_storage_section" | "record_description_list" => walk_data_entries(&named_children(node), ctx),
            "copybook_fragment" => visit_copybook(node, ctx),
            "copy_statement" => handle_copy(node, ctx),
            "exec_statement" => {
                let from = current_scope(ctx);
                handle_exec(node, ctx, &from);
            }
            _ => return false,
        }
        true
    }
}

/// A `module` named by PROGRAM-ID (none without one), the scope of the program's named children while they are
/// visited.
fn visit_program(node: Node, ctx: &mut ExtractorContext) {
    let module = program_name(node, ctx.walk_source())
        .and_then(|name| ctx.create_node(NodeKind::Module, name, node, NodeExtra::default()))
        .map(|index| ctx.result.nodes[index].id.clone());
    if let Some(id) = &module {
        ctx.push_scope(id.clone());
    }
    for child in named_children(node) {
        ctx.visit_from_hook(child);
    }
    if module.is_some() {
        ctx.pop_scope();
    }
}

/// A data copybook's children are visited; a procedure copybook's paragraphs and statements are walked flat.
fn visit_copybook(node: Node, ctx: &mut ExtractorContext) {
    let children = named_children(node);
    if children.iter().any(|c| c.kind() == "record_description_list") {
        for child in children {
            ctx.visit_from_hook(child);
        }
    } else {
        walk_procedure_children(&children, end_line_of(node, &ctx.walk_source()), ctx);
    }
}
