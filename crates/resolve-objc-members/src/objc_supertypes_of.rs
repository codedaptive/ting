//! `objc_supertypes_of`: the superclasses an Objective-C class declares.

use std::sync::OnceLock;

use regex::Regex;

use crate::objc_system_super::objc_system_super;
use resolve_base_model::context::ResolutionContext;
use shared_model::Language;
use shared_model::NodeKind;

/// The superclasses the project's Objective-C class nodes named `name` declare, each once, in node order (fork
/// `objcSupertypesOf`): read from the first line of each node's span that holds `@interface`, so an attribute macro on
/// a line of its own above it (KSCrash's `NS_SWIFT_NAME(…)`) is passed over. A class the project does not declare a
/// superclass for takes the UIKit / AppKit table's (`objc_system_super`).
pub fn objc_supertypes_of(name: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    static INTERFACE: OnceLock<Regex> = OnceLock::new();
    let interface = INTERFACE.get_or_init(|| {
        Regex::new(r"@interface\s+\w+\s*:\s*(\w+)").expect("the interface pattern is a valid regex")
    });
    let mut supers: Vec<String> = Vec::new();
    for decl in ctx.get_nodes_by_name(name) {
        if decl.kind != NodeKind::Class || decl.language != Language::Objc {
            continue;
        }
        let Some(text) = ctx.read_file(&decl.file_path) else {
            continue;
        };
        let first = (decl.start_line as usize).saturating_sub(1);
        let span = (decl.end_line as usize + 1).saturating_sub(decl.start_line as usize);
        let line = text
            .split('\n')
            .skip(first)
            .take(span)
            .find(|l| l.contains("@interface"))
            .unwrap_or("");
        if let Some(sup) = interface.captures(line).map(|c| c[1].to_string()) {
            if !supers.contains(&sup) {
                supers.push(sup);
            }
        }
    }
    if supers.is_empty() {
        if let Some(system) = objc_system_super(name) {
            supers.push(system.to_string());
        }
    }
    supers
}
