use tool_support_lookup::unlinked_callers_note;
#[test]
fn the_first_five_sites_keep_their_order_and_the_rest_are_counted() {
    let sites = ["z", "a", "m", "b", "c", "d", "e"].map(|path| (format!("{path}.rs"), 1));
    assert!(unlinked_callers_note("run", &[]).is_empty());
    assert!(unlinked_callers_note("run", &sites[..1]).contains("1 reference named"));
    for count in [5, 7] {
        let note = unlinked_callers_note("run", &sites[..count]);
        let positions = sites[..5].iter().map(|(file, _)| note.find(file).unwrap()).collect::<Vec<_>>();
        assert!(positions.windows(2).all(|p| p[0] < p[1]));
        assert_eq!(note.contains("+2 more"), count > 5);
        assert!(!note.contains("d.rs"));
    }
}
