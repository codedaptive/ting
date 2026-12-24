use std::cell::{Cell, OnceCell};
use std::collections::{HashMap, HashSet};
use std::path::Path;

use ::repo_state::{folders_at_revision, root_prefix, Revision, Vcs};
use ::resolve_base::context::ResolutionContext;

pub(super) struct ConfigBeforeContext<'a> {
    pub(super) after: &'a dyn ResolutionContext,
    pub(super) vcs: Option<&'a dyn Vcs>,
    pub(super) root: &'a Path,
    pub(super) revision: Revision,
    pub(super) changed: HashSet<&'a str>,
    folders: OnceCell<HashMap<String, Vec<String>>>,
    listing_failed: Cell<bool>,
}

impl<'a> ConfigBeforeContext<'a> {
    pub(super) fn new(
        after: &'a dyn ResolutionContext,
        vcs: Option<&'a dyn Vcs>,
        root: &'a Path,
        revision: Revision,
        changed: &'a [String],
    ) -> Self {
        Self {
            after,
            vcs: vcs.filter(|_| !revision.0.is_empty()),
            root,
            revision,
            changed: changed.iter().map(String::as_str).collect(),
            folders: OnceCell::new(),
            listing_failed: Cell::new(false),
        }
    }

    pub(super) fn listing_failed(&self) -> bool {
        self.listing_failed.get()
    }

    pub(super) fn revision_children(&self, path: &str) -> &[String] {
        self.folders
            .get_or_init(|| {
                self.load_folders().unwrap_or_else(|| {
                    self.listing_failed.set(self.vcs.is_some());
                    HashMap::new()
                })
            })
            .get(path)
            .map_or(&[], Vec::as_slice)
    }

    fn load_folders(&self) -> Option<HashMap<String, Vec<String>>> {
        let vcs = self.vcs?;
        let (top, prefix) = root_prefix(vcs, self.root)?;
        let mut children = HashMap::<String, Vec<String>>::new();
        for folder in folders_at_revision(vcs, &top, &self.revision).ok()? {
            if let Some(local) = folder.strip_prefix(&prefix) {
                let (parent, name) = local.rsplit_once('/').unwrap_or(("", local));
                children
                    .entry(parent.to_owned())
                    .or_default()
                    .push(name.to_owned());
            }
        }
        Some(children)
    }
}
