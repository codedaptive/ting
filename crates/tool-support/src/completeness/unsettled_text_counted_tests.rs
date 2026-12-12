use super::unsettled_text_counted;
use ::store::{IndexCompletion, LayerId, LayerState};

#[test]
fn pending_follows_cut_short_before_the_index() {
    let state = LayerState {
        layer: LayerId::new("db"),
        recorded_revision: Some("pin".into()),
        writes: 4,
        completion: IndexCompletion::Complete,
    };
    assert_eq!(unsettled_text_counted(&[state], 2), concat!(
        "May be missing edges: cut short by the index changing during all 3 reads; ",
        "the index's last build or sync did not finish, and a sync is finishing it: ",
        "2 references wait for resolution\nIndex: pin write 4"
    ));
}
