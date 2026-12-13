//! Only the test process's inherited PATH is passed to tiny local children so they can find `sleep`;
//! clean_command clears the rest of the inherited environment.
pub fn guard_env() -> Vec<(String, String)> {
    vec![(
        "PATH".to_string(),
        std::env::var("PATH").unwrap_or_default(),
    )]
}
