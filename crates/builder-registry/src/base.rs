use crate::layers::project_layer_of;
use crate::merge::RegisterOptions;
use crate::paths::{invalid_input, layer_path};
use crate::records::RegisteredProject;
use crate::register::register_project_with;
use builder_seed::discard_replaced_index;
use repo_state::{Vcs, VcsError};
use shared_paths::canonical_path;
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

/// `register_project_over_with`, dropping a replaced index with `discard_replaced_index` (as `register_project`
/// does): the base is checked when the registration would record it, and refused (InvalidInput, nothing written) when
/// it is the root itself, does not exist, is not a working copy of the root's repository, or its chain of recorded
/// bases leads back to the root or holds a layer record that cannot be read.
pub fn register_project_over(
    state_dir: &Path,
    root: &Path,
    opts: &RegisterOptions,
    vcs: &dyn Vcs,
) -> io::Result<RegisteredProject> {
    register_project_over_with(state_dir, root, opts, vcs, &|root| discard_replaced_index(root, None))
}

/// `register_project_with` (dropping a replaced index through `discard`), after checking `opts.base` when the
/// registration would record it: when there is a base and the root's layer file is known not to exist. Otherwise it
/// goes to `register_project_with` unchecked, whose `layer_after` decides: a root with a readable layer keeps its
/// kind and base and refuses a change of either; one whose layer file exists but cannot be read, or cannot be told to
/// exist, is refused when `opts` names a kind or a base. The base is refused (InvalidInput, nothing written) when it is the root itself, does not exist, is not a
/// working copy of the root's repository (not the root of a working copy, or a working copy with another shared
/// store), when its chain of recorded bases leads back to the root, or when a layer record on that chain exists but
/// cannot be read.
/// A version-control error other than NotAWorkingCopy is returned as Other, and a failure to tell whether the base
/// exists as it came, each with nothing written.
pub fn register_project_over_with(
    state_dir: &Path,
    root: &Path,
    opts: &RegisterOptions,
    vcs: &dyn Vcs,
    discard: &dyn Fn(&Path) -> io::Result<()>,
) -> io::Result<RegisteredProject> {
    let canonical = canonical_path(root);
    let unlayered = matches!(layer_path(state_dir, &canonical.to_string_lossy()).try_exists(), Ok(false));
    if let Some(base) = opts.base.as_deref().filter(|_| unlayered) {
        check_base(state_dir, &canonical, base, vcs)?;
    }
    register_project_with(state_dir, root, opts, discard)
}

/// The checks of `base` for the canonical `root`, in order: not the root, exists, same repository, its bases.
fn check_base(state_dir: &Path, root: &Path, base: &str, vcs: &dyn Vcs) -> io::Result<()> {
    let canonical_base = canonical_path(Path::new(base));
    if canonical_base == root {
        return Err(invalid_input(format!("the base {base} is the folder itself")));
    }
    if !Path::new(base).try_exists()? {
        return Err(invalid_input(format!("the base {base} does not exist")));
    }
    match same_repository(root, &canonical_base, vcs) {
        Ok(true) => {}
        Ok(false) | Err(VcsError::NotAWorkingCopy) => {
            return Err(invalid_input(format!(
                "the base {base} is not a working copy of the repository of {}",
                root.display()
            )));
        }
        Err(error) => return Err(io::Error::other(error.to_string())),
    }
    check_bases(state_dir, root, base, canonical_base)
}

/// Whether `base` is the root of its own working copy and shares its store with `root`'s.
fn same_repository(root: &Path, base: &Path, vcs: &dyn Vcs) -> Result<bool, VcsError> {
    Ok(canonical_path(&vcs.working_copy_root(base)?) == base
        && canonical_path(&vcs.shared_store(base)?) == canonical_path(&vcs.shared_store(root)?))
}

/// Follows recorded bases from `canonical_base`: refused when a step reaches `root`, or when a folder's layer file
/// exists but cannot be read or cannot be told to exist. Ends at a folder with no layer file, or at one already
/// visited, so a loop that does not pass through `root` ends the walk.
fn check_bases(state_dir: &Path, root: &Path, base: &str, canonical_base: PathBuf) -> io::Result<()> {
    let mut visited = HashSet::new();
    let mut current = canonical_base;
    while visited.insert(current.clone()) {
        let Some(layer) = project_layer_of(state_dir, &current) else {
            if matches!(layer_path(state_dir, &current.to_string_lossy()).try_exists(), Ok(false)) {
                return Ok(());
            }
            return Err(invalid_input(format!(
                "the layer record of {}, a base of {base}, cannot be read",
                current.display()
            )));
        };
        current = canonical_path(Path::new(&layer.base));
        if current == root {
            return Err(invalid_input(format!("the bases of {base} lead back to {}", root.display())));
        }
    }
    Ok(())
}

/// False whenever the root (by its canonical path) has a layer file, parsed or not, or whether it exists cannot be
/// told: a root registered over a base (spec rule 11) never takes the copy-in path. True only when no layer file
/// exists. `register_project` leaves a layer file it cannot read in place, writes a layer before the record and
/// removes only the layer it has just written, when the drop of the index that layer replaces fails;
/// `unregister_project` removes the record, then the layer; so a failure between two steps leaves a layer file in
/// place and this false.
pub fn copy_in_applies(state_dir: &Path, root: &Path) -> bool {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    matches!(layer_path(state_dir, &canonical).try_exists(), Ok(false))
}
