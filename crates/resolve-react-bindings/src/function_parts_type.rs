//! `FunctionParts`: what `function_parts` answers (4fdda779 frameworks/react.ts:1649). Named
//! `function_parts_type.rs` because `function_parts.rs` holds the function of the same name.

/// A function's parameter list's inside and its body: a block's inside when `block`, else the expression.
#[derive(Debug, PartialEq)]
pub struct FunctionParts<'a> {
    pub params: &'a str,
    pub body: &'a str,
    pub block: bool,
}
