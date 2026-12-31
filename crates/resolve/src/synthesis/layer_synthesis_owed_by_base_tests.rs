use super::layer_synthesis_owed_by_base;

#[test]
fn base_changes_check_both_revisions_of_unheld_files() {
    let held = ["m.xml".to_owned()].into();
    let inputs = ["used.ts".to_owned()].into();
    for (path, before, after, expected) in [
        ("used.ts", Some("run()"), None, true),
        ("M.java", Some("interface M { int get(); }"), Some("interface M { int get(); int get(int id); }"), true),
        ("old.ts", Some("class Old {}"), Some(""), true),
        ("new.ts", Some(""), Some("class New {}"), true),
        ("other.ts", Some("run()"), Some("stop()"), false),
        ("m.xml", Some("<select/>"), None, false),
    ] {
        assert_eq!(layer_synthesis_owed_by_base(&held, &inputs, &[(path, before, after)]), expected, "{path}");
    }
}
