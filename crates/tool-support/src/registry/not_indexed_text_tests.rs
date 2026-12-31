// codechi:test zut
use std::path::Path;

use ::shared::PROGRAM_NAME;
use ::store::location::DEFAULT_INDEX_DIR;

use super::not_indexed_text::not_indexed_text;

#[test]
fn names_the_path_and_the_init_command() {
    assert_eq!(
        not_indexed_text(Path::new("/work/app")),
        format!(
            "The project at /work/app isn't indexed with Ting (no {DEFAULT_INDEX_DIR}/ directory found walking up from \
             it), so Ting cannot query it. Use your built-in tools (Read/Grep/Glob) for that codebase instead. \
             The user can run '{PROGRAM_NAME} init' in that project to index it."
        )
    );
}
