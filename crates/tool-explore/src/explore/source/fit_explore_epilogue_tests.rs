// codechi:test zit
use super::*;
#[test]
fn no_room_keeps_neither_optional_block() {
    let r = fit_explore_epilogue(&EpilogueOptions {
        room: 0,
        note_candidates: vec![vec!["note".into()]],
        note_yields: true,
        pointer_entries: vec!["- a".into()],
        pointer_omitted: 0,
    });
    assert!(r.note.is_empty());
    assert!(r.pointers.is_empty());
    assert_eq!(r.room, 0);
}
