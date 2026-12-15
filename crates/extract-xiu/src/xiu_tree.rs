//! `xiu_tree`: the parse tree the Xiu reads walk, for Rust and Python content only.

use ::shared_model::Language;
use ::tree_sitter::{Parser, Tree};

/// The tree of `content` parsed as UTF-8 with the kernel's Rust or Python grammar, for `Language::Rust` and
/// `Language::Python`; no pre-parse pass, since the indexer's pre-parse leaves Rust and Python text unchanged. `None` for
/// any other language, or when the grammar does not load or the parser gives no tree.
pub fn xiu_tree(content: &str, language: Language) -> Option<Tree> {
    let grammar = match language {
        Language::Rust => ::kernel::langs::grammar_for("rust")?,
        Language::Python => ::kernel::langs::grammar_for("python")?,
        _ => return None,
    };
    let mut parser = Parser::new();
    parser.set_language(&grammar).ok()?;
    parser.parse(content, None)
}
