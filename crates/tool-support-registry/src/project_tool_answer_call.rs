//! `ProjectTool::answer_call`: the shared project admission and answer execution behind `call_with_answer` and
//! `call_with_session_answer`.
use crate::not_indexed_text::not_indexed_text;
use crate::project_tool::ProjectTool;
use crate::{admit_call_root, call_data_folder};
use repo_state_worktrees::{detect_worktree_index_mismatch, worktree_mismatch_notice, WorktreeIndexMismatch};
use serde_json::{json, Map, Value};
use server_core::projects::ProjectHandle;
use server_core::protocol::{FreshSync, ToolCall, ToolResult};
use shared_git::default_vcs;
use shared::sensitive_path::validate_project_path;
use std::path::Path;
use tool_support_arguments::{error_result, OPEN_FAILURE_GUIDANCE};
use tool_support_checkpoint::{
    append_checkpoint_footer, fresh_asked, fresh_checkpoint, measure_pending, read_checkpoint,
};
use tool_support_focus::SESSION_FOCUS_ARG;
use tool_support_folder::{append_partial_index_sign, is_partial_index};
use tool_support_project::{with_indexed_project, IndexedProject};

impl ProjectTool {
    /// In fork order: index-root admission, path checks, sensitive-path refusal, not-indexed guidance or
    /// open, mismatch detection, trusted focus injection, answer, then the successful answer's worktree
    /// notice and its Checkpoint footer. `fresh: true` runs the bounded wait on the open project before the
    /// answer (fork src/mcp/tools.ts:3737-3746), syncing through `fresh_sync` when there is one and only
    /// measuring when there is not. The footer ends the first text item, as the fork's is the last thing
    /// applied to a successful answer (src/mcp/tools.ts:3827); the notice is prepended, so their order in
    /// the code does not change the text. Last, Tessera's own step, not the fork's: a successful
    /// answer from a partial folder (`is_partial_index` on the open project, asked only for a successful answer,
    /// whatever `worktree_notice` says) gets `PARTIAL_INDEX_SIGN` as its own content item after the answer's, so
    /// JSON answers stay valid. Builder presence, the sync handle and captured capabilities come
    /// from typed context, not client-provided lookalike keys in the wire map. A CLI-chosen root
    /// (`cli_index_root`) replaces root selection and skips only the worktree notice: mismatch detection
    /// still runs on that root and the answer still receives the mismatch. The root is picked in the server's own
    /// data folder (`admit_call_root`) and opened in the call's data folder (`call_data_folder`): `cli_folder` on a
    /// CLI call, the server's own folder otherwise. The answer runs through `with_indexed_project`, which empties the
    /// open project's graph error slot when it returns.
    pub(super) fn answer_call(
        &self,
        call: &ToolCall,
        has_builder: bool,
        fresh_sync: Option<&dyn FreshSync>,
        cli_index_root: Option<&Path>,
        cli_folder: Option<&str>,
        answer: impl FnOnce(&IndexedProject, &Map<String, Value>, Option<&WorktreeIndexMismatch>) -> ToolResult,
    ) -> Result<ToolResult, String> {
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
        let handle = match call.projects.open_in(&root, call_data_folder(cli_index_root, cli_folder).as_deref()) {
            Ok(handle) => handle,
            Err(message) => return Ok(error_result(&format!("{message}{OPEN_FAILURE_GUIDANCE}"))),
        };
        let mismatch = detect_worktree_index_mismatch(&default_vcs(), &call.project_path, &root);
        // Even an empty trusted focus overwrites any client-provided internal key.
        let mut args = call.args.clone();
        args.insert(SESSION_FOCUS_ARG.into(), json!(call.focus));
        let answered = with_indexed_project(handle.as_ref(), |project| {
            let fresh = fresh_asked(&args).then(|| fresh_checkpoint(project, fresh_sync));
            let result = append_checkpoint_footer(answer(project, &args, mismatch.as_ref()), &args, fresh, || {
                read_checkpoint(ProjectHandle::root(project), &default_vcs(), || measure_pending(project))
            });
            let partial = !result.is_error && is_partial_index(project);
            (result, partial)
        });
        let Some((mut result, partial)) = answered else {
            return Err(format!("the project at {} is not an indexed project: the server's table was not given open_indexed_project", root.display()));
        };
        let notice = self.worktree_notice && cli_index_root.is_none();
        if let (true, false, Some(mismatch)) = (notice, result.is_error, &mismatch) {
            if let Some(first) = result.content.first_mut() {
                first.text = format!("{}\n\n{}", worktree_mismatch_notice(mismatch), first.text);
            }
        }
        Ok(append_partial_index_sign(result, partial))
    }
}
