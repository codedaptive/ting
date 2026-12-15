//! `PromptHookCliCommand`: the `prompt-hook` command answered in the machine server (server spec rule 39).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;

use ::cli_support_terminal::GlyphChoice;
use ::tool_protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};

use cli_hook_api::FrontloadProbes;
use cli_hook_api::HookEngine;
use cli_host_prompts::hook_plan;
use cli_host_prompts::PlanMemo;
use cli_host_injection::run_prompt_hook;
use tool_protocol::Projects;

type Probes = dyn Fn(Option<PathBuf>, Option<String>) -> Box<dyn FrontloadProbes> + Send + Sync;
type Engine = for<'a> fn(&'a dyn Projects, Option<&'a str>) -> Box<dyn HookEngine<search_api::SegmentMatch> + 'a>;

/// The `prompt-hook` command's `CliCommand`, registered under `prompt-hook`. `memo` holds the last plan
/// `own_index_root` made, with the request it was made for, and `answer` takes it when the kept plan's request
/// matches this one (launch dir, stdin, folder, HOME); otherwise `answer` plans again from the files as they are then.
/// A plan that panics keeps nothing and leaves any earlier kept plan in place. It is a field, not a static, so each
/// registry (and each test's command) has its own slot.
pub struct PromptHookCliCommand {
    memo: PlanMemo,
    probes: Box<Probes>,
    engine: Engine,
}

impl CliCommand for PromptHookCliCommand {
    /// What the hook writes for the payload in the request's `stdin` (none: an empty payload), launched in the
    /// request's `launch_dir` (`run_prompt_hook`): its front-load plan probes the indexes in the request's data folder
    /// (`folder`) from there, refusing to scan the request's `HOME` when it is non-empty, and opens the one it explores
    /// in that folder through the server's table; its rebuild warning reads that folder's lock. The plan
    /// `own_index_root` kept for the same request is used, once, instead of planning again from the files then. The
    /// hook's output on stdout, which is all the CLI prints; its rebuild warning on stderr, which the CLI drops (the
    /// CLI writes nothing on stderr); always exit 0. A `glyphs` value that is not a glyph choice is an empty answer,
    /// exit 0: the hook never breaks the user's prompt.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        self.answer_with(call, (self.probes)(request_home(call.request), call.request.folder.clone()).as_ref())
    }

    /// True: the hook's front-load plan picks the index from the payload, as it does in the fork, so the server
    /// picks no root for it and takes `own_index_root`'s.
    fn picks_its_own_index(&self) -> bool {
        true
    }

    /// The root the hook's front-load plan explores for the payload in the request's `stdin`, launched in its
    /// `launch_dir` and probing the request's data folder as `answer` does (`hook_plan`). The plan is kept for
    /// `answer` to use, once, when it answers the same request. None for a payload that does not parse, a prompt the
    /// gate leaves alone, or no single indexed project in reach. A panic in the plan is caught here and is None too
    /// (no root, nothing held, no plan kept; a plan kept earlier stays).
    fn own_index_root(&self, request: &CliCommandRequest) -> Option<PathBuf> {
        self.own_index_root_with(request, (self.probes)(request_home(request), request.folder.clone()).as_ref())
    }
}

impl PromptHookCliCommand {
    /// Give this registry its own plan slot and the factories for each request's folder.
    pub fn new(
        probes: impl Fn(Option<PathBuf>, Option<String>) -> Box<dyn FrontloadProbes> + Send + Sync + 'static,
        engine: Engine,
    ) -> Self {
        Self { memo: PlanMemo::default(), probes: Box::new(probes), engine }
    }

    /// `own_index_root` with the plan probing through `probes`.
    fn own_index_root_with(&self, request: &CliCommandRequest, probes: &dyn FrontloadProbes) -> Option<PathBuf> {
        let raw = request.stdin.as_deref().unwrap_or_default().as_bytes();
        let planned = catch_unwind(AssertUnwindSafe(|| hook_plan(&request.launch_dir, raw, probes))).ok()?;
        let root = planned.as_ref().and_then(|(_, plan)| plan.explore_root.clone());
        self.memo.keep(request, request_home(request), planned);
        root
    }

    /// `answer` with the plan probing through `probes`: the kept plan when it was made for this request (taken, so
    /// it serves one answer), else a plan made here.
    fn answer_with(&self, call: &CliCommandCall<'_>, probes: &dyn FrontloadProbes) -> CliCommandAnswer {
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
            (self.engine)(call.projects.as_ref(), request.folder.as_deref()).as_ref(),
            &choice.glyphs(),
            &mut out,
            &mut err,
        );
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code: 0,
        }
    }
}

/// The home directory the hook refuses to scan: the request's `HOME` when it is non-empty.
fn request_home(request: &CliCommandRequest) -> Option<PathBuf> {
    request.env.get("HOME").filter(|home| !home.is_empty()).map(PathBuf::from)
}
