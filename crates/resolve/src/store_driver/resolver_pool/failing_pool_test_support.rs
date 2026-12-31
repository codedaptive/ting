use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::Scope;

use super::chunk_runner::ChunkRunner;
use super::pool_message::FromWorker;
use super::pool_worker::serve;
use super::store_chunk_runner::StoreChunkRunner;
use super::{ChunkOut, ResolverPool};
use crate::driver::ReferenceResolver;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::StoreContext;
use ::shared::UnresolvedReference;
use ::store::Store;

#[derive(Clone, Default)]
pub(crate) struct Hooks {
    pub(crate) before_run:
        Option<Arc<dyn Fn(usize, &[UnresolvedReference]) -> Result<(), String> + Send + Sync>>,
    pub(crate) after_run: Option<Arc<dyn Fn(usize, &[UnresolvedReference]) + Send + Sync>>,
    pub(crate) before_forget: Option<Arc<dyn Fn(usize, &[String]) + Send + Sync>>,
    pub(crate) after_serve: Option<Arc<dyn Fn(usize) + Send + Sync>>,
}

struct FailingRunner<'r, 's> {
    store: StoreChunkRunner<'r, 's>,
    worker: usize,
    hooks: Hooks,
}

impl ChunkRunner for FailingRunner<'_, '_> {
    fn run(
        &self,
        refs: &[UnresolvedReference],
        tick: &mut dyn FnMut(usize),
    ) -> Result<ChunkOut, String> {
        if let Some(before) = &self.hooks.before_run {
            before(self.worker, refs)?;
        }
        let out = self.store.run(refs, tick);
        if let Some(after) = &self.hooks.after_run {
            after(self.worker, refs);
        }
        out
    }
    fn forget_supertypes(&self, ids: &[String]) {
        if let Some(before) = &self.hooks.before_forget {
            before(self.worker, ids);
        }
        self.store.forget_supertypes(ids);
    }
}

pub(crate) fn start_hooked<'scope, 'env>(
    scope: &'scope Scope<'scope, 'env>,
    db: &Path,
    root: &Path,
    workers: usize,
    hooks: Hooks,
) -> Result<ResolverPool<'scope>, String> {
    let db = db.to_path_buf();
    let root = root.to_path_buf();
    ResolverPool::start_with(scope, workers, move |worker, inbox, outbox| {
        let store = Store::open_reader(&db).unwrap();
        let ctx = StoreContext::new(&store, &root);
        let imports = JsImportResolver::new();
        let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
        outbox.send(FromWorker::Ready { worker }).unwrap();
        let runner = FailingRunner {
            store: StoreChunkRunner {
                ctx: &ctx,
                resolver: &resolver,
            },
            worker,
            hooks: hooks.clone(),
        };
        serve(worker, &runner, inbox, &outbox);
        if let Some(after) = &hooks.after_serve {
            after(worker);
        }
    })
}

pub(crate) fn start_failing<'scope, 'env>(
    scope: &'scope Scope<'scope, 'env>,
    db: &Path,
    root: &Path,
    workers: usize,
    fail_at: usize,
    seen: Arc<AtomicUsize>,
) -> Result<ResolverPool<'scope>, String> {
    let hooks = Hooks {
        before_run: Some(Arc::new(move |_, _| {
            if seen.fetch_add(1, Ordering::SeqCst) + 1 == fail_at {
                return Err("injected failure".into());
            }
            Ok(())
        })),
        ..Hooks::default()
    };
    start_hooked(scope, db, root, workers, hooks)
}

pub(crate) fn hold_until_done(held: &str, after: &str) -> Hooks {
    let (release, wait) = mpsc::channel::<()>();
    let wait = Arc::new(Mutex::new(wait));
    let held = held.to_owned();
    let after = after.to_owned();
    Hooks {
        before_run: Some(Arc::new(move |_, refs| {
            if refs[0].reference_name == held {
                wait.lock().unwrap().recv().unwrap();
            }
            Ok(())
        })),
        after_run: Some(Arc::new(move |_, refs| {
            if refs[0].reference_name == after {
                release.send(()).unwrap();
            }
        })),
        ..Hooks::default()
    }
}
