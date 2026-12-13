use tool_orphans_reachable::reach::{from_outside, FolderShape};

#[test]
fn outside_callers_depend_on_the_folder_and_which_files_it_holds() {
    for (sparse, has_base, unheld, crosses, external, expected) in [
    (false, false, false, false, false, false),
    (false, false, true, false, false, false),
    (false, true, false, false, false, false),
    (false, true, true, false, false, true),
    (true, false, false, false, false, true),
    (true, false, true, false, false, true),
    (true, true, false, false, false, false),
    (true, true, true, false, false, true),
    (false, false, false, false, true, true),
    (false, false, true, false, true, true),
    (false, true, false, false, true, true),
    (false, true, true, false, true, true),
    (true, false, false, false, true, true),
    (true, false, true, false, true, true),
    (true, true, false, false, true, true),
    (true, true, true, false, true, true),
    (false, false, false, true, false, true),
    (false, false, true, true, false, true),
    (false, true, false, true, false, true),
    (true, true, false, true, false, true),
    ] {
        assert_eq!(from_outside(&FolderShape { sparse, has_base }, unheld, crosses, external), expected, "{:?}", (sparse, has_base, unheld, crosses, external));
    }
}
