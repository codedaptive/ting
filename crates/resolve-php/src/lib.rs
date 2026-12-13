//! Php for reference resolution.

mod is_php_method_in_scope;
mod is_php_type_kind;
mod php_ancestor_method;
mod php_ancestry;
mod php_ancestry_type;
mod php_facade_method;
mod php_file_names_class;
mod php_file_scope;
mod php_file_scope_type;
mod php_model_factory_local_type;
mod php_own_method;
mod php_receiver_reaches;
mod php_self_receiver;
mod php_self_via;
mod php_supertype_qns;
mod php_type_method;
mod php_type_qn;
mod php_typed_receiver;
mod php_unnamed_class_method;

pub use is_php_method_in_scope::is_php_method_in_scope;
pub use php_ancestor_method::php_ancestor_method;
pub use php_facade_method::php_facade_method;
pub use php_file_names_class::php_file_names_class;
pub use php_receiver_reaches::php_receiver_reaches;
pub use php_self_receiver::php_self_receiver;
pub use php_self_via::PhpSelfVia;
pub use php_type_method::php_type_method;
pub use php_type_qn::php_type_qn;
pub use php_typed_receiver::php_typed_receiver;
pub use php_unnamed_class_method::php_unnamed_class_method;
