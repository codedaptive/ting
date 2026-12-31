use super::{scan_path_loads::scan_path_loads, ColdResolveFailed};
use crate::rust::cargo::{
    cargo_workspace_crate_map, rust_crate_graph_of, rust_dependency_crates, rust_project_crates,
    RustCrateGraph,
};
use crate::rust::modules::{rust_files_in, RustPathDecl};
use crate::rust::{RustCx, RustMemo};
use ::resolve_base::context::{ColdContext, ResolutionContext};
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};
pub(super) struct SharedRustProject {
    pub(super) crate_map: Arc<Vec<(String, String)>>,
    pub(super) graph: Arc<RustCrateGraph>,
    pub(super) project_crates: Arc<BTreeSet<String>>,
    pub(super) dependency_crates: Arc<BTreeSet<String>>,
    pub(super) files_by_dir: Arc<HashMap<String, Arc<Vec<String>>>>,
    pub(super) path_loads: Arc<HashMap<String, Vec<RustPathDecl>>>,
}

impl SharedRustProject {
    pub(super) fn build(
        ctx: &ColdContext,
        workers: usize,
    ) -> Result<Option<Self>, ColdResolveFailed> {
        let all_files = ctx.get_all_files();
        let rs_files: Vec<String> = all_files
            .into_iter()
            .filter(|f| f.ends_with(".rs"))
            .collect();
        if rs_files.is_empty() {
            return Ok(None);
        }
        let seed_memo = RustMemo::default();
        let seed_cx = RustCx {
            ctx,
            memo: &seed_memo,
        };
        let crate_map = cargo_workspace_crate_map(seed_cx);
        let graph = rust_crate_graph_of(seed_cx);
        let project_crates = rust_project_crates(seed_cx);
        let dependency_crates = rust_dependency_crates(seed_cx);
        let _ = rust_files_in("", seed_cx);
        let files_by_dir = seed_memo
            .files_by_dir
            .get("")
            .unwrap_or_else(|| Arc::new(HashMap::new()));
        let mut project = Self {
            crate_map,
            graph,
            project_crates,
            dependency_crates,
            files_by_dir,
            path_loads: Arc::default(),
        };
        project.path_loads = Arc::new(scan_path_loads(ctx, &rs_files, workers, &project)?);
        Ok(Some(project))
    }
}
