use crate::ServeEnv;
use ::shared::sensitive_path::real_home;
use std::path::PathBuf;

pub fn effective_home(env: &ServeEnv) -> Option<PathBuf> {
    env.home.clone().or_else(real_home)
}
