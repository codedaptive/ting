/// C's mappings and hooks are stateless; each file gets its own walker context.
#[derive(Default)]
pub struct CExtractor;

/// C++'s mappings and hooks are stateless; each file gets its own walker context.
#[derive(Default)]
pub struct CppExtractor;
