use ::server_core::serve_env::{DAEMON_INTERNAL_ENV, LOGIN_SERVICE_ENV};
use std::path::Path;

pub(crate) fn service_env(state_dir: &Path) -> Vec<(String, String)> {
    vec![
        (DAEMON_INTERNAL_ENV.to_owned(), "1".to_owned()),
        (LOGIN_SERVICE_ENV.to_owned(), "1".to_owned()),
        ("CCTING_STATE_DIR".to_owned(), state_dir.display().to_string()),
    ]
}
