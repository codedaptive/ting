use std::fmt::Write;
use std::path::Path;

use crate::Vcs;
use ::source_files::hash_content;

pub fn outside_inputs_digest(vcs: &dyn Vcs, repository: &Path) -> String {
    let Ok(rules) = vcs.ignore_rule_files(repository) else {
        return hash_content("outside\0unknown\0");
    };
    let mut framed = String::new();
    for rule in rules.iter().filter(|rule| !rule.starts_with(repository)) {
        let path = rule.to_string_lossy();
        let _ = write!(framed, "{}\0{path}\0", path.len());
        let _ = match std::fs::read(rule) {
            Ok(bytes) => {
                let _ = write!(framed, "{}\0", bytes.len());
                bytes.iter().try_for_each(|byte| write!(framed, "{byte:02x}"))
            }
            Err(_) => write!(framed, "absent\0"),
        };
    }
    hash_content(&framed)
}
