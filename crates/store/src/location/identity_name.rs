use std::path::Path;

use crate::identity::OwnGeneration;

pub(crate) enum IdentityName {
    Graph(String),
    Own(OwnGeneration),
}

impl IdentityName {
    pub(crate) fn of(path: &Path) -> Option<Self> {
        let dir = path.parent()?;
        let stem = path.file_name()?.to_str()?.strip_suffix(".db")?;
        if dir.ends_with("graphs") && stem.len() == 64
            && stem.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        {
            return Some(Self::Graph(stem.into()));
        }
        let number = stem.strip_prefix("ccting-own-")?;
        let generation = number.parse::<u64>().ok()?;
        if number != generation.to_string() {
            return None;
        }
        let index_folder = dir.file_name()?.to_str()?.to_owned();
        let folder = dir.parent()?;
        let root = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
        Some(Self::Own(OwnGeneration {
            folder: root
                .canonicalize()
                .map(|real| shared::sensitive_path::strip_win32_namespace_prefix(&real))
                .unwrap_or_else(|_| folder.into())
                .display()
                .to_string(),
            index_folder,
            generation,
        }))
    }
}
