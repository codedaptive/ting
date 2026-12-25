use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::Arc;

use ::cli_support::GlyphChoice;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};

use super::frontload::{FrontloadProbes, StoreProbes};
use super::hook_plan::hook_plan;
use super::plan_memo::PlanMemo;
use super::run_prompt_hook::run_prompt_hook;
use super::served_hook_engine::ServedHookEngine;

#[derive(Default)]
pub struct PromptHookCliCommand {
    memo: PlanMemo,
}

impl CliCommand for PromptHookCliCommand {
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        self.answer_with(call, &store_probes(call.request, &call.projects))
    }

    fn picks_its_own_index(&self) -> bool {
        true
    }

    fn own_index_root(&self, request: &CliCommandRequest, projects: &Arc<OpenProjects>) -> Option<PathBuf> {
        self.own_index_root_with(request, &store_probes(request, projects))
    }
}

impl PromptHookCliCommand {
    pub(super) fn own_index_root_with(&self, request: &CliCommandRequest, probes: &dyn FrontloadProbes) -> Option<PathBuf> {
        let raw = request.stdin.as_deref().unwrap_or_default().as_bytes();
        let planned = catch_unwind(AssertUnwindSafe(|| hook_plan(&request.launch_dir, raw, probes))).ok()?;
        let root = planned.as_ref().and_then(|(_, plan)| plan.explore_root.clone());
        self.memo.keep(request, request_home(request), planned);
        root
    }

    pub(super) fn answer_with(&self, call: &CliCommandCall<'_>, probes: &dyn FrontloadProbes) -> CliCommandAnswer {
        let request = call.request;
        let planned = self.memo.take(request, request_home(request));
        let Ok(choice) = serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) else {
            return CliCommandAnswer::default();
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        run_prompt_hook(
            &request.launch_dir,
            &mut request.stdin.as_deref().unwrap_or_default().as_bytes(),
            planned,
            probes,
            &ServedHookEngine { projects: &call.projects, folder: request.folder.as_deref() },
            &choice.glyphs(),
            &mut out,
            &mut err,
        );
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            ..Default::default()
        }
    }
}

fn store_probes(request: &CliCommandRequest, projects: &Arc<OpenProjects>) -> StoreProbes {
    let projects = projects.clone();
    StoreProbes {
        home: request_home(request),
        folder: request.folder.clone(),
        built: Arc::new(move |dir, folder| projects.index_built_in(dir, folder)),
    }
}

fn request_home(request: &CliCommandRequest) -> Option<PathBuf> {
    request.env.get("HOME").filter(|home| !home.is_empty()).map(PathBuf::from)
}
