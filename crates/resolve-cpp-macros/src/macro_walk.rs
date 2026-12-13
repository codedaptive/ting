//! `MacroWalk`: the state of one preprocessor walk of a C or C++ translation unit.

use std::collections::{HashMap, HashSet};

use crate::cpp_macro_memo::CppMacroMemo;
use crate::macro_walk_definition::MacroWalkDefinition;
use crate::macro_walk_visit::MacroWalkVisit;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::Language;

/// One walk following the `watched` macro alone (fork `walkTranslationUnit` in its watched mode,
/// cpp-macro-visibility.ts:284-405). `version` counts every change a later directive could observe (a definition,
/// a `#pragma once`, the function-like macro names), so a visit that changed nothing and is entered again the same
/// way at the same version is skipped (`visits`); `cuts` holds the files the recursion stack cut, which must still be
/// on the stack for such a repeat to hold. `budget` counts the directive events left; past it, `cutoff` is the
/// root-file line from which nothing is known. `events` is the watched macro's timeline.
pub(crate) struct MacroWalk<'a> {
    pub(crate) memo: &'a CppMacroMemo,
    pub(crate) ctx: &'a dyn ResolutionContext,
    pub(crate) imports: &'a JsImportResolver,
    pub(crate) language: Language,
    pub(crate) watched: &'a str,
    pub(crate) definitions: HashMap<String, MacroWalkDefinition>,
    pub(crate) scanning: HashSet<String>,
    pub(crate) macro_names: HashSet<String>,
    pub(crate) once: HashMap<String, Option<bool>>,
    pub(crate) version: u64,
    pub(crate) cuts: Vec<String>,
    pub(crate) visits: HashMap<String, MacroWalkVisit>,
    pub(crate) budget: i64,
    pub(crate) cutoff: Option<u32>,
    pub(crate) events: Vec<(u32, Option<bool>)>,
}
