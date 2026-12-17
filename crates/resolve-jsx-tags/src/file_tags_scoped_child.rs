//! `FileTags::scoped_child`: a tag's child once the names its parent binds are read (4fdda779
//! callback-synthesizer.ts:2749-2781).

use ::shared_model::Node;

use resolve_jsx_scopes::declared_inside;
use crate::file_tags::FileTags;
use resolve_jsx_scopes::functions_around;
use resolve_jsx_scopes::own_lines_bind;
use crate::scope_binds::scope_binds;
use resolve_jsx_scopes::SpanTags;

impl<'a> FileTags<'a> {
    /// What the tag `name`, first written on `line` of `parent` (whose span is `names`), renders, given `child`,
    /// what the name resolves to. A name the parent binds itself is that local and renders only a component
    /// declared inside (`declared_inside`): for a file or top-level value (#2587), a name its own lines declare
    /// or the file destructures at its top; for a function, a name it or a function around it binds by the tag's
    /// line (excalidraw's example app destructures `Sidebar` once and renders it in nested functions too), else
    /// one the file destructures at its top (refine's `const { Title, Text } = Typography`), which renders a
    /// component the outermost function around declares. `around` holds the functions around the parent,
    /// innermost first, once a tag needs them.
    pub fn scoped_child<'p>(
        &'p self,
        parent: &'p Node,
        names: &SpanTags,
        (name, line): (&str, u32),
        child: Node,
        around: &mut Option<Vec<&'p Node>>,
    ) -> Option<Node> {
        let (ctx, file) = (self.f.ctx, self.f.file);
        if self.owners.owns(&parent.id, 0).is_some() {
            let local = (names.bare.contains(name) && own_lines_bind(name, &names.src)) || self.destructured_at_top(name);
            return if local { declared_inside(ctx, name, parent, child) } else { Some(child) };
        }
        if scope_binds(names, parent, name, line, file, ctx) {
            return declared_inside(ctx, name, parent, child);
        }
        let around = around.get_or_insert_with(|| functions_around(&self.fns, parent));
        let binder = around
            .iter()
            .copied()
            .find(|func| scope_binds(&self.span_of(func), func, name, line, file, ctx));
        if let Some(binder) = binder {
            return declared_inside(ctx, name, binder, child);
        }
        if self.destructured_at_top(name) {
            return declared_inside(ctx, name, around.last().copied().unwrap_or(parent), child);
        }
        Some(child)
    }
}
