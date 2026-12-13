use crate::{pascal_tree_broken, read_pascal_text_routines};
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;

/// Each held read becomes a reference unless the file assigns to its name in a routine of the same class
/// (`assigned`), which shows it is a variable there; the held reads are emptied.
pub fn flush_pascal_reads(ctx: &mut ExtractorContext) {
    for read in std::mem::take(&mut ctx.pascal.reads) {
        if !ctx
            .pascal
            .assigned
            .get(&read.scope)
            .is_some_and(|names| names.contains(&read.name))
        {
            ctx.result.unresolved_references.push(read.reference);
        }
    }
}

/// The routine's class and lowercased name, and `text`: the index in `PascalWalkState::text_routines` of the header
/// the source text gives a broken tree's region, whose declarations the name also sees (the fork's `locals`), or
/// `None` for a routine the tree parsed.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PascalNameScope {
    pub(crate) class_qn: Option<String>,
    pub(crate) routine: Option<String>,
    pub(crate) text: Option<usize>,
}

/// The innermost scope's class and routine for a name at `at`'s line; `None` outside any code. Where the tree has
/// errors, a routine whose header didn't parse is a block outside any routine, or part of the routine above it, so
/// the source text says: the last text header at or before the line is the name's when it comes after the walked
/// routine's header, unless the walked routine has a header and the text's is where the unit's code resumes.
pub(crate) fn pascal_scope_at(ctx: &mut ExtractorContext, at: Node) -> Option<PascalNameScope> {
    let scope = ctx.pascal.scopes.last()?;
    let start_line = scope.start_line;
    let own = PascalNameScope {
        class_qn: scope.class_qn.clone(),
        routine: scope.routine.clone(),
        text: None,
    };
    if !pascal_tree_broken(ctx, at) {
        return Some(own);
    }
    if ctx.pascal.text_routines.is_none() {
        let routines = read_pascal_text_routines(ctx);
        ctx.pascal.text_routines = Some(routines);
    }
    let routines = ctx.pascal.text_routines.as_deref().unwrap_or_default();
    let line = u32::try_from(ctx.layer.start_position(at).row + 1).unwrap_or(u32::MAX);
    let Some(hit) = routines.partition_point(|r| r.line <= line).checked_sub(1) else {
        return Some(own);
    };
    let text = &routines[hit];
    if text.line <= start_line || (start_line > 0 && text.routine.is_none()) {
        return Some(own);
    }
    Some(PascalNameScope {
        class_qn: text.class_qn.clone(),
        routine: text.routine.clone(),
        text: Some(hit),
    })
}
