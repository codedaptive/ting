//! `GraphTraverser`: BFS, DFS, callers, callees, impact and paths over a `GraphReader` (the fork's traversal.ts).

use graph_reader::GraphReader;

/// The traversal algorithms, each in its own file of this folder, reading through `reader`.
#[derive(Clone, Copy)]
pub struct GraphTraverser<'a> {
    pub(super) reader: &'a dyn GraphReader,
}

impl<'a> GraphTraverser<'a> {
    /// A traverser over `reader`.
    pub fn new(reader: &'a dyn GraphReader) -> GraphTraverser<'a> {
        GraphTraverser { reader }
    }
}
