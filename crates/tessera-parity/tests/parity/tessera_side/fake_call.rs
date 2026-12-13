//! One call the fake TESSERA_BIN saw.
#[derive(Debug, Clone, PartialEq)]
pub struct FakeCall {
    pub cwd: String,
    pub home: String,
    /// CCTING_STATE_DIR as the call saw it, `<unset>` when it was not set.
    pub state: String,
    /// CCTING_PROJECT_IDLE_TIMEOUT_MS as the call saw it, `<unset>` when it was not set.
    pub idle: String,
    /// CCTING_BUILDER_COLD_BUILD_DELAY_MS as the call saw it, `<unset>` when it was not set.
    pub delay: String,
    /// CCTING_BUILDER_EXIT_GRACE_MS as the call saw it, `<unset>` when it was not set.
    pub grace: String,
    /// XDG_CONFIG_HOME as the call saw it, `<unset>` when it was not set.
    pub xdg: String,
    /// CODETEAM_SESSION as the call saw it, `<unset>` when it was not set.
    pub session: String,
    /// CCTING_TOKENS_SAVED as the call saw it, `<unset>` when it was not set.
    pub tokens: String,
    pub args: Vec<String>,
}
