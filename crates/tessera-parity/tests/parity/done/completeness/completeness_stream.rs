//! Where an answer's text completeness line belongs.
use super::DoneAnswer;

/// The lines that should hold the answer's completeness line, and the raw answer's line number just before the
/// first of them: stderr for a `--quiet` form, which writes only its entries on stdout (SPEC-ting-server rule
/// 45), else stdout. In lib.sh's capture stdout starts the file and stderr starts after its `--- stderr ---` line.
pub fn completeness_stream(answer: &DoneAnswer) -> (&[String], usize) {
    if answer.quiet {
        (&answer.stderr, answer.stdout.len() + 1)
    } else {
        (&answer.stdout, 0)
    }
}
