use tree_sitter::{ParseOptions, ParseState, Parser, Tree};

pub(crate) fn parse_until_stopped(
    parser: &mut Parser,
    source: &str,
    mut stop: impl FnMut() -> bool,
) -> Option<Tree> {
    let bytes = source.as_bytes();
    let mut read = |offset: usize, _| if offset < bytes.len() { &bytes[offset..] } else { &[][..] };
    let tree = parser.parse_with_options(
        &mut read,
        None,
        Some(ParseOptions::new().progress_callback(&mut |_: &ParseState| stop())),
    );
    if tree.is_none() {
        parser.reset();
    }
    tree
}
