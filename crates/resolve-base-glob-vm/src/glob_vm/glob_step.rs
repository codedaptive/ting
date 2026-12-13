use super::GlobNode;
use std::rc::Rc;

/// Continuations live on the heap; neither nested syntax nor nested assertions consumes the Rust call stack.
#[derive(Clone)]
pub(super) enum GlobStep<'a> {
    Node(&'a GlobNode, &'a [GlobNode], bool),
    Save(usize, usize),
    Repeat {
        body: &'a GlobNode,
        arena: &'a [GlobNode],
        backwards: bool,
        minimum: usize,
        once: bool,
        slots: Rc<Vec<usize>>,
    },
    After {
        body: &'a GlobNode,
        arena: &'a [GlobNode],
        backwards: bool,
        minimum: usize,
        once: bool,
        start: usize,
        slots: Rc<Vec<usize>>,
    },
}
