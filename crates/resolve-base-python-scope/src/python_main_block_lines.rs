//! The lines of a Python file's `if __name__ == "__main__":` block.

use std::collections::HashSet;
use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_model::context::ResolutionContext;

use super::python_member_lines;

/// The fork's `PYTHON_MAIN_GUARD` (name-matcher.ts:1232),
/// `^if\s+(?:__name__\s*==\s*(['"])__main__\1|(['"])__main__\2\s*==\s*__name__)\s*:`. Rust's regex has no
/// backreferences, so each quoted `__main__` is spelled out with its two quote forms; it matches the same lines.
static PYTHON_MAIN_GUARD: LazyLock<Option<Regex>> = LazyLock::new(|| {
    let main = r#"(?:'__main__'|"__main__")"#;
    Regex::new(&format!(
        r"^if\s+(?:__name__\s*==\s*{main}|{main}\s*==\s*__name__)\s*:"
    ))
    .ok()
});

/// The 0-based indexes of the lines inside a top-level `if __name__ == "__main__":` block of `file_path` (either
/// operand order, either quote), comments blanked: script code, not module state (fork `pythonMainBlockLines`,
/// name-matcher.ts:1233-1246). The guard line itself counts only when a statement follows its `:`; the block is
/// every line after it up to the next line that starts with a non-space character (blank lines included).
pub fn python_main_block_lines(
    file_path: &str,
    ctx: &dyn ResolutionContext,
) -> HashSet<usize> {
    let lines = python_member_lines(file_path, ctx);
    let mut inside = HashSet::new();
    let Some(guard) = PYTHON_MAIN_GUARD.as_ref() else {
        return inside;
    };
    for (i, line) in lines.iter().enumerate() {
        let Some(head) = guard.find(line) else {
            continue;
        };
        if !line[head.end()..].trim().is_empty() {
            inside.insert(i);
        }
        let indented = |l: &String| l.chars().next().is_none_or(char::is_whitespace);
        inside.extend((i + 1..lines.len()).take_while(|&j| indented(&lines[j])));
    }
    inside
}
