//! Evaluate Cargo member patterns over UTF-16 without recursing on the call stack.
mod glob_vm;
mod evaluate_glob;
mod evaluate_glob_assertion;
mod evaluate_glob_leaf;
use evaluate_glob_assertion::evaluate_glob_assertion;
use evaluate_glob_leaf::evaluate_glob_leaf;
mod glob_node;
mod glob_state;
mod repeat_glob;
pub use evaluate_glob::evaluate_glob;
pub use glob_node::GlobNode;
pub use glob_state::GlobState;
use repeat_glob::repeat_glob;
