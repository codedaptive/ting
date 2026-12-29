use std::path::{Component, Path};

pub(crate) fn inside_root(path: &str) -> bool {
    Path::new(path)
        .components()
        .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}
