use super::{
    admit_call_root, call_data_folder, not_indexed_text::not_indexed_text,
    project_tool::ProjectTool,
};
use crate::checkpoint::{
    append_checkpoint_footer, fresh_asked, fresh_checkpoint, measure_pending, read_checkpoint,
    resolve_fresh_timeout_ms, BudgetedSync, FreshBudget,
};
use crate::folder::{is_partial_index, place_partial_index_sign};
use crate::handlers::error_result;
use crate::handlers::focus::SESSION_FOCUS_ARG;
use crate::handlers::OPEN_FAILURE_GUIDANCE;
use crate::project::with_indexed_project;
use crate::project::IndexedProject;
use ::repo_state::detect_worktree_index_mismatch;
use ::repo_state::worktree_mismatch_notice;
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::FreshSync;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::shared::git::default_vcs;
use ::shared::sensitive_path::validate_project_path;
use serde_json::{json, Map, Value};
use std::path::Path;

impl ProjectTool {
    pub(super) fn answer_call(
        &self,
        call: &ToolCall,
        has_builder: bool,
        fresh_sync: Option<&dyn FreshSync>,
        cli_index_root: Option<&Path>,
        cli_folder: Option<&str>,
        answer: impl FnOnce(
            &IndexedProject,
            &Map<String, Value>,
            Option<&WorktreeIndexMismatch>,
            Option<BudgetedSync<'_>>,
        ) -> ToolResult,
    ) -> Result<ToolResult, String> {
        let budget = FreshBudget::start(resolve_fresh_timeout_ms(
            std::env::var("CCTING_FRESH_TIMEOUT_MS").ok().as_deref(),
        ));
        let root = match admit_call_root(
            call,
            has_builder,
            cli_index_root,
            None,
            &["path", "pattern"],
            validate_project_path,
        ) {
            Ok(root) => root,
            Err(refusal) => return Ok(refusal),
        };
        let Some(root) = root else {
            return Ok(ToolResult::text(not_indexed_text(&call.project_path)));
        };
        let handle = match call.projects.open_in(
            &root,
            call_data_folder(cli_index_root, cli_folder).as_deref(),
        ) {
            Ok(handle) => handle,
            Err(message) => return Ok(error_result(&format!("{message}{OPEN_FAILURE_GUIDANCE}"))),
        };
        let mismatch = detect_worktree_index_mismatch(&default_vcs(), &call.project_path, &root);
        let mut args = call.args.clone();
        args.insert(SESSION_FOCUS_ARG.into(), json!(call.focus));
        let answered = with_indexed_project(handle.as_ref(), |project| {
            let fresh = fresh_asked(&args).then(|| fresh_checkpoint(project, fresh_sync, budget));
            let reply = answer(
                project,
                &args,
                mismatch.as_ref(),
                fresh_sync.map(|sync| BudgetedSync { sync, budget }),
            );
            let partial = !reply.is_error && is_partial_index(project);
            append_checkpoint_footer(
                place_partial_index_sign(reply, partial),
                &args,
                fresh,
                || {
                    read_checkpoint(ProjectHandle::root(project), &default_vcs(), || {
                        measure_pending(project)
                    })
                },
            )
        });
        let Some(mut result) = answered else {
            return Err(format!("the project at {} is not an indexed project: the server's table was not given open_indexed_project", root.display()));
        };
        let notice = self.worktree_notice && cli_index_root.is_none();
        if let (true, false, Some(mismatch)) = (notice, result.is_error, &mismatch) {
            if let Some(first) = result.content.first_mut() {
                first.text = format!("{}\n\n{}", worktree_mismatch_notice(mismatch), first.text);
            }
        }
        Ok(result)
    }
}
