//! `GoPackages::modules`.

use std::collections::HashSet;
use std::rc::Rc;
use resolve_base_model::context::ResolutionContext;
use crate::go_dir_of::go_dir_of;
use crate::go_module::GoModule;
use crate::go_packages::GoPackages;
use resolve_module_walk::{walk_to_go_module, GoModWalkEnd};

impl GoPackages {
    /// The project's Go modules: the root's nearest `go.mod`, and the nearest `go.mod` of every directory holding an
    /// indexed `.go` file, so a tree holding no indexed file adds none. A module in a `testdata`, `_`- or `.`-prefixed
    /// directory is left out: the go tool ignores those, so it serves only its own files (fork
    /// `src/resolution/index.ts:814-828`, `getGoModules`). Read once.
    pub fn modules(&self, ctx: &dyn ResolutionContext) -> Rc<Vec<GoModule>> {
        if let Some(found) = self.modules.borrow().as_ref() {
            return Rc::clone(found);
        }
        let mut dirs = vec![String::new()];
        let mut seen: HashSet<String> = dirs.iter().cloned().collect();
        for file in ctx.get_all_files().iter().filter(|f| f.ends_with(".go")) {
            let dir = go_dir_of(file);
            if seen.insert(dir.clone()) {
                dirs.push(dir);
            }
        }
        let mut modules: Vec<GoModule> = Vec::new();
        for dir in &dirs {
            if let Some(module) = self.nearest_module(ctx, dir) {
                if !is_ignored_dir(&module.root_dir) && !modules.contains(&module) {
                    modules.push(GoModule::clone(&module));
                }
            }
        }
        let modules = Rc::new(modules);
        *self.modules.borrow_mut() = Some(Rc::clone(&modules));
        modules
    }
}

/// Whether a path segment of `dir` is `testdata` or starts with `_` or `.`.
fn is_ignored_dir(dir: &str) -> bool {
    dir.split('/').any(|part| part == "testdata" || part.starts_with('_') || part.starts_with('.'))
}

impl GoPackages {
    /// The module of the nearest `go.mod` at or above project-relative `dir` (`""` = the root), never above the
    /// project root; `None` when there is none. The walk (`walk_to_go_module`) stops at a directory already memoized
    /// and answers from the memo; every directory it reads is memoized, so each is read at most once (fork
    /// `src/resolution/index.ts:791-805`, `nearestGoModule`).
    pub fn nearest_module(&self, ctx: &dyn ResolutionContext, dir: &str) -> Option<Rc<GoModule>> {
        let (end, walked) = walk_to_go_module(|path| ctx.read_file(path), dir, |d| self.module_by_dir.borrow().contains_key(d));
        let found = match end {
            GoModWalkEnd::Found { dir, module_path } => {
                Some(Rc::new(GoModule { module_path, root_dir: dir.to_string() }))
            }
            GoModWalkEnd::Root => None,
            GoModWalkEnd::Known(dir) => self.module_by_dir.borrow().get(dir).cloned().flatten(),
        };
        let mut memo = self.module_by_dir.borrow_mut();
        for walked_dir in walked {
            memo.insert(walked_dir.to_string(), found.clone());
        }
        found
    }
}
