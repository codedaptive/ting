use super::{RegisterOptions, RegisteredProject};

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
    });
    rec.root = canonical_root.to_owned();
    if let Some(dir) = &opts.common_dir {
        rec.common_dir = Some(dir.clone());
    }
    rec
}
