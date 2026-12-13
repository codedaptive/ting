use super::glob_vm::run_glob;
use super::GlobNode;
use super::GlobState;

/// Evaluate a standalone quantifier with the same ordered backtracking VM used for whole patterns.
pub(super) fn repeat_glob(
    body: &GlobNode,
    minimum: usize,
    once: bool,
    path: &[u16],
    state: GlobState,
) -> Vec<GlobState> {
    let node = GlobNode::Repeat {
        body: Box::new(body.clone()),
        minimum,
        once,
    };
    run_glob(&node, path, state)
}
