use ::shared::Language;

use super::{
    go_reads::go_reads, js_reads::js_reads, python_reads::python_reads, rust_reads::rust_reads,
    swift_reads::swift_reads,
};

pub fn reads_env(text: &str, language: Language) -> Option<bool> {
    use Language::*;

    Some(match language {
        Rust => rust_reads(text),
        Python => python_reads(text),
        Go => go_reads(text),
        Javascript | Typescript | Jsx | Tsx => js_reads(text),
        Swift => swift_reads(text),
        _ => return None,
    })
}
