//! Recognize function values and binding scopes in each grammar.

#[macro_use]
extern crate kernel;

mod binding_names;
mod candidate_values;
mod capture_mode;
mod fn_ref_rule;
mod fn_ref_spec;
mod function_ref_spec;
mod go_local_binding;
mod go_ref_scope;
mod normalize_fn_value;
mod normalize_member_ref;
mod normalize_php_ref;
mod normalize_ruby_ref;
mod normalize_special;
mod value_refs_enabled;
pub use binding_names::binding_names;
pub use candidate_values::candidate_values;
pub use capture_mode::CaptureMode;
pub use fn_ref_rule::fn_ref_rule;
pub use fn_ref_spec::FnRefSpec;
pub use function_ref_spec::function_ref_spec;
pub(crate) use go_local_binding::go_local_binding;
pub use go_ref_scope::go_ref_scope;
pub use normalize_fn_value::normalize_fn_value;
pub(crate) use normalize_member_ref::normalize_member_ref;
pub(crate) use normalize_php_ref::normalize_php_ref;
pub(crate) use normalize_ruby_ref::normalize_ruby_ref;
pub(crate) use normalize_special::normalize_special;
pub use value_refs_enabled::value_refs_enabled;
