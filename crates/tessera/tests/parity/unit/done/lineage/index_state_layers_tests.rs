// codechi:test zut
use crate::done::lineage::index_state_layers;

#[test]
fn zut_index_state_layers() {
    for (case, raw, levels, expected) in [
        (
            "json two layers, own first",
            "{\"indexState\":[{\"generation\":3},{\"revision\":\"abc\"}]}\n--- exit 0 ---",
            2,
            Ok(()),
        ),
        ("json one layer", "{\"indexState\":[{\"generation\":3}]}\n--- exit 0 ---", 2, Err("indexState has 1 layers, want 2")),
        ("json no indexState", "{\"results\":[]}\n--- exit 0 ---", 2, Err("indexState has 0 layers, want 2")),
        (
            "json first not own",
            "{\"indexState\":[{\"revision\":\"abc\"},{\"revision\":\"def\"}]}\n--- exit 0 ---",
            2,
            Err("indexState entry 1 is not the own layer"),
        ),
        (
            "json second own",
            "{\"indexState\":[{\"generation\":3},{\"generation\":4}]}\n--- exit 0 ---",
            2,
            Err("indexState entry 2 is an own layer, want only the first"),
        ),
        ("text two lines", "result\nComplete.\nIndex: abc write 3\nIndex: no revision write 0\n--- exit 0 ---", 2, Ok(())),
        ("text one line", "result\nComplete.\nIndex: abc write 3\n--- exit 0 ---", 2, Err("1 Index lines, want 2")),
        ("text lines on stderr", "--- stderr ---\nIndex: abc write 3\nIndex: def write 1\n--- exit 0 ---", 2, Ok(())),
    ] {
        assert_eq!(index_state_layers(raw, levels), expected.map_err(str::to_owned), "{case}");
    }
}
