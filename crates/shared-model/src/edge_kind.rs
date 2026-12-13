//! `EdgeKind`: the kinds of relationship between two nodes (CodeGraph's `EDGE_KINDS`).
//!
//! The ORDER is part of the parsing kernel's wire contract (kinds cross as indexes): append, never reorder.
//! `tests/wire.rs` checks it against the kernel's own table.

string_enum! {
    /// How one node relates to another.
    pub enum EdgeKind {
        /// Parent contains child (file to class, class to method).
        Contains => "contains",
        /// A function or method calls another.
        Calls => "calls",
        /// A file imports from another.
        Imports => "imports",
        /// A file exports a symbol.
        Exports => "exports",
        /// A class or interface extends another.
        Extends => "extends",
        /// A class implements an interface.
        Implements => "implements",
        /// A generic reference to another symbol.
        References => "references",
        /// A variable or parameter has a type.
        TypeOf => "type_of",
        /// A function returns a type.
        Returns => "returns",
        /// Creates an instance of a class.
        Instantiates => "instantiates",
        /// A method overrides a parent method.
        Overrides => "overrides",
        /// A decorator is applied to a symbol.
        Decorates => "decorates",
        /// Navigates to a screen or route (Expo Router `router.push('/x')`).
        Navigates => "navigates",
    }
}
