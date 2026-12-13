//! Framework swift objc for reference resolution.

mod declaration_source_window;
mod detect_swift_objc;
mod is_objc_exposed;
mod objc_candidates;
mod resolve_objc_call_to_swift;
mod resolve_swift_call_to_objc;
mod resolve_swift_objc;
mod swift_base_names_for_objc_selector;
mod swift_objc_framework;

pub use swift_objc_framework::SwiftObjcFramework;
