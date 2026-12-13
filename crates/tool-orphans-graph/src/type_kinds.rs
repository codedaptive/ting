//! `TYPE_KINDS`: the kinds that are a type (fork orphans.ts `TYPE_KINDS`).

/// Kinds that are a type: the containing-type, Swift-grouping and conformance-target kinds.
pub const TYPE_KINDS: [&str; 7] = ["class", "struct", "enum", "protocol", "interface", "trait", "union"];
