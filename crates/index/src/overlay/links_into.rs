use std::collections::BTreeSet;
use std::path::{Component, Path};

use ::repo_state::{RevisionEntryKind, Vcs, VcsError};

pub(super) fn links_into(
    vcs: &dyn Vcs,
    folder: &Path,
    targets: &BTreeSet<&str>,
    holds: &dyn Fn(&str) -> bool,
) -> Result<Vec<String>, VcsError> {
    if targets.is_empty() {
        return Ok(Vec::new());
    }
    let entries = match vcs.tracked_entries(folder) {
        Err(VcsError::Unavailable) => return Ok(Vec::new()),
        other => other?,
    };
    let links = entries
        .iter()
        .filter(|entry| entry.kind == RevisionEntryKind::Link)
        .filter_map(|entry| {
            let path = entry.path.to_str()?.replace(std::path::MAIN_SEPARATOR, "/");
            if !holds(&path) {
                return None;
            }
            let target = link_target(folder, &entry.path)?;
            targets.contains(target.as_str()).then_some(path)
        })
        .collect::<BTreeSet<_>>();
    Ok(links.into_iter().collect())
}

fn link_target(folder: &Path, link: &Path) -> Option<String> {
    let text = std::fs::read_link(folder.join(link)).ok()?;
    let mut parts = Vec::new();
    for component in link.parent()?.components().chain(text.components()) {
        match component {
            Component::Normal(part) => parts.push(part.to_str()?),
            Component::CurDir => (),
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::Prefix(_) | Component::RootDir => return None,
        }
    }
    Some(parts.join("/"))
}
