use crate::done::cold_index::{side_name, Side};

fn zut_side_name() {
    for (side, want) in [(Side::Fork, "fork"), (Side::Tessera, "tessera")] {
        assert_eq!(side_name(side), want, "{side:?}");
    }
}

case_table! {
    zut_side_name,
}
