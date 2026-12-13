use crate::layers::{project_layer_of, store_layer, ProjectLayer};
use index_data::ProjectKind;
use crate::lock::{with_record_lock, LOCK_WAIT};
use crate::merge::{merge_layer, merge_record, now_iso, RegisterOptions, PROJECT_FLAG_SEEDED};
use crate::paths::{invalid_input, layer_path, record_path};
use crate::records::{parse_record, write_record, RegisteredProject};
use builder_seed::discard_replaced_index;
use shared_paths::canonical_path;
use std::io;
use std::path::Path;

/// `register_project_with`, dropping a replaced index with `discard_replaced_index`: it takes the root's
/// `rebuild.pid` and `writer.pid` for the drop, so a first registration over a base, when the root has an index, while
/// a live process holds either lock (or while this process does) fails WouldBlock, with the layer it wrote removed and
/// no record written.
/// Registers `root` or updates its record by `opts` and returns the record written; `opts.kind` and `opts.base` go to
/// the root's layer record, fixed once written. The base is taken as given; `register_project_over` is the
/// registration that checks it.
pub fn register_project(state_dir: &Path, root: &Path, opts: &RegisterOptions) -> io::Result<RegisteredProject> {
    register_project_with(state_dir, root, opts, &|root| discard_replaced_index(root, None))
}

/// Registers `root` (by its canonical path) or updates its record by `opts` (`merge_record`), as one
/// read-modify-write under the record lock, and returns the record written. Idempotent, and never clears a bit. A
/// record that does not parse, or names another root, is replaced by a new one (the fork keeps the latter, setting its
/// root; here it is read through `parse_record`, as `registered_project_of` reads it). `opts.kind` and `opts.base`
/// go to the root's layer record (`merge_layer` over `project_layer_of`, stored at `layer_path`), never the record's
/// fields: a pin or a copy-in is not a registration, and only a layer record holds a kind and a base. Once a root has
/// a layer its kind and base are fixed: a registration that would change them, or that `merge_layer` refuses
/// otherwise, returns its InvalidInput error before the record or the layer is written.
///
/// The first registration over a base (a layer written where no layer file existed) replaces the index the root
/// already holds when the new layer is an overlay (built at the same `database_path`) or the record is seeded (a
/// copied-in index is a copy of another index, spec rule 11): the layer is written, so `copy_in_applies` answers
/// false and no new copy-in starts, then `discard(root)` drops that index. When the drop fails, the layer this call
/// just wrote is removed and the drop's error returned, with the record not written; a failure to remove that layer
/// is returned in its place, leaving the layer file and `copy_in_applies` refusing.
///
/// A layer file that exists but cannot be read (it does not parse, names another root, or whether it exists cannot
/// be told) is left as it is: a registration with no kind and no base writes the record only, and one naming a kind
/// or a base is refused (InvalidInput) with nothing written. A layer is written before the record, and registration
/// removes only a layer it has just written when the drop fails, so a failure between the two leaves a layer file in
/// place and `copy_in_applies` refusing. The registry decides whether teardown may delete an index, so a failure to
/// write is returned, never swallowed. The base is taken as given; `register_project_over_with` is the registration
/// that checks it.
pub fn register_project_with(
    state_dir: &Path,
    root: &Path,
    opts: &RegisterOptions,
    discard: &dyn Fn(&Path) -> io::Result<()>,
) -> io::Result<RegisteredProject> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    with_record_lock(state_dir, &canonical, LOCK_WAIT, || {
        let file = record_path(state_dir, &canonical);
        let existing = std::fs::read_to_string(&file).ok().and_then(|text| parse_record(&text, &canonical));
        write_layer(state_dir, root, &canonical, existing.as_ref(), opts, discard)?;
        let rec = merge_record(existing, &canonical, opts, &now_iso());
        write_record(&file, &rec)?;
        Ok(rec)
    })
}

/// Writes the layer `layer_after` gives, if any, and on a root's first layer drops the index it replaces (an
/// overlay's, or a seeded record's) through `discard`. When the drop fails, removes that layer and returns the drop's
/// error.
fn write_layer(
    state_dir: &Path,
    root: &Path,
    canonical: &str,
    existing: Option<&RegisteredProject>,
    opts: &RegisterOptions,
    discard: &dyn Fn(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let (Some(layer), first) = layer_after(state_dir, root, canonical, opts)? else {
        return Ok(());
    };
    store_layer(state_dir, canonical, Some(&layer))?;
    let seeded = existing.is_some_and(|rec| rec.flags & PROJECT_FLAG_SEEDED != 0);
    if !first || (layer.kind == ProjectKind::Index && !seeded) {
        return Ok(());
    }
    discard(root).or_else(|error| {
        store_layer(state_dir, canonical, None)?;
        Err(error)
    })
}

/// The layer a registration writes, and whether it is the root's first: Some(the layer, written before the record),
/// or None when there is nothing to write (the root has no layer, or its layer file cannot be read and is left as it
/// is). First means the root had no layer file. A registration naming a kind or a base over an unreadable layer file
/// is refused.
fn layer_after(
    state_dir: &Path,
    root: &Path,
    canonical: &str,
    opts: &RegisterOptions,
) -> io::Result<(Option<ProjectLayer>, bool)> {
    let readable = project_layer_of(state_dir, root);
    if readable.is_some() || matches!(layer_path(state_dir, canonical).try_exists(), Ok(false)) {
        let first = readable.is_none();
        return Ok((merge_layer(readable, canonical, opts)?, first));
    }
    if opts.kind.is_none() && opts.base.is_none() {
        return Ok((None, false));
    }
    Err(invalid_input(format!("the layer record of {canonical} cannot be read")))
}
