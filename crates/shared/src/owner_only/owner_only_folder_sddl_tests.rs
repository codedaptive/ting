use super::owner_only_folder_sddl;

#[test]
fn the_sddl_makes_the_sid_owner_and_allows_only_the_sid_generic_all_inherited_by_the_contents() {
    let rows = [
        (
            "domain user",
            "S-1-5-21-1-2-3-1001",
            "O:S-1-5-21-1-2-3-1001D:P(A;OICI;GA;;;S-1-5-21-1-2-3-1001)",
        ),
        (
            "local user",
            "S-1-5-21-3623811015-3361044348-30300820-1013",
            "O:S-1-5-21-3623811015-3361044348-30300820-1013D:P(A;OICI;GA;;;S-1-5-21-3623811015-3361044348-30300820-1013)",
        ),
        ("local system", "S-1-5-18", "O:S-1-5-18D:P(A;OICI;GA;;;S-1-5-18)"),
    ];
    for (case, sid, expected) in rows {
        assert_eq!(owner_only_folder_sddl(sid), expected, "{case}");
    }
}
