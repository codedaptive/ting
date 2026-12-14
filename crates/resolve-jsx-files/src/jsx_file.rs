//! `JsxFile`: one file's lookups for the jsx-render pass, read once each (4fdda779 callback-synthesizer.ts:2590-2622,
//! 2698-2701).

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_config::ProjectConfig;
use ::resolve_base_model::types::ImportMapping;

use resolve_react_components::DeclaredComponent;

use crate::export_memo::ExportMemo;

/// The file being read and what the pass shares with it: the context, the run's one `ProjectConfig` and the
/// export memo. The file's import mappings and its own values under each name are read on first use.
pub struct JsxFile<'a> {
    pub ctx: &'a dyn ResolutionContext,
    pub cfg: &'a ProjectConfig,
    pub file: &'a str,
    pub exports: &'a ExportMemo,
    pub mappings: OnceCell<Vec<ImportMapping>>,
    pub own_values: RefCell<HashMap<String, Option<DeclaredComponent>>>,
}
