//! Grammar and declaration mappings. Optional hooks live in focused traits so configurations need only mappings.

use crate::{LanguageHooks, MetadataHooks, WalkerOptions};
use ::shared_model::Language;

pub trait LanguageExtractor {
    fn grammar(&self) -> ::tree_sitter::Language;
    fn language(&self) -> Language;
    fn function_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn class_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn method_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn interface_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn struct_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn union_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn enum_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn field_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn property_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn instantiation_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn package_types(&self) -> &'static [&'static str] {
        &[]
    }
    fn name_field(&self) -> &'static str {
        "name"
    }
    fn body_field(&self) -> &'static str {
        "body"
    }
    fn params_field(&self) -> &'static str {
        "parameters"
    }
    fn return_field(&self) -> &'static str {
        "return_type"
    }
    fn options(&self) -> WalkerOptions {
        WalkerOptions::default()
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        &()
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        &()
    }
}
