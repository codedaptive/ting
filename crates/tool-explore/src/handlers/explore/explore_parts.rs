use super::explore_parts_answer::answer;
use super::explore_parts_read::read_explore;
use super::explore_parts_settled::settled;
use super::rendering::ExploreAnswer;
use crate::explore::session::ExploreEmission;
use crate::explore::session::ExploreProjectState;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::FileRecord;
use ::store::StateRead;
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::handlers::xiu::catch_up;
use ::tool_support::handlers::xiu::RevisionMove;
use ::tool_support::handlers::OneStateAnswer;
use ::tool_support::project::IndexedProject;
use serde_json::Map;
use serde_json::Value;
use std::cell::RefCell;

pub(super) type ExploreRead = (
    StateRead<Result<(ExploreAnswer, Vec<FileRecord>), String>>,
    Vec<String>,
    Option<RevisionMove>,
);

pub(super) enum Settled {
    Explore(ExploreRead),
    Guidance(StateRead<OneStateAnswer>, Option<RevisionMove>),
}

pub(crate) fn explore_parts(
    project: &IndexedProject,
    query: &str,
    args: &Map<String, Value>,
    prior: Option<&ExploreProjectState>,
    node_listed: bool,
    fresh_sync: Option<BudgetedSync<'_>>,
    files: &RefCell<Vec<String>>,
) -> (ToolResult, Option<ExploreEmission>) {
    let read = || {
        settled(
            project,
            read_explore(project, query, args, prior, node_listed),
        )
    };
    let first = match read() {
        Ok(first) => first,
        Err(done) => return done,
    };
    let behind = match &first.0 {
        Settled::Explore((_, stale, moved)) => !stale.is_empty() || moved.is_some(),
        Settled::Guidance(_, moved) => moved.is_some(),
    };
    let (settled, waiting) = if let Some(fresh_sync) = fresh_sync.filter(|_| behind) {
        catch_up(project, fresh_sync);
        match read() {
            Ok(second) => second,
            Err(done) => return done,
        }
    } else {
        first
    };
    answer(project.root(), settled, files, waiting)
}
