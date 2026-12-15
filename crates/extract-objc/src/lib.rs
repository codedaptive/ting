//! Objective-C declaration and message hooks for the shared native tree-sitter walker (the fork's
//! `src/extraction/languages/objc.ts`, and the `message_expression` branch of `tree-sitter.ts` `extractCall`).

mod extract_message_call;
mod objc_extractor;
mod objc_hooks;
mod objc_language;
mod objc_metadata;
mod objc_resolve_body;
mod visit_class_implementation;
pub use objc_extractor::ObjcExtractor;

use crate::names::objc_message_selector;

mod names;
