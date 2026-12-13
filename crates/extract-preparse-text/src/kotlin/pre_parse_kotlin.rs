//! `pre_parse_kotlin`: the fork's `preParseKotlin` (`languages/kotlin.ts`), Kotlin's `preParse`.

use super::blank_kotlin_fun_interface;
use super::blank_kotlin_qualified_receivers;
use super::join_kotlin_split_constructors;
use super::rewrite_newer_kotlin_syntax;

/// The text tree-sitter-kotlin parses for `units`: `fun interface` declarations, qualified function-type receivers,
/// primary constructors split from their class line, and syntax newer than the grammar, rewritten in the fork's
/// order, each pass keeping every UTF-16 offset.
pub fn pre_parse_kotlin(units: &[u16]) -> Vec<u16> {
    rewrite_newer_kotlin_syntax(&join_kotlin_split_constructors(&blank_kotlin_qualified_receivers(
        &blank_kotlin_fun_interface(units),
    )))
}
