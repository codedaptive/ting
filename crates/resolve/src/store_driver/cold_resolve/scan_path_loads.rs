use super::{join_workers::join_workers, ColdResolveFailed, SharedRustProject};
use crate::rust::{
    modules::{rust_path_decls_in, RustPathDecl},
    RustCx, RustMemo,
};
use ::resolve_base::context::ColdContext;
use std::{
    collections::HashMap,
    sync::atomic::{AtomicUsize, Ordering},
};
const STRIDE: usize = 128;
pub(super) fn scan_path_loads(
    ctx: &ColdContext,
    files: &[String],
    workers: usize,
    project: &SharedRustProject,
) -> Result<HashMap<String, Vec<RustPathDecl>>, ColdResolveFailed> {
    let next = AtomicUsize::new(0);
    let groups = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..workers.min(files.len()) {
            handles.push(scope.spawn(|| {
                let memo = RustMemo::default();
                project.seed(&memo, false);
                let cx = RustCx { ctx, memo: &memo };
                let mut found = Vec::new();
                loop {
                    let start = next.fetch_add(STRIDE, Ordering::Relaxed);
                    if start >= files.len() {
                        break;
                    }
                    for (offset, file) in files[start..].iter().take(STRIDE).enumerate() {
                        let decls = rust_path_decls_in(file, cx);
                        if !decls.is_empty() {
                            found.push((start + offset, decls));
                        }
                    }
                }
                found
            }));
        }
        join_workers(handles)
    })?;
    let mut ordered: Vec<_> = groups.into_iter().flatten().collect();
    ordered.sort_unstable_by_key(|(i, _)| *i);
    let mut loads = HashMap::<String, Vec<RustPathDecl>>::new();
    for (_, decls) in ordered {
        for decl in decls.iter() {
            if let Some(target) = &decl.target {
                loads.entry(target.clone()).or_default().push(decl.clone());
            }
        }
    }
    Ok(loads)
}
