//! `returns_routine_type`: whether a Pascal function's result is of a routine type.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_pascal_outline::{PascalMemo, is_routine};
use crate::routine_result_type::routine_result_type;
use resolve_pascal_routines::routine_type_verdict;

/// Whether `routine` is a method or function whose result type (see `routine_result_type`) is a routine type
/// (`function MakeHandler: TNotifyEvent`, see `routine_type_verdict`) (the fork's `returnsRoutineType`,
/// pascal-scope.ts:612-616).
pub fn returns_routine_type(routine: &Node, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> bool {
    is_routine(routine)
        && routine_result_type(routine).is_some_and(|written| routine_type_verdict(&written, 0, ctx, memo) == Some(true))
}
