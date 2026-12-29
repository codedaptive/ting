use std::fmt::Write;

use ::source_files::{hash_content, PROJECT_CONFIG_FILENAME};

pub fn commit_scope_digest_with_facts(rules: &str, mut scope_file: impl FnMut(&str) -> Option<Vec<u8>>) -> String {
    let mut framed = String::with_capacity(rules.len());
    for name in [PROJECT_CONFIG_FILENAME, ".gitignore"] {
        frame(&mut framed, name, scope_file(name).as_deref());
    }
    framed.push_str(rules);
    hash_content(&framed)
}

pub(super) fn frame(framed: &mut String, label: &str, bytes: Option<&[u8]>) {
    let _ = match bytes {
        Some(bytes) => match std::str::from_utf8(bytes) {
            Ok(text) => write!(framed, "{label}\0{}\0{text}", text.len()),
            Err(_) => {
                let _ = write!(framed, "{label}\0hex\0");
                bytes.iter().try_for_each(|byte| write!(framed, "{byte:02x}"))
            }
        },
        None => write!(framed, "{label}\0absent\0"),
    };
}
