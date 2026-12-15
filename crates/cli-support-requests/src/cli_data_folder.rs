//! The data folder a CLI command names to the machine server.

/// The CLI's raw `CCTING_DIR` as `env` gives it, None when unset: the data folder a command's request to the
/// machine server names (server spec rule 39). The one place the CLI reads it for its requests; the server
/// resolves the name per root.
pub fn cli_data_folder(env: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    env("CCTING_DIR")
}
