//! `StoreFacts`: the `SuspectFacts` a ranking reads from the index and the project (the fork's `definitionsStmt`,
//! `importsStmt`, `options.isStdMethod` and `getCargoWorkspaceCrateMap` inside `findSuspectsInDb`).

use resolve_base_model::context::ResolutionContext;
use std::cell::RefCell;
use graph_api::NodeReads;
use graph_data::GraphError;

/// Facts over one store and one project. The trait's answers cannot fail, so a failing read answers as if it found
/// nothing and its error is kept here (the first one only) for the caller to take after the ranking.
pub struct StoreFacts<'a> {
    pub(crate) reads: &'a dyn NodeReads,
    pub(crate) context: &'a dyn ResolutionContext,
    pub(crate) error: RefCell<Option<GraphError>>,
}
