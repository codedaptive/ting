use crate::client::BuilderClient;
use crate::rpc::client_rpc;
use crate::state::BuildAsk;
use crate::tracking::{client_key, ensure_with};
use builder_protocol::{BuilderFreshness, BuilderRequest, EnsureOutcome};

impl BuilderClient {
    /// `ensure_in` in the default index folder.
    pub fn ensure(&self, project_path: &str, anchor_root: Option<&str>) -> EnsureOutcome {
        self.ensure_in(project_path, anchor_root, None)
    }
}

impl BuilderClient {
    /// The fork's `ensure`, in the index folder `folder` (None: the default folder; SPEC rule 39): the builder holds
    /// the indexed root that answers `project_path` in that folder (`ready`), or queues its cold build (`building`),
    /// or has nothing to serve (`none`). `anchor_root` is the calling session's anchor root, for a call that has one.
    /// Never fails: a builder that is down past the up wait, exits, or does not answer within the ensure timeout
    /// answers `none`. The answer is remembered under the root and folder, so a restarted builder is asked for the
    /// same.
    pub fn ensure_in(&self, project_path: &str, anchor_root: Option<&str>, folder: Option<&str>) -> EnsureOutcome {
        let ask = BuildAsk {
            project_path: project_path.to_string(),
            anchor_root: anchor_root.map(str::to_string),
            folder: folder.map(str::to_string),
        };
        ensure_with(&self.shared, ask)
    }
}

impl BuilderClient {
    /// `freshness_in` in the default index folder.
    pub fn freshness(&self, root: &str) -> Option<BuilderFreshness> {
        self.freshness_in(root, None)
    }
}

impl BuilderClient {
    /// The fork's `freshness`, for the hold of `root` in the index folder `folder` (None: the default folder): the
    /// last `freshness` push for that root and folder, read from memory; `None` when there is none (not held,
    /// released, or the builder restarted and has not pushed yet).
    pub fn freshness_in(&self, root: &str, folder: Option<&str>) -> Option<BuilderFreshness> {
        self.shared.lock().fresh.get(&client_key(root, folder)).cloned()
    }
}

impl BuilderClient {
    /// `caught_up_in` in the default index folder.
    pub fn caught_up(&self, root: &str) {
        self.caught_up_in(root, None)
    }
}

impl BuilderClient {
    /// The fork's `caughtUp`, for the hold of `root` in the index folder `folder` (None: the default folder): returns
    /// once the builder has run that hold's queued catch-up (ok or failed); at once when this client does not hold the
    /// root in that folder. A builder that is down or exits has nothing left to catch up: it returns then too.
    pub fn caught_up_in(&self, root: &str, folder: Option<&str>) {
        if !self.shared.lock().held.contains_key(&client_key(root, folder)) {
            return;
        }
        let request = |id| BuilderRequest::CaughtUp { id, root: root.to_string(), folder: folder.map(str::to_string) };
        let _ = client_rpc(&self.shared, request, None);
    }
}
