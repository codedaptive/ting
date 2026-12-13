use std::collections::BTreeMap;

use crate::done::overlay::read_file_stamps;

fn stamps(rows: &[(&str, &str, &str)]) -> BTreeMap<String, (String, String)> {
    rows.iter().map(|(path, at, hash)| (path.to_string(), (at.to_string(), hash.to_string()))).collect()
}

fn zut_read_file_stamps() {
    for (case, text, want) in [
        ("two rows, a blank skipped", "src/m1.rs|1796678290899|fd11\n\nsrc/m10.rs|1796678290899|a7ea\n",
            Ok(stamps(&[("src/m1.rs", "1796678290899", "fd11"), ("src/m10.rs", "1796678290899", "a7ea")]))),
        ("a path holding '|'", "src/a|b.rs|17|cc\n", Ok(stamps(&[("src/a|b.rs", "17", "cc")]))),
        ("an empty hash", "src/m1.rs|17|\n", Ok(stamps(&[("src/m1.rs", "17", "")]))),
        ("two fields", "src/m1.rs|17\n", Err("line 1: not `path|indexed_at|content_hash`: \"src/m1.rs|17\"".into())),
    ] {
        assert_eq!(read_file_stamps(text), want, "{case}");
    }
}

case_table! {
    zut_read_file_stamps,
}
