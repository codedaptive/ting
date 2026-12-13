//! What the lexer reads (4fdda779 jsx-code.ts:28-32).

/// Code, a template's text, an element's opening tag (its attributes), or its children (JSX text, tags and `{…}`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Code,
    Template,
    Tag,
    Children,
}
