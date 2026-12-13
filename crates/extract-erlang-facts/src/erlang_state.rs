//! The module-level facts read by Erlang hooks; syntax nodes never escape their tree's lifetime.

use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct ErlangState {
    pub exports: HashSet<String>,
    pub export_all: bool,
    pub last_function: Option<(String, usize, usize)>,
    pub server_macros: HashMap<String, String>,
}
