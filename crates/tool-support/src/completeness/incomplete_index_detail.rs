use crate::text::comma_count;

pub fn incomplete_index_detail(waiting: usize) -> String {
    let detail = "the index's last build or sync did not finish, and a sync is finishing it";
    match waiting {
        0 => detail.to_string(),
        1 => format!("{detail}: 1 reference waits for resolution"),
        _ => format!("{detail}: {} references wait for resolution", comma_count(waiting)),
    }
}
