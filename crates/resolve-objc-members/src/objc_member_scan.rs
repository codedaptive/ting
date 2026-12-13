//! `ObjcMemberScan`: the state of one file's Objective-C member scan.

use std::collections::HashMap;
use crate::objc_class_members::ObjcClassMembers;

/// The fork's scan state (name-matcher.ts:8506-8522): the tables so far, the class being read and how. Read and
/// written line by line by `objc_scan_line` and the step functions it calls.
#[derive(Debug, Default)]
pub(crate) struct ObjcMemberScan {
    pub(crate) tables: HashMap<String, ObjcClassMembers>,
    /// The class being read; `None` outside any `@interface` / `@implementation`.
    pub(crate) class: Option<String>,
    pub(crate) in_interface: bool,
    /// `Some("")` for a class extension `@interface Name ()`, `Some(name)` for a category.
    pub(crate) category: Option<String>,
    pub(crate) state: ObjcScanState,
    /// The head's unclosed `<` and `(`.
    pub(crate) open: i64,
    /// How many braces deep the ivar block is.
    pub(crate) depth: i64,
    /// A `@property` declaration read so far, until its `;`.
    pub(crate) property: Option<String>,
}

/// Where a class declaration is (fork name-matcher.ts:8514-8518): its head until the first code after it, its ivar
/// block, or past both.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(crate) enum ObjcScanState {
    Head,
    Ivars,
    #[default]
    Body,
}
