//! The hidden `prompt-hook` command (fork `codegraph.ts` :1694 at `4fdda779`): Claude Code's `UserPromptSubmit`
//! hook, which front-loads Ting context for a prompt about indexed code. Hidden from the command list, as in
//! the fork.
//!
//! It has the fork's two tiers: a structural keyword, or a code-shaped token the index holds, gets the explore answer
//! (HIGH); any other prompt whose prose words match indexed symbol-name segments gets a list of those symbols
//! (MEDIUM, `getSegmentMatches`), once a read finds the segment vocab non-empty. The CLI side
//! (`prompt_hook_command`, `forward_prompt_hook`) keeps the kill switch, forwards the payload and prints only the
//! answer's stdout; the machine server computes the answer (`PromptHookCliCommand`): the root the hook's plan picks
//! (`hook_plan`, asked through `own_index_root`) is held as any command's root is (in the request's data folder), and the index is read through the server's
//! open-project table, so no command opens an index itself (spec rule 39). The hook writes nothing to the index itself; the builder holds
//! the root it picks as any command's (rule 39; in the request's data folder), so, on its first open of an index no job has finished, the
//! sync rule 56 owes queues (spec :241). On
//! an index whose vocab is empty it stays silent, where the fork heals the vocab (`healSegmentVocabIfEmpty`): no
//! command writes the index itself (spec rule 40); the builder's sync fills it.
//!
//! Not ported from the fork's hook:
//! - the gate telemetry counters (`recordUsage('cli_command', 'prompt-hook-gate-…')`);
//! - `isStructuralPrompt`, which the hook does not call.
//!
//! The fork returns at once when stdin is a terminal (`codegraph.ts` :1701). That check is the caller's: it passes
//! an empty reader then, which ends the hook silently.

mod context_nudge;
mod forward_prompt_hook;
mod front_load;
mod frontload;
mod gate;
mod hook_answer;
mod hook_engine;
mod hook_index;
mod hook_plan;
mod indexed_hook_index;
mod other_projects;
mod payload_text;
mod plan_memo;
mod planned;
mod prompt_hook_cli_command;
mod prompt_hook_command;
mod prompt_hook_disabled;
mod prompt_hook_help;
mod prompt_text;
mod run_prompt_hook;
mod segment_context;
mod served_hook_engine;
mod stale_index_mark;
mod structural_context;
pub use prompt_hook_cli_command::PromptHookCliCommand;
pub use prompt_hook_command::prompt_hook_command;

#[cfg(test)]
mod context_nudge_tests;
#[cfg(test)]
mod forward_prompt_hook_tests;
#[cfg(test)]
mod hook_plan_tests;
#[cfg(test)]
mod front_load_tests;
#[cfg(test)]
mod indexed_hook_index_tests;
#[cfg(test)]
mod other_projects_tests;
#[cfg(test)]
mod payload_text_tests;
#[cfg(test)]
mod plan_memo_tests;
#[cfg(test)]
mod prompt_hook_cli_command_tests;
#[cfg(test)]
mod prompt_hook_command_tests;
#[cfg(test)]
mod prompt_hook_disabled_tests;
#[cfg(test)]
mod prompt_hook_help_tests;
#[cfg(test)]
mod run_prompt_hook_tests;
#[cfg(test)]
mod segment_context_tests;
#[cfg(test)]
mod served_hook_engine_tests;
#[cfg(test)]
mod structural_context_tests;
