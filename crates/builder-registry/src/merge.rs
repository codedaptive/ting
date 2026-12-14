use crate::layers::ProjectLayer;
use index_data::ProjectKind;
use crate::paths::invalid_input;
use crate::records::RegisteredProject;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

/// `existing` updated by `opts`, with its root set to `canonical_root`; with no record, a new one with no flags and
/// no common dir, registered at `now_iso`. Never clears a bit: `seeded: false` on a seeded root leaves it seeded. A
/// Some `common_dir` replaces the recorded one; a non-empty `seed_nonce` replaces the recorded nonce (each new seed
/// or cold build brings its own), so pinning a seeded root keeps its nonce.
pub fn merge_record(
    existing: Option<RegisteredProject>,
    canonical_root: &str,
    opts: &RegisterOptions,
    now_iso: &str,
) -> RegisteredProject {
    let mut rec = existing.unwrap_or_else(|| RegisteredProject {
        root: String::new(),
        common_dir: None,
        flags: 0,
        registered_at: now_iso.to_owned(),
        seed_nonce: None,
    });
    rec.root = canonical_root.to_owned();
    if let Some(dir) = &opts.common_dir {
        rec.common_dir = Some(dir.clone());
    }
    if opts.seeded {
        rec.flags |= PROJECT_FLAG_SEEDED;
    }
    if let Some(nonce) = opts.seed_nonce.as_ref().filter(|n| !n.is_empty()) {
        rec.seed_nonce = Some(nonce.clone());
    }
    rec
}

/// The layer record of `canonical_root` after a registration by `opts`; Ok(None) means the root has no layer. Only a
/// layer record holds a kind and a base, fixed when it is first written. A root with a layer keeps it, its root set to
/// `canonical_root`, when `opts` names no kind or the layer's kind and no base or the layer's base; anything else is
/// refused (InvalidInput) with a message naming its kind and base. A root with no layer keeps none when `opts` names
/// no kind or `Index` and no base, and gets a new layer when `opts` names a kind and a base. Refused (InvalidInput):
/// an overlay with no base, and a base with no kind.
pub(crate) fn merge_layer(
    existing: Option<ProjectLayer>,
    canonical_root: &str,
    opts: &RegisterOptions,
) -> io::Result<Option<ProjectLayer>> {
    use ProjectKind::{Index, Overlay};
    let root = canonical_root.to_owned();
    match (existing, opts.kind, opts.base.as_deref()) {
        (Some(layer), kind, base)
            if kind.is_none_or(|kind| kind == layer.kind) && base.is_none_or(|base| base == layer.base) =>
        {
            Ok(Some(ProjectLayer { root, ..layer }))
        }
        (Some(layer), _, _) => {
            Err(invalid_input(format!("{root} is registered as an {} over {}", String::from(layer.kind), layer.base)))
        }
        (None, None | Some(Index), None) => Ok(None),
        (None, Some(kind), Some(base)) => Ok(Some(ProjectLayer { root, kind, base: base.to_owned() })),
        (None, Some(Overlay), None) => Err(invalid_input("an overlay is registered over a base".into())),
        (None, None, Some(_)) => Err(invalid_input("a base is given with its kind, index or overlay".into())),
    }
}

/// Now, UTC, as `YYYY-MM-DDTHH:MM:SS.mmmZ`. A clock before the epoch reads as the epoch.
pub(crate) fn now_iso() -> String {
    let ms =
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    shared_text::iso_utc::iso_utc(ms)
}

/// The default registers the root without seeding it and without metadata, which leaves an existing record's
/// bits, common dir and nonce, and the root's layer record, as they are. `base` and `kind` are checked against the
/// layer record (`ProjectLayer`, see `register_project`), never the record's fields: they are fixed at registration.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegisterOptions {
    /// Sets `PROJECT_FLAG_SEEDED`; false never clears it.
    pub seeded: bool,
    /// Replaces the recorded common dir when Some; None keeps it.
    pub common_dir: Option<String>,
    /// Replaces the recorded nonce when Some and non-empty; otherwise the recorded one stays.
    pub seed_nonce: Option<String>,
    /// The base the root is registered over; the caller passes the base's canonical root, stored as given. Given
    /// with a kind (`Index` or `Overlay`) at a root's first layer; later, Some must equal the recorded base, and None
    /// keeps it.
    pub base: Option<String>,
    /// Either kind with a base records a layer at a root's first layer; later, Some must equal the layer's kind, and
    /// None keeps whatever is recorded. A root with no layer has no kind.
    pub kind: Option<ProjectKind>,
}

/// Bit 0: the root is never idle-released from the server's project cache (`<PROGRAM_NAME> project pin`; see
/// `shared::PROGRAM_NAME`).
pub const PROJECT_FLAG_PINNED: u32 = 1 << 0;

/// Bit 1: Ting made an index at this root on its own (copied in from a sibling worktree, or cold-built by the
/// builder), so teardown may delete it once the worktree is gone, and only the one holding the record's seed nonce.
pub const PROJECT_FLAG_SEEDED: u32 = 1 << 1;
