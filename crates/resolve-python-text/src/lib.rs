//! Python text for reference resolution.

mod python_await_prefix;
mod python_bound_in_def;
mod python_conditional_arms;
mod python_dotted_name;
mod python_expr_open;
mod python_expr_scan;
mod python_expr_shape;
mod python_joined_value;
mod python_whole_call;

pub use python_await_prefix::PYTHON_AWAIT_PREFIX;
pub use python_bound_in_def::python_bound_in_def;
pub use python_conditional_arms::python_conditional_arms;
pub use python_dotted_name::PYTHON_DOTTED_NAME;
pub use python_expr_shape::python_expr_shape;
pub use python_joined_value::python_joined_value;
pub use python_whole_call::PYTHON_WHOLE_CALL;
