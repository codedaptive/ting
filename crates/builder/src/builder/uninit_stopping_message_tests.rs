// codechi:test zut
#[test]
fn uninit_while_the_builder_stops_has_one_plain_line() {
    assert_eq!(
        crate::UNINIT_STOPPING_MESSAGE,
        "the index builder is stopping, nothing was removed, run uninit again"
    );
}
