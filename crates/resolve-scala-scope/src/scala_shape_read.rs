//! `ScalaShape::read`.

use crate::scala_name_at::scala_name_at;
use crate::scala_receiver_name::scala_receiver_name;
use crate::scala_shape::ScalaShape;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

impl ScalaShape {
    /// Reads the shape of `r` from its line: the first standalone occurrence of the name (`scala_name_at`) is a
    /// chain link when the text before it ends with a dot.
    pub(crate) fn read(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> ScalaShape {
        let line = file_lines(ctx, &r.file_path)
            .zip((r.line as usize).checked_sub(1))
            .and_then(|(lines, index)| lines.get(index).cloned());
        let Some((line, at)) = line.and_then(|l| scala_name_at(&l, &r.reference_name).map(|at| (l, at))) else {
            return ScalaShape::Unread;
        };
        let before = &line[..at];
        if before.trim_end().ends_with('.') {
            ScalaShape::Chain(scala_receiver_name(before))
        } else {
            ScalaShape::Bare
        }
    }
}
