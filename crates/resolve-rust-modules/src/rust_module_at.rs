//! `rust_module_at`: the module an offset of a Rust file is written in.

use resolve_rust_roots::rust_file_module;
use resolve_rust_layout::rust_join;
use resolve_rust_roots::RustModule;
use resolve_rust_uses::rust_block_at;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;

/// The module the text at `offset` of `file_path` is written in (the fork's `rustModuleAt`): the file's, or the inline
/// `mod` around it, whose directory adds each enclosing inline module's name.
pub fn rust_module_at(file_path: &str, offset: usize, cx: RustCx) -> RustModule {
    let own = rust_file_module(file_path, cx);
    let uses = rust_uses_of(file_path, cx);
    let Some(block) = rust_block_at(&uses.blocks, offset) else {
        return own;
    };
    let mut names = Vec::new();
    let mut b = Some(block);
    while let Some(i) = b {
        names.push(uses.blocks[i].name.as_str());
        b = uses.blocks[i].parent;
    }
    let dir = names.iter().rev().fold(own.dir, |dir, name| rust_join(&dir, name));
    RustModule { file: file_path.to_string(), dir, block: Some(block), root: false, alt: None }
}
