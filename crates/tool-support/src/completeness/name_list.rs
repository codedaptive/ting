const NAMES_SHOWN: usize = 5;

pub(super) fn name_list(names: &[&str]) -> String {
    let shown = names[..names.len().min(NAMES_SHOWN)].join(", ");
    match names.len().saturating_sub(NAMES_SHOWN) {
        0 => shown,
        more => format!("{shown}, +{more} more"),
    }
}
