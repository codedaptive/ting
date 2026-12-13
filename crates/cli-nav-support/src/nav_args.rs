//! Parsed navigation command options and positional arguments.

use std::collections::HashMap;

/// Option keys use their long spelling; booleans are present with the value `true`.
#[derive(Default)]
pub struct NavArgs {
    pub options: HashMap<String, String>,
    pub positionals: Vec<String>,
}
