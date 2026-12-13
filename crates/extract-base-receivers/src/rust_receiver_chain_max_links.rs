//! The receiver-chain link limit shared by the Rust call names of the walker and of macro bodies.

/// The most links a Rust receiver chain keeps (kernel/src/rustlang.rs RECEIVER_CHAIN_MAX_LINKS); past it a method
/// keeps its bare name.
pub const RUST_RECEIVER_CHAIN_MAX_LINKS: usize = 16;
