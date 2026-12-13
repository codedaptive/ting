//! Recognise structural prompts and strip system envelopes.

mod cap_prompt_hook_injection;
mod extract_code_tokens;
mod has_structural_keyword;
mod is_agent_message;
mod is_cross_session_message;
mod is_task_notification;
mod prompt_hook_injection_max;
mod strip_system_reminders;
mod structural_stems;
mod structural_unsegmented;
mod structural_words;

pub use cap_prompt_hook_injection::cap_prompt_hook_injection;
pub use extract_code_tokens::extract_code_tokens;
pub use has_structural_keyword::has_structural_keyword;
pub use is_agent_message::is_agent_message;
pub use is_cross_session_message::is_cross_session_message;
pub use is_task_notification::is_task_notification;
pub use prompt_hook_injection_max::PROMPT_HOOK_INJECTION_MAX;
pub use strip_system_reminders::strip_system_reminders;
