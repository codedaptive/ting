//! `NodeKind`: the kinds of node in the graph (CodeGraph's `NODE_KINDS`).
//!
//! The ORDER is part of the parsing kernel's wire contract (kinds cross as indexes): append, never reorder.
//! `tests/wire.rs` checks it against the kernel's own table.

string_enum! {
    /// What a node is: a file, a class, a function, an enum member, and so on.
    pub enum NodeKind {
        File => "file",
        Module => "module",
        Class => "class",
        Struct => "struct",
        Interface => "interface",
        Trait => "trait",
        Protocol => "protocol",
        Function => "function",
        Method => "method",
        Property => "property",
        Field => "field",
        Variable => "variable",
        Constant => "constant",
        Enum => "enum",
        EnumMember => "enum_member",
        TypeAlias => "type_alias",
        Namespace => "namespace",
        Parameter => "parameter",
        Import => "import",
        Export => "export",
        Route => "route",
        Component => "component",
        Union => "union",
    }
}
