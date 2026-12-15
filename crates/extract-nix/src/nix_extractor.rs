//! Nix needs no per-file hook state: every hook reads only its own syntax node and the context.

#[derive(Default)]
pub struct NixExtractor;
