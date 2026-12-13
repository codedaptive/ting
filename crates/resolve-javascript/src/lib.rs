//! Javascript for reference resolution.

mod class_member_around;
mod extends_clause;
mod inherited_method;
mod is_import_binding;
mod is_js_built_in_dropped_call;
mod is_js_family;
mod is_js_super_call_language;
mod is_js_super_call_site;
mod is_react_hook;
mod js_built_ins;
mod js_words;
mod match_js_super_call;
mod own_method;
mod superclasses_of;
mod writes_class_before;

pub use is_js_built_in_dropped_call::is_js_built_in_dropped_call;
pub use is_react_hook::is_react_hook;
pub use js_built_ins::JS_BUILT_INS;
pub use is_import_binding::is_import_binding;
pub use is_js_family::is_js_family;
pub use is_js_super_call_site::is_js_super_call_site;
pub use match_js_super_call::match_js_super_call;
