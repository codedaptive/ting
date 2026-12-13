//! `MEMBER_KINDS`: the callable kinds (fork orphans.ts `MEMBER_KINDS`, `CALLABLE_KINDS`).

/// The kinds the implementation rules apply to, and the kinds whose `main` or Go `init` is local rather than a
/// top-level entry point (the fork's two sets hold the same kinds).
pub const MEMBER_KINDS: [&str; 2] = ["method", "function"];
