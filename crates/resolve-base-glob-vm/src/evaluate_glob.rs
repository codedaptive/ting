use super::glob_vm::run_glob;
use super::GlobNode;
use super::GlobState;

pub fn evaluate_glob(node: &GlobNode, path: &[u16], state: GlobState) -> Vec<GlobState> {
    // A root repetition shares the same VM and capture-reset rules as repetitions within a sequence.
    match node {
        GlobNode::Repeat {
            body,
            minimum,
            once,
        } => super::repeat_glob(body, *minimum, *once, path, state),
        _ => run_glob(node, path, state),
    }
}
