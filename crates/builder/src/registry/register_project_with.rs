use super::{
    invalid_input::invalid_input, layer_path, merge_layer::merge_layer, merge_record, now_iso::now_iso, parse_record,
    project_layer_of, record_lock_wait::LOCK_WAIT, record_path, store_layer::store_layer, with_record_lock,
    write_record::write_record, ProjectKind, ProjectLayer, RegisterOptions, RegisteredProject,
};
use shared::git::canonical_path;
use std::io;
use std::path::Path;

pub(crate) fn register_project_with(
    state_dir: &Path,
    root: &Path,
    opts: &RegisterOptions,
    discard: &dyn Fn(&Path) -> io::Result<()>,
) -> io::Result<RegisteredProject> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    with_record_lock(state_dir, &canonical, LOCK_WAIT, || {
        let file = record_path(state_dir, &canonical);
        let existing = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| parse_record(&text, &canonical));
        write_layer(state_dir, root, &canonical, opts, discard)?;
        let rec = merge_record(existing, &canonical, opts, &now_iso());
        write_record(&file, &rec)?;
        Ok(rec)
    })
}

fn write_layer(
    state_dir: &Path,
    root: &Path,
    canonical: &str,
    opts: &RegisterOptions,
    discard: &dyn Fn(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let (Some(layer), first) = layer_after(state_dir, root, canonical, opts)? else {
        return Ok(());
    };
    store_layer(state_dir, canonical, Some(&layer))?;
    if !first || layer.kind == ProjectKind::Index {
        return Ok(());
    }
    discard(root).or_else(|error| {
        store_layer(state_dir, canonical, None)?;
        Err(error)
    })
}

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
