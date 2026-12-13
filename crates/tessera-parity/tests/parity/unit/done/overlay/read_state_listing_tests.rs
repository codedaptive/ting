use ::store_location::DATABASE_FILENAME as DB;

use crate::done::overlay::{read_state_listing, StateFile};

fn file(name: &str, size: u64, sha256: &str) -> StateFile {
    StateFile { name: name.into(), size, sha256: sha256.into() }
}

fn zut_read_state_listing() {
    for (case, text, want) in [
        ("two lines, a blank skipped", format!("{DB}\t675840\taa11\n\nccting-search.db\t57344\tbb22\n"),
            Ok(vec![file(DB, 675840, "aa11"), file("ccting-search.db", 57344, "bb22")])),
        ("empty text", String::new(), Ok(vec![])),
        ("two fields", format!("{DB}\t675840\n"),
            Err(format!("line 1: not three tab-separated fields: \"{DB}\\t675840\""))),
        ("a size that is not a number", "x\t1\ta\ny\tbig\tb\n".into(),
            Err("line 2: size \"big\" is not a number: \"y\\tbig\\tb\"".into())),
    ] {
        assert_eq!(read_state_listing(&text), want, "{case}");
    }
}

case_table! {
    zut_read_state_listing,
}
