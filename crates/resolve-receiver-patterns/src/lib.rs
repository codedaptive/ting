//! Receiver patterns for reference resolution.

mod binds_name_itself;
mod cfml_receiver_matcher;
mod csharp_receiver_matcher;
mod dart_receiver_matcher;
mod enclosing_scope_start_line;
mod go_receiver_matcher;
mod js_receiver_matcher;
mod lua_receiver_matcher;
mod normalize_inferred_type_name;
mod objc_receiver_matcher;
mod pascal_local_receiver_reading;
mod pascal_pointee;
mod pascal_receiver_matcher;
mod php_receiver_matcher;
mod python_receiver_matcher;
mod ruby_receiver_matcher;
mod rust_receiver_matcher;
mod scannable;
mod swift_receiver_matcher;

pub use binds_name_itself::binds_name_itself;
pub use cfml_receiver_matcher::cfml_receiver_matcher;
pub use csharp_receiver_matcher::csharp_receiver_matcher;
pub use dart_receiver_matcher::dart_receiver_matcher;
pub use enclosing_scope_start_line::enclosing_scope_start_line;
pub use go_receiver_matcher::go_receiver_matcher;
pub use js_receiver_matcher::js_receiver_matcher;
pub use lua_receiver_matcher::lua_receiver_matcher;
pub use normalize_inferred_type_name::normalize_inferred_type_name;
pub use objc_receiver_matcher::objc_receiver_matcher;
pub use pascal_local_receiver_reading::pascal_local_receiver_reading;
pub use php_receiver_matcher::{TYPED, php_receiver_matcher};
pub use python_receiver_matcher::python_receiver_matcher;
pub use ruby_receiver_matcher::ruby_receiver_matcher;
pub use rust_receiver_matcher::rust_receiver_matcher;
pub use scannable::scannable;
pub use swift_receiver_matcher::swift_receiver_matcher;
