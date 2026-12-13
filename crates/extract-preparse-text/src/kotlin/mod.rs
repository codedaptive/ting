//! Kotlin's `preParse` (the fork's `languages/kotlin.ts`): four passes over the source's UTF-16 code units, each
//! keeping every offset, that let tree-sitter-kotlin 0.3.8 parse code written for newer Kotlin.

mod blank_kotlin_fun_interface;
mod blank_kotlin_qualified_receivers;
mod join_kotlin_split_constructors;
mod pre_parse_kotlin;
mod rewrite_newer_kotlin_syntax;
pub(crate) use blank_kotlin_fun_interface::blank_kotlin_fun_interface;
pub(crate) use blank_kotlin_qualified_receivers::blank_kotlin_qualified_receivers;
pub(crate) use join_kotlin_split_constructors::join_kotlin_split_constructors;
pub(crate) use pre_parse_kotlin::pre_parse_kotlin;
pub(crate) use rewrite_newer_kotlin_syntax::rewrite_newer_kotlin_syntax;
