//! `csharp_declaration_source`: a C# declaration's source past its attributes.

use crate::csharp_past_attributes::csharp_past_attributes;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// Fork `csharpDeclarationSource` (`name-matcher.ts:8191-8195`): the lines of `node` (start to end, joined by `\n`)
/// from past the attribute lists it opens with, as a node starts at its attributes. The file is read through `memo`;
/// an unreadable one has no source.
pub fn csharp_declaration_source(node: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> String {
    let Some(file) = memo.file(ctx, &node.file_path) else {
        return String::new();
    };
    let from = usize::try_from(node.start_line.saturating_sub(1)).unwrap_or(usize::MAX);
    let to = usize::try_from(node.end_line).unwrap_or(usize::MAX);
    let source = file.lines.get(from..to.min(file.lines.len())).unwrap_or_default().join("\n");
    source[csharp_past_attributes(&source, 0)..].to_owned()
}
