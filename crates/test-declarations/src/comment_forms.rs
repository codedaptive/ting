#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommentForms {
    pub line: &'static [&'static str],
    pub blocks: &'static [(&'static str, &'static str)],
}
