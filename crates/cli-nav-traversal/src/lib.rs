//! Collect graph definitions and their traversal results.

mod collect_graph_definitions;
mod collected_definition;
mod graph_answer;
mod impact_depth;
mod impact_graph_answer;
mod read_graph_answer;

pub use collected_definition::CollectedDefinition;
pub use graph_answer::GraphAnswer;
pub use impact_depth::impact_depth;
pub use impact_graph_answer::impact_graph_answer;
pub use read_graph_answer::read_graph_answer;
