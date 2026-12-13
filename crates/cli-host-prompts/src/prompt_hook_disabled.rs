//! `prompt_hook_disabled`: the prompt hook's kill switch.

/// True when the environment switches the hook off: `CCTING_NO_PROMPT_HOOK` is `1` or `CCTING_PROMPT_HOOK` is
/// `0`. `env` looks up an environment variable by name.
pub(super) fn prompt_hook_disabled(env: &dyn Fn(&str) -> Option<String>) -> bool {
    // A user disables the hook without editing settings.json (CI, low-power machines, preference).
    env("CCTING_NO_PROMPT_HOOK").as_deref() == Some("1") || env("CCTING_PROMPT_HOOK").as_deref() == Some("0")
}
