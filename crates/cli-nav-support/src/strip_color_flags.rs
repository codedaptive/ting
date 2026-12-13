//! Position-independent colour switches are consumed before command parsing.

/// Removes every exact colour switch, including switches after `--`, so command parsing accepts them.
/// `glyphs_for_terminal` reads the unmodified process argv independently of these dispatch args
/// (fork `src/bin/codegraph.ts:179-182` at `4fdda779`).
pub fn strip_color_flags(args: Vec<String>) -> Vec<String> {
    args.into_iter()
        .filter(|arg| arg != "--color" && arg != "--no-color")
        .collect()
}
