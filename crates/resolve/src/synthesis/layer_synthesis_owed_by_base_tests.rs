// codechi:test zut
use std::cell::Cell;

use super::layer_synthesis_owed_by_base;

#[test]
fn base_changes_check_both_revisions_of_unheld_files() {
    let held = ["m.xml".to_owned()].into();
    let inputs = ["used.ts".to_owned()].into();
    for (path, before, after, expected, expected_reads) in [
        ("used.ts", Some("run()"), None, true, 0),
        ("M.java", Some("interface M { int get(); }"), Some("interface M { int get(); int get(int id); }"), true, 1),
        ("old.ts", Some("class Old {}"), Some(""), true, 1),
        ("new.ts", Some(""), Some("class New {}"), true, 1),
        ("other.ts", Some("run()"), Some("stop()"), false, 1),
        ("m.xml", Some("<select/>"), None, false, 0),
    ] {
        let changed = [path.to_owned()].into();
        let reads = Cell::new(0);
        let owed = layer_synthesis_owed_by_base(&held, &inputs, &changed, &|read_path| {
            assert_eq!(read_path, path);
            reads.set(reads.get() + 1);
            (before.map(str::to_owned), after.map(str::to_owned))
        });
        assert_eq!(owed, expected, "{path}");
        assert_eq!(reads.get(), expected_reads, "{path}");
    }
}
