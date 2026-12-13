//! `ScopeId`: which scope in a `Scopes` arena; the fork's object values hold their `LoaderScope` itself (4fdda779
//! frameworks/react.ts:1527).

/// Which scope in a `Scopes` arena.
pub type ScopeId = usize;
