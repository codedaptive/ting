//! `PROMPT_HOOK_INJECTION_MAX`: how much explore text the prompt hook injects.

/// Most UTF-16 units of explore text the prompt hook injects before it truncates (fork `PROMPT_HOOK_INJECTION_MAX`).
/// It stays under `CLAUDE_CODE_INLINE_HOOK_OUTPUT_LIMIT` so the host delivers the payload inline; the ~1,000 units
/// left over hold the `<ccting_context>` wrapper and the `projectPath` nudge lines added after the cap.
pub const PROMPT_HOOK_INJECTION_MAX: usize = 9_000;
