//! `type_parameters_in_scope`: the type parameters a declaration can name (4fdda779, type-parameters.ts:163-169).

use std::collections::HashSet;

use super::declared_type_parameters::declared_type_parameters;
use super::enclosing_declarations::enclosing_declarations;
use super::type_parameter_memo::TypeParameterMemo;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

/// The type parameters in scope at `node`: those every declaration spanning its first line declares, its own
/// included (`<T> T map(Class<T> type)`, `interface Repository<T>`, an enclosing class's).
pub fn type_parameters_in_scope(
    node: &Node,
    ctx: &dyn ResolutionContext,
    memo: &TypeParameterMemo,
) -> HashSet<String> {
    enclosing_declarations(&node.file_path, node.start_line, ctx)
        .iter()
        .flat_map(|declaration| {
            declared_type_parameters(declaration, ctx, memo)
                .keys()
                .cloned()
                .collect::<Vec<_>>()
        })
        .collect()
}
