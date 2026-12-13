//! Kotlin's error-recovering language extractor, matching `kotlinExtractor` in languages/kotlin.ts at 4fdda779.
//! It lives here to use `pre_parse`, whose Kotlin rewrites keep the grammar from dropping classes.

mod extract_kotlin_return_type;
mod interfaces;
mod kotlin_accessor_owner;
mod kotlin_binding_is_val;
mod kotlin_extractor;
mod kotlin_following_accessors;
mod kotlin_hooks;
mod kotlin_language;
mod kotlin_metadata;
mod kotlin_property_initializers;
mod kotlin_property_kind;
mod kotlin_property_name;
mod kotlin_receiver_type;
mod kotlin_resolve_body;
mod kotlin_signature;
mod kotlin_visibility;
mod visit_kotlin_fun_interface;
mod visit_kotlin_property;

pub use kotlin_extractor::KotlinExtractor;
