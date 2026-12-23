use super::name_list::name_list;
use crate::text::comma_count;

pub fn incomplete_index_detail(waiting: usize, names: &[&str]) -> String {
    let mut detail = String::from("the index's last build or sync did not finish");
    if !names.is_empty() {
        detail.push_str(" in ");
        detail.push_str(&name_list(names));
    }
    detail.push_str(", and a sync is finishing it");
    match waiting {
        0 => detail,
        1 => format!("{detail}: 1 reference waits for resolution"),
        _ => format!("{detail}: {} references wait for resolution", comma_count(waiting)),
    }
}
